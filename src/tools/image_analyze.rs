//! Vision-model image understanding tool (`image_analyze`).
//!
//! Sends an image file to an OpenAI-compatible vision endpoint and returns
//! the model's natural-language description. Opt-in only — gated by the
//! `VISION_MODEL_ENABLED` env var (or `[features] vision_model = true` in
//! config). Requires a `[vision_model]` config block specifying `model` and
//! optionally `api_key` / `base_url`.

use std::fs;
use std::path::Path;

use super::spec::{
    ApprovalRequirement, ToolCapability, ToolContext, ToolError, ToolResult, ToolSpec,
};
use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose};
use serde_json::{Value, json};
use std::time::Duration;

const SUPPORTED_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "bmp"];

fn mime_type(ext: &str) -> &'static str {
    match ext {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        _ => "application/octet-stream",
    }
}

pub struct ImageAnalyzeTool;

#[async_trait]
impl ToolSpec for ImageAnalyzeTool {
    fn name(&self) -> &'static str {
        "image_analyze"
    }

    fn description(&self) -> &'static str {
        "Send an image to a vision model and get a natural-language description. \
         Opt-in only — requires VISION_MODEL_ENABLED=1 and [vision_model] config."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "image_path": {
                    "type": "string",
                    "description": "Path to the image file (PNG, JPEG, GIF, WebP, BMP)"
                },
                "prompt": {
                    "type": "string",
                    "description": "Optional prompt describing what to analyze in the image"
                }
            },
            "required": ["image_path"]
        })
    }

    fn capabilities(&self) -> Vec<ToolCapability> {
        vec![ToolCapability::ReadOnly, ToolCapability::Network]
    }

    fn approval_requirement(&self) -> ApprovalRequirement {
        ApprovalRequirement::Auto
    }

    async fn execute(&self, input: Value, context: &ToolContext) -> Result<ToolResult, ToolError> {
        // Gate: must be explicitly enabled.
        if !is_vision_enabled() {
            return Err(ToolError::permission_denied(
                "image_analyze is disabled. Set VISION_MODEL_ENABLED=1 to enable it.".to_string(),
            ));
        }

        let raw_path = input
            .get("image_path")
            .and_then(Value::as_str)
            .ok_or_else(|| ToolError::invalid_input("`image_path` is required"))?;

        let path = context.resolve_path(raw_path)?;

        // Extension whitelist
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .ok_or_else(|| {
                ToolError::invalid_input("image_path must have a valid image extension")
            })?;

        if !SUPPORTED_EXTENSIONS.contains(&ext.as_str()) {
            return Err(ToolError::invalid_input(format!(
                "unsupported image format: .{ext}. Supported: {}",
                SUPPORTED_EXTENSIONS.join(", ")
            )));
        }

        // Read and base64-encode the image
        let image_bytes =
            fs::read(&path).map_err(|e| ToolError::execution_failed(format!("read: {e}")))?;

        if image_bytes.len() > 20 * 1024 * 1024 {
            return Err(ToolError::invalid_input(
                "image exceeds 20 MB limit for vision models".to_string(),
            ));
        }

        let b64 = general_purpose::STANDARD.encode(&image_bytes);
        let mime = mime_type(&ext);
        let data_uri = format!("data:{mime};base64,{b64}");

        let prompt = input
            .get("prompt")
            .and_then(Value::as_str)
            .unwrap_or("Describe this image in detail.");

        // Get vision model config from env
        let api_key = std::env::var("VISION_MODEL_API_KEY")
            .or_else(|_| std::env::var("OPENAI_API_KEY"))
            .map_err(|_| {
                ToolError::permission_denied(
                    "vision model requires VISION_MODEL_API_KEY or OPENAI_API_KEY env var"
                        .to_string(),
                )
            })?;

        let model = std::env::var("VISION_MODEL")
            .unwrap_or_else(|_| "gpt-4o".to_string());

        let base_url = std::env::var("VISION_MODEL_BASE_URL")
            .unwrap_or_else(|_| "https://api.openai.com/v1".to_string());

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .map_err(|e| {
                ToolError::execution_failed(format!("failed to build HTTP client: {e}"))
            })?;

        let body = json!({
            "model": model,
            "messages": [
                {
                    "role": "user",
                    "content": [
                        {"type": "text", "text": prompt},
                        {"type": "image_url", "image_url": {"url": data_uri}}
                    ]
                }
            ],
            "max_tokens": 1024,
        });

        let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));
        let resp = client
            .post(&url)
            .header("Authorization", format!("Bearer {api_key}"))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                ToolError::execution_failed(format!("vision API request failed: {e}"))
            })?;

        let status = resp.status();
        let body_text = resp.text().await.map_err(|e| {
            ToolError::execution_failed(format!("failed to read vision response: {e}"))
        })?;

        if !status.is_success() {
            return Err(ToolError::execution_failed(format!(
                "vision API error HTTP {}: {}",
                status.as_u16(),
                body_text.chars().take(300).collect::<String>(),
            )));
        }

        let parsed: Value = serde_json::from_str(&body_text).map_err(|e| {
            ToolError::execution_failed(format!("failed to parse vision response: {e}"))
        })?;

        let description = parsed["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("(no content in vision response)")
            .to_string();

        let result = json!({
            "image_path": path.display().to_string(),
            "model": model,
            "description": description,
        });

        ToolResult::json(&result).map_err(|e| ToolError::execution_failed(e.to_string()))
    }
}

fn is_vision_enabled() -> bool {
    std::env::var("VISION_MODEL_ENABLED")
        .ok()
        .as_deref()
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::spec::ToolContext;
    use std::path::PathBuf;

    fn ctx() -> ToolContext {
        ToolContext::new(PathBuf::from("."))
    }

    #[test]
    fn rejects_missing_image_path() {
        let tool = ImageAnalyzeTool;
        let rt = tokio::runtime::Runtime::new().unwrap();
        let result = rt.block_on(tool.execute(json!({}), &ctx()));
        assert!(result.is_err());
    }

    #[test]
    fn mime_type_maps_correctly() {
        assert_eq!(mime_type("png"), "image/png");
        assert_eq!(mime_type("jpg"), "image/jpeg");
        assert_eq!(mime_type("jpeg"), "image/jpeg");
        assert_eq!(mime_type("webp"), "image/webp");
    }
}

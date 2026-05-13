//! Image OCR tool (`image_ocr`). Spawns the local `tesseract` binary to
//! extract text from PNG, JPEG, and TIFF images within the workspace.

use std::process::Command;

use async_trait::async_trait;
use serde_json::{Value, json};

use super::spec::{
    ApprovalRequirement, ToolCapability, ToolContext, ToolError, ToolResult, ToolSpec, required_str,
};

/// Supported image extensions for `image_ocr`.
const ALLOWED_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "tif", "tiff"];

pub struct ImageOcrTool;

#[async_trait]
impl ToolSpec for ImageOcrTool {
    fn name(&self) -> &'static str {
        "image_ocr"
    }

    fn description(&self) -> &'static str {
        "Extract text from an image using the local `tesseract` OCR engine. \
         Accepts a workspace-relative path to a PNG, JPEG, or TIFF file."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "image_path": {
                    "type": "string",
                    "description": "Path to the image file (PNG, JPEG, or TIFF), relative to the workspace."
                }
            },
            "required": ["image_path"]
        })
    }

    fn capabilities(&self) -> Vec<ToolCapability> {
        vec![ToolCapability::ExecutesCode, ToolCapability::ReadOnly]
    }

    fn approval_requirement(&self) -> ApprovalRequirement {
        ApprovalRequirement::Suggest
    }

    async fn execute(&self, input: Value, context: &ToolContext) -> Result<ToolResult, ToolError> {
        let raw = required_str(&input, "image_path")?.trim().to_string();

        if raw.is_empty() {
            return Err(ToolError::invalid_input("`image_path` must not be empty"));
        }

        // Reject absolute paths and `..` traversal via workspace-boundary check.
        let resolved = context.resolve_path(&raw)?;

        // Extra guard: the resolved path must be an existing regular file.
        if !resolved.is_file() {
            return Err(ToolError::invalid_input(format!(
                "image file not found: {}",
                resolved.display()
            )));
        }

        // Extension allow-list so we don't feed arbitrary files to tesseract.
        let ext = resolved
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase());
        match ext.as_deref() {
            Some(ext) if ALLOWED_EXTENSIONS.contains(&ext) => {}
            Some(ext) => {
                return Err(ToolError::invalid_input(format!(
                    "unsupported image extension `.{}`; expected one of: {}",
                    ext,
                    ALLOWED_EXTENSIONS.join(", ")
                )));
            }
            None => {
                return Err(ToolError::invalid_input(
                    "image path has no file extension; expected .png, .jpg, .jpeg, .tif, or .tiff",
                ));
            }
        }

        // Spawn `tesseract <image> -` with sanitised environment.
        let output = Command::new("tesseract")
            .arg(resolved.as_os_str())
            .arg("-")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            // Sanitised environment: only forward bare-minimum vars needed by
            // tesseract. Drop everything to prevent info leaks.
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", std::env::var_os("HOME").unwrap_or_default())
            .env("TESSDATA_PREFIX", std::env::var_os("TESSDATA_PREFIX").unwrap_or_default())
            .output()
            .map_err(|e| ToolError::execution_failed(format!("failed to run tesseract: {e}")))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Ok(ToolResult {
                content: format!("tesseract exited with status {}: {}", output.status, stderr.trim()),
                success: false,
                metadata: Some(json!({
                    "exit_code": output.status.code(),
                    "stderr": stderr.trim(),
                })),
            });
        }

        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        let trimmed = text.trim().to_string();

        if trimmed.is_empty() {
            return Ok(ToolResult {
                content: "(no text recognized)".to_string(),
                success: true,
                metadata: None,
            });
        }

        Ok(ToolResult::success(trimmed))
    }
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
    fn rejects_empty_path() {
        let tool = ImageOcrTool;
        let rt = tokio::runtime::Runtime::new().unwrap();
        let err = rt
            .block_on(tool.execute(json!({"image_path": "   "}), &ctx()))
            .unwrap_err();
        assert!(format!("{err}").contains("empty"));
    }

    #[test]
    fn rejects_missing_path_field() {
        let tool = ImageOcrTool;
        let rt = tokio::runtime::Runtime::new().unwrap();
        let err = rt.block_on(tool.execute(json!({}), &ctx())).unwrap_err();
        assert!(format!("{err}").contains("image_path"));
    }

    #[test]
    fn rejects_parent_traversal() {
        let tool = ImageOcrTool;
        let rt = tokio::runtime::Runtime::new().unwrap();
        let err = rt
            .block_on(tool.execute(json!({"image_path": "../etc/passwd"}), &ctx()))
            .unwrap_err();
        assert!(format!("{err}").contains("traversal"));
    }

    #[test]
    fn tool_name_and_properties() {
        let tool = ImageOcrTool;
        assert_eq!(tool.name(), "image_ocr");
        assert!(!tool.is_read_only()); // has ExecutesCode
        assert_eq!(tool.approval_requirement(), ApprovalRequirement::Suggest);
    }
}

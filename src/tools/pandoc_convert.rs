//! Pandoc document conversion tool: `pandoc_convert`.
//!
//! Calls the local `pandoc` binary to convert documents between formats.
//! Text target formats return the converted content inline; binary targets
//! (docx, odt, epub) write to `output_path`.

use std::process::Command;

use async_trait::async_trait;
use serde_json::{Value, json};

use super::spec::{
    ApprovalRequirement, ToolCapability, ToolContext, ToolError, ToolResult, ToolSpec,
    optional_str, required_str,
};

/// The 11 curated target formats. Binary targets require an `output_path`.
const VALID_TO_FORMATS: &[&str] = &[
    "markdown",
    "gfm",
    "commonmark",
    "html",
    "rst",
    "latex",
    "docx",
    "odt",
    "epub",
    "plain",
    "asciidoc",
];

/// Formats that produce binary output and therefore require `output_path`.
const BINARY_TARGETS: &[&str] = &["docx", "odt", "epub"];

/// Tool for converting documents with pandoc.
pub struct PandocConvertTool;

#[async_trait]
impl ToolSpec for PandocConvertTool {
    fn name(&self) -> &'static str {
        "pandoc_convert"
    }

    fn description(&self) -> &'static str {
        "Convert a document between formats using the local pandoc binary. \
         Supports 11 target formats: markdown, gfm, commonmark, html, rst, latex, \
         docx, odt, epub, plain, asciidoc. Text targets return converted content \
         inline; binary targets (docx, odt, epub) require an output_path."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "input_path": {
                    "type": "string",
                    "description": "Path to the input file to convert"
                },
                "from": {
                    "type": "string",
                    "description": "Source format (optional; auto-detected from extension when omitted)"
                },
                "to": {
                    "type": "string",
                    "description": "Target format. One of: markdown, gfm, commonmark, html, rst, latex, docx, odt, epub, plain, asciidoc"
                },
                "output_path": {
                    "type": "string",
                    "description": "Output file path. Required for binary targets (docx, odt, epub); optional for text targets."
                }
            },
            "required": ["input_path", "to"]
        })
    }

    fn capabilities(&self) -> Vec<ToolCapability> {
        vec![
            ToolCapability::ReadOnly,
            ToolCapability::WritesFiles,
            ToolCapability::Sandboxable,
            ToolCapability::RequiresApproval,
        ]
    }

    fn approval_requirement(&self) -> ApprovalRequirement {
        ApprovalRequirement::Suggest
    }

    async fn execute(&self, input: Value, context: &ToolContext) -> Result<ToolResult, ToolError> {
        let input_path_str = required_str(&input, "input_path")?;
        let to = required_str(&input, "to")?;
        let from = optional_str(&input, "from");
        let output_path_str = optional_str(&input, "output_path");

        // Validate `to` format.
        let to = to.trim().to_lowercase();
        if !VALID_TO_FORMATS.contains(&to.as_str()) {
            return Err(ToolError::invalid_input(format!(
                "Unsupported target format '{}'. Must be one of: {}",
                to,
                VALID_TO_FORMATS.join(", ")
            )));
        }

        // Resolve input path.
        let input_path = context.resolve_path(input_path_str)?;
        if !input_path.exists() {
            return Err(ToolError::execution_failed(format!(
                "Input file not found: {}",
                input_path.display()
            )));
        }

        let is_binary = BINARY_TARGETS.contains(&to.as_str());

        // Binary targets MUST have an output_path.
        let output_path: Option<std::path::PathBuf> = if let Some(op) = output_path_str {
            let resolved = context.resolve_path(op)?;
            // Create parent directories if needed.
            if let Some(parent) = resolved.parent() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    ToolError::execution_failed(format!(
                        "Failed to create output directory {}: {}",
                        parent.display(),
                        e
                    ))
                })?;
            }
            Some(resolved)
        } else if is_binary {
            return Err(ToolError::invalid_input(
                "Binary target formats (docx, odt, epub) require an 'output_path' parameter.",
            ));
        } else {
            None
        };

        // Build the pandoc command.
        let mut cmd = Command::new("pandoc");
        cmd.arg(&input_path);

        if let Some(ref from_fmt) = from {
            let from_fmt = from_fmt.trim().to_lowercase();
            cmd.arg("--from").arg(&from_fmt);
        }

        cmd.arg("--to").arg(&to);

        if let Some(ref op) = output_path {
            cmd.arg("--output").arg(op);
        }

        // Sanitize environment: keep only PATH and HOME.
        cmd.env_clear();
        if let Ok(path) = std::env::var("PATH") {
            cmd.env("PATH", &path);
        }
        if let Ok(home) = std::env::var("HOME") {
            cmd.env("HOME", &home);
        }

        let output = cmd.output().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ToolError::not_available(
                    "pandoc is not installed or not in PATH. Install it: \
                     apt install pandoc / brew install pandoc / winget install JohnMacFarlane.Pandoc",
                )
            } else {
                ToolError::execution_failed(format!("Failed to run pandoc: {e}"))
            }
        })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(ToolError::execution_failed(format!(
                "pandoc conversion failed (exit code {:?}): {}",
                output.status.code(),
                stderr.trim()
            )));
        }

        // For binary targets, confirm the file was written.
        if let Some(ref op) = output_path {
            let size = op
                .metadata()
                .map(|m| m.len())
                .unwrap_or(0);
            return Ok(ToolResult::success(format!(
                "Converted {} → {} ({} bytes)",
                input_path.display(),
                op.display(),
                size
            )));
        }

        // Text target: return stdout as inline content.
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        if stdout.is_empty() {
            return Ok(ToolResult::success("(conversion produced no output)"));
        }
        Ok(ToolResult::success(stdout))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[tokio::test]
    async fn pandoc_convert_missing_input_file() {
        let tmp = tempdir().expect("tempdir");
        let ctx = ToolContext::new(tmp.path().to_path_buf());

        let tool = PandocConvertTool;
        let result = tool
            .execute(
                json!({"input_path": "no_such_file.md", "to": "html"}),
                &ctx,
            )
            .await;

        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("not found"), "unexpected error: {err}");
    }

    #[tokio::test]
    async fn pandoc_convert_invalid_to_format() {
        let tmp = tempdir().expect("tempdir");
        let ctx = ToolContext::new(tmp.path().to_path_buf());

        // Create a dummy input file.
        fs::write(tmp.path().join("input.md"), "# hello").expect("write");

        let tool = PandocConvertTool;
        let result = tool
            .execute(
                json!({"input_path": "input.md", "to": "pdf"}),
                &ctx,
            )
            .await;

        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(
            err.contains("Unsupported target format"),
            "unexpected error: {err}"
        );
    }

    #[tokio::test]
    async fn pandoc_convert_binary_without_output_path() {
        let tmp = tempdir().expect("tempdir");
        let ctx = ToolContext::new(tmp.path().to_path_buf());

        fs::write(tmp.path().join("input.md"), "# hello").expect("write");

        let tool = PandocConvertTool;
        let result = tool
            .execute(
                json!({"input_path": "input.md", "to": "docx"}),
                &ctx,
            )
            .await;

        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(
            err.contains("require"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn tool_properties() {
        let tool = PandocConvertTool;
        assert_eq!(tool.name(), "pandoc_convert");
        assert!(!tool.is_read_only()); // has WritesFiles capability
        assert_eq!(tool.approval_requirement(), ApprovalRequirement::Suggest);
    }

    #[test]
    fn input_schema_requires_input_path_and_to() {
        let schema = PandocConvertTool.input_schema();
        let required = schema
            .get("required")
            .and_then(|v| v.as_array())
            .expect("schema must have required array");
        let required_names: Vec<&str> = required.iter().filter_map(|v| v.as_str()).collect();
        assert!(required_names.contains(&"input_path"));
        assert!(required_names.contains(&"to"));
    }

    #[test]
    fn binary_targets_list_is_correct() {
        assert!(BINARY_TARGETS.contains(&"docx"));
        assert!(BINARY_TARGETS.contains(&"odt"));
        assert!(BINARY_TARGETS.contains(&"epub"));
        assert!(!BINARY_TARGETS.contains(&"html"));
    }
}

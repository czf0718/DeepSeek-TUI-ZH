//! JavaScript execution tool: `js_execution`.
//!
//! Mirrors `code_execution` (Python) but executes JavaScript via Node.js.
//! Gated on Node being available in PATH; when missing the tool is not
//! registered so the model never sees it.

use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::spec::{
    ApprovalRequirement, ToolCapability, ToolContext, ToolError, ToolResult, ToolSpec,
    required_str,
};

/// Tool for executing JavaScript code via Node.js in the workspace.
pub struct JsExecutionTool;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JsExecutionOutput {
    #[serde(rename = "type")]
    result_type: String,
    stdout: String,
    stderr: String,
    return_code: i32,
}

#[async_trait]
impl ToolSpec for JsExecutionTool {
    fn name(&self) -> &'static str {
        "js_execution"
    }

    fn description(&self) -> &'static str {
        "Execute JavaScript code via Node.js in the workspace and return stdout/stderr/return_code as JSON."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "code": {
                    "type": "string",
                    "description": "JavaScript source code to execute via Node.js."
                }
            },
            "required": ["code"]
        })
    }

    fn capabilities(&self) -> Vec<ToolCapability> {
        vec![ToolCapability::ExecutesCode, ToolCapability::Sandboxable]
    }

    fn approval_requirement(&self) -> ApprovalRequirement {
        ApprovalRequirement::Suggest
    }

    async fn execute(&self, input: Value, context: &ToolContext) -> Result<ToolResult, ToolError> {
        let code = required_str(&input, "code")?;

        let mut cmd = tokio::process::Command::new("node");
        cmd.arg("-e");
        cmd.arg(code);
        cmd.current_dir(&context.workspace);

        let output = tokio::time::timeout(Duration::from_secs(120), cmd.output())
            .await
            .map_err(|_| ToolError::Timeout { seconds: 120 })
            .and_then(|res| res.map_err(|e| ToolError::execution_failed(e.to_string())))?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let return_code = output.status.code().unwrap_or(-1);
        let success = output.status.success();

        let payload = JsExecutionOutput {
            result_type: "js_execution_result".to_string(),
            stdout,
            stderr,
            return_code,
        };

        let content = serde_json::to_string(&payload)
            .unwrap_or_else(|_| json!(payload).to_string());

        Ok(ToolResult {
            content,
            success,
            metadata: Some(serde_json::to_value(&payload).unwrap_or_default()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;
    use tempfile::tempdir;

    fn node_available() -> bool {
        Command::new("node")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    #[tokio::test]
    async fn js_execution_runs_node_and_returns_result_payload() {
        if !node_available() {
            return;
        }
        let tmp = tempdir().expect("tempdir");
        let ctx = ToolContext::new(tmp.path());
        let tool = JsExecutionTool;

        let result = tool
            .execute(json!({"code": "console.log('hello from node')"}), &ctx)
            .await
            .expect("js execution should run");

        assert!(result.content.contains("hello from node"));
        assert!(result.content.contains("return_code"));
        assert!(result.content.contains("js_execution_result"));
    }

    #[tokio::test]
    async fn js_execution_reports_stderr_and_nonzero_exit() {
        if !node_available() {
            return;
        }
        let tmp = tempdir().expect("tempdir");
        let ctx = ToolContext::new(tmp.path());
        let tool = JsExecutionTool;

        let result = tool
            .execute(json!({"code": "process.stderr.write('bad'); process.exit(1)"}), &ctx)
            .await
            .expect("js execution should run");

        assert!(!result.success);
        let parsed: JsExecutionOutput =
            serde_json::from_str(&result.content).expect("tool result should be json");
        assert_eq!(parsed.return_code, 1);
        assert!(parsed.stderr.contains("bad"));
    }

    #[tokio::test]
    async fn js_execution_workspace_is_current_dir() {
        if !node_available() {
            return;
        }
        let tmp = tempdir().expect("tempdir");
        let ctx = ToolContext::new(tmp.path());
        let tool = JsExecutionTool;

        let result = tool
            .execute(
                json!({"code": "console.log(process.cwd())"}),
                &ctx,
            )
            .await
            .expect("js execution should run");

        // Node's process.cwd() returns the current working directory.
        let expected = tmp.path().canonicalize().unwrap_or_else(|_| tmp.path().to_path_buf());
        assert!(result.content.contains(&expected.display().to_string()));
    }

    #[test]
    fn js_execution_approval_is_suggest() {
        let tool = JsExecutionTool;
        assert_eq!(tool.approval_requirement(), ApprovalRequirement::Suggest);
    }

    #[test]
    fn js_execution_name_and_schema() {
        let tool = JsExecutionTool;
        assert_eq!(tool.name(), "js_execution");
        let schema = tool.input_schema();
        assert!(schema["required"].as_array().unwrap().contains(&json!("code")));
    }
}

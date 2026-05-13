//! /feedback command — report bugs, request features, or review the security policy.
//!
//! # Usage
//!
//! - `/feedback` — list available feedback types
//! - `/feedback bug` — open the bug report template
//! - `/feedback feature` — open the feature request template
//! - `/feedback security` — show the security policy URL

use super::CommandResult;
use crate::tui::app::App;

const SECURITY_POLICY_URL: &str = "https://github.com/Hmbown/DeepSeek-TUI/security/policy";

pub fn feedback(_app: &mut App, _arg: Option<&str>) -> CommandResult {
    let raw = _arg.map(str::trim).unwrap_or("");
    if raw.is_empty() {
        return CommandResult::message(feedback_help());
    }
    if matches!(raw, "help" | "--help" | "-h") {
        return CommandResult::message(feedback_help());
    }

    let kind = match parse_feedback_kind(raw) {
        Some(parsed) => parsed,
        None => {
            return CommandResult::error(
                "Unknown feedback type. Use `/feedback` to list feedback options.",
            );
        }
    };

    if matches!(kind, FeedbackKind::Security) {
        return CommandResult::message(format!(
            "Review the project's security policy before reporting a vulnerability.\n\n\
             Open this URL in your browser:\n\n\
             {SECURITY_POLICY_URL}\n\n\
             Do not include sensitive security details in a public issue.",
        ));
    }

    let url = kind.issue_url();
    let message = format!(
        "Open the GitHub {} template in your browser:\n\n\
         {url}\n\n\
         Use the template to provide details about your {}.",
        kind.label().to_ascii_lowercase(),
        kind.label().to_ascii_lowercase(),
    );

    CommandResult::message(message)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FeedbackKind {
    Bug,
    Feature,
    Security,
}

impl FeedbackKind {
    fn label(self) -> &'static str {
        match self {
            Self::Bug => "Bug report",
            Self::Feature => "Feature request",
            Self::Security => "Security vulnerability",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Bug => "Report a problem or regression",
            Self::Feature => "Suggest an idea or improvement",
            Self::Security => "Review the security policy",
        }
    }

    fn issue_url_base(self) -> &'static str {
        match self {
            Self::Bug => "https://github.com/Hmbown/DeepSeek-TUI/issues/new?template=bug_report.md",
            Self::Feature => {
                "https://github.com/Hmbown/DeepSeek-TUI/issues/new?template=feature_request.md"
            }
            Self::Security => SECURITY_POLICY_URL,
        }
    }

    fn issue_url(self) -> String {
        self.issue_url_base().to_string()
    }
}

fn feedback_help() -> String {
    let rows = [
        ("1", FeedbackKind::Bug),
        ("2", FeedbackKind::Feature),
        ("3", FeedbackKind::Security),
    ];
    let mut message = String::from("Choose a feedback type:\n\n");
    for (number, kind) in rows {
        message.push_str(&format!(
            "{number}. {}    {}\n",
            kind.label(),
            kind.description()
        ));
    }
    message.push_str("\nUsage:\n");
    for (number, kind) in rows {
        message.push_str(&format!("/feedback {number}    {}\n", kind.label()));
    }
    message.push_str("/feedback bug\n");
    message.push_str("/feedback feature\n");
    message.push_str("/feedback security\n");
    message
}

fn parse_feedback_kind(input: &str) -> Option<FeedbackKind> {
    Some(match input.to_ascii_lowercase().as_str() {
        "1" | "bug" | "bug-report" | "bug_report" => FeedbackKind::Bug,
        "2" | "feature" | "feature-request" | "feature_request" | "enhancement" => {
            FeedbackKind::Feature
        }
        "3" | "security" | "vulnerability" | "private" => FeedbackKind::Security,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::tui::app::{App, TuiOptions};
    use std::path::PathBuf;

    fn test_app() -> App {
        let options = TuiOptions {
            model: "deepseek-v4-pro".to_string(),
            workspace: PathBuf::from("."),
            config_path: None,
            config_profile: None,
            allow_shell: false,
            use_alt_screen: true,
            use_mouse_capture: false,
            use_bracketed_paste: true,
            max_subagents: 1,
            skills_dir: PathBuf::from("."),
            memory_path: PathBuf::from("memory.md"),
            notes_path: PathBuf::from("notes.txt"),
            mcp_config_path: PathBuf::from("mcp.json"),
            use_memory: false,
            start_in_agent_mode: false,
            skip_onboarding: true,
            yolo: false,
            resume_session_id: None,
            initial_input: None,
        };
        App::new(options, &Config::default())
    }

    #[test]
    fn feedback_without_args_shows_help() {
        let mut app = test_app();
        let result = feedback(&mut app, None);
        let message = result.message.expect("feedback help message");
        assert!(!result.is_error);
        assert!(message.contains("1. Bug report"));
        assert!(message.contains("2. Feature request"));
        assert!(message.contains("3. Security vulnerability"));
        assert!(message.contains("/feedback bug"));
    }

    #[test]
    fn feedback_help_lists_feedback_types() {
        let mut app = test_app();
        let result = feedback(&mut app, Some("--help"));
        let message = result.message.expect("feedback help");
        assert!(message.contains("1. Bug report"));
        assert!(message.contains("2. Feature request"));
        assert!(message.contains("3. Security vulnerability"));
        assert!(message.contains("/feedback bug"));
    }

    #[test]
    fn feedback_bug_shows_bug_template_url() {
        let mut app = test_app();
        let result = feedback(&mut app, Some("bug"));
        assert!(!result.is_error);
        let message = result
            .message
            .as_deref()
            .expect("feedback command returns guidance");
        assert!(message.contains("bug report template"));
        assert!(message.contains("template=bug_report.md"));
    }

    #[test]
    fn feedback_feature_shows_feature_template_url() {
        let mut app = test_app();
        let result = feedback(&mut app, Some("2"));
        let message = result
            .message
            .as_deref()
            .expect("feedback command returns guidance");
        assert!(message.contains("feature request template"));
        assert!(message.contains("template=feature_request.md"));
    }

    #[test]
    fn feedback_security_shows_security_policy_url() {
        let mut app = test_app();
        let result = feedback(&mut app, Some("security"));
        let message = result
            .message
            .as_deref()
            .expect("security feedback message");
        assert!(message.contains(SECURITY_POLICY_URL));
        assert!(message.contains("Do not include sensitive security details"));
    }

    #[test]
    fn feedback_unknown_type_returns_error() {
        let mut app = test_app();
        let result = feedback(&mut app, Some("other thing"));
        assert!(result.is_error);
        let message = result.message.expect("error message");
        assert!(message.contains("Unknown feedback type"));
    }

    #[test]
    fn feedback_template_urls_do_not_prefill_titles() {
        let mut app = test_app();
        let bug = feedback(&mut app, Some("bug"));
        let feature = feedback(&mut app, Some("feature"));

        let bug_msg = bug.message.as_deref().unwrap();
        let feat_msg = feature.message.as_deref().unwrap();

        assert!(!bug_msg.contains("title="));
        assert!(!feat_msg.contains("title="));
    }

    #[test]
    fn feedback_urls_use_template_only() {
        let bug = FeedbackKind::Bug.issue_url();
        let feature = FeedbackKind::Feature.issue_url();

        assert_eq!(
            bug,
            "https://github.com/Hmbown/DeepSeek-TUI/issues/new?template=bug_report.md"
        );
        assert_eq!(
            feature,
            "https://github.com/Hmbown/DeepSeek-TUI/issues/new?template=feature_request.md"
        );
    }
}

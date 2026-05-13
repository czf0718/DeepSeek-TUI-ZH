//! `/change` command — show the latest changelog entry from the bundled
//! DeepSeek-TUI release notes.
//!
//! Usage: `/change`

use crate::tui::app::App;

use super::CommandResult;

/// Execute the `/change` command.
pub fn change(_app: &mut App) -> CommandResult {
    let msg = "## Changelog\n\n\
        The full changelog is available at:\n\
        https://github.com/Hmbown/DeepSeek-TUI/blob/main/CHANGELOG.md\n\n\
        Run `deepseek update` to upgrade to the latest version."
        .to_string();
    CommandResult::message(msg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::localization::Locale;
    use crate::tui::app::{App, TuiOptions};

    fn make_app(tmpdir: &tempfile::TempDir) -> App {
        let config = Config::default();
        let mut app = App::new(
            TuiOptions {
                model: "deepseek-v4-pro".to_string(),
                workspace: tmpdir.path().to_path_buf(),
                config_path: None,
                config_profile: None,
                allow_shell: false,
                use_alt_screen: true,
                use_mouse_capture: false,
                use_bracketed_paste: true,
                max_subagents: 1,
                skills_dir: tmpdir.path().join("skills"),
                memory_path: tmpdir.path().join("memory.md"),
                notes_path: tmpdir.path().join("notes.txt"),
                mcp_config_path: tmpdir.path().join("mcp.json"),
                use_memory: false,
                start_in_agent_mode: false,
                skip_onboarding: true,
                yolo: false,
                resume_session_id: None,
                initial_input: None,
            },
            &config,
        );
        app.ui_locale = Locale::En;
        app
    }

    #[test]
    fn change_returns_message_without_error() {
        let tmp = tempfile::TempDir::new().unwrap();
        let mut app = make_app(&tmp);
        let result = change(&mut app);
        assert!(!result.is_error);
        assert!(result.message.is_some());
    }

    #[test]
    fn change_includes_url() {
        let tmp = tempfile::TempDir::new().unwrap();
        let mut app = make_app(&tmp);
        let result = change(&mut app);
        let msg = result.message.unwrap();
        assert!(msg.contains("github.com/Hmbown/DeepSeek-TUI"));
    }
}

//! Welcome screen content for onboarding.

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use crate::palette;

pub fn lines_with_context(model: &str, cwd: &str) -> Vec<Line<'static>> {
    let model = model.to_string();
    let cwd = cwd.to_string();

    vec![
        Line::from(Span::styled(
            "DeepSeek TUI",
            Style::default()
                .fg(palette::DEEPSEEK_BLUE)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("Version {}", env!("CARGO_PKG_VERSION")),
            Style::default().fg(palette::TEXT_MUTED),
        )),
        Line::from(""),
        Line::from(Span::styled(
            format!("Model: {model}  (use /model to change)"),
            Style::default().fg(palette::TEXT_PRIMARY),
        )),
        Line::from(Span::styled(
            format!("  cwd: {cwd}"),
            Style::default().fg(palette::TEXT_MUTED),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "A focused terminal workspace for longer model sessions.",
            Style::default().fg(palette::TEXT_PRIMARY),
        )),
        Line::from(Span::styled(
            "Press Enter to continue.  Ctrl+C exits at any point.",
            Style::default().fg(palette::TEXT_MUTED),
        )),
    ]
}

pub fn lines() -> Vec<Line<'static>> {
    let model = "deepseek-v4-pro".to_string();
    let cwd = std::env::current_dir()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| ".".to_string());
    lines_with_context(&model, &cwd)
}

//! Workspace trust prompt for onboarding.

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use crate::localization::{MessageId, tr, Locale};
use crate::palette;
use crate::tui::app::App;

pub fn lines(app: &App) -> Vec<Line<'static>> {
    let locale = app.ui_locale;
    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        tr(locale, MessageId::TrustTitle),
        Style::default()
            .fg(palette::DEEPSEEK_SKY)
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        tr(locale, MessageId::TrustPrompt),
        Style::default().fg(palette::TEXT_PRIMARY),
    )));
    lines.push(Line::from(Span::styled(
        format!("You are in {}", crate::utils::display_path(&app.workspace)),
        Style::default().fg(palette::TEXT_MUTED),
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        tr(locale, MessageId::TrustInjectionWarning),
        Style::default().fg(palette::TEXT_MUTED),
    )));
    lines.push(Line::from(Span::styled(
        tr(locale, MessageId::TrustRecordNote),
        Style::default().fg(palette::TEXT_MUTED),
    )));
    if let Some(message) = app.status_message.as_deref() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            message.to_string(),
            Style::default().fg(palette::STATUS_WARNING),
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("按 ", Style::default().fg(palette::TEXT_MUTED)),
        Span::styled(
            "1/Y",
            Style::default()
                .fg(palette::TEXT_PRIMARY)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            if locale == crate::localization::Locale::ZhHans {
                " 信任并继续，按 "
            } else {
                " to trust and continue, "
            },
            Style::default().fg(palette::TEXT_MUTED),
        ),
        Span::styled(
            "2/N",
            Style::default()
                .fg(palette::TEXT_PRIMARY)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(if locale == crate::localization::Locale::ZhHans {
            " 退出"
        } else {
            " to quit"
        }, Style::default().fg(palette::TEXT_MUTED)),
    ]));
    lines
}
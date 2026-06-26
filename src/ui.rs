use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};
use std::time::Duration;

use crate::{
    config::Config,
    digits,
    settings::{
        SettingsState, ITEM_COLOR, ITEM_COUNT, ITEM_NOTIFY_ENABLED, ITEM_SOUND_DURATION,
        ITEM_SOUND_ENABLED, ITEM_SOUND_FILE,
    },
    timer::Timer,
};

// ─── Main timer view ─────────────────────────────────────────────────────────

pub fn draw(frame: &mut Frame, timer: &Timer, config: &Config) {
    let remaining = timer.remaining();
    let time_str = format_time(remaining);
    let digit_rows = digits::render(&time_str);

    let title = if timer.is_finished() {
        " DONE "
    } else if timer.is_paused() {
        " PAUSED "
    } else {
        " Rest Timer "
    };

    // Urgency color progression overrides the user's chosen theme color so
    // the last few seconds always stand out regardless of theme.
    let digit_color = if timer.is_finished() {
        Color::Green
    } else if remaining <= Duration::from_secs(5) {
        Color::Red
    } else if remaining <= Duration::from_secs(10) {
        Color::Yellow
    } else {
        config.colors.theme.to_ratatui_color()
    };

    let block_style = Style::default().fg(digit_color);
    let area = frame.area();

    let outer_block = Block::default()
        .title(title)
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .style(block_style);

    let inner = outer_block.inner(area);
    frame.render_widget(outer_block, area);

    let digit_block_height = 7u16; // 5 digit rows + 1 top pad + 1 bottom pad
    let v_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(digit_block_height),
            Constraint::Length(1), // hint bar
            Constraint::Length(1), // bottom margin
        ])
        .split(inner);

    render_digits(frame, &digit_rows, v_chunks[1], digit_color, timer.is_finished());
    render_hint(frame, v_chunks[2], timer);
}

fn render_digits(
    frame: &mut Frame,
    rows: &[String; 5],
    area: Rect,
    color: Color,
    finished: bool,
) {
    let mut style = Style::default().fg(color).add_modifier(Modifier::BOLD);
    if finished {
        style = style.add_modifier(Modifier::SLOW_BLINK);
    }
    let lines: Vec<Line> = rows
        .iter()
        .map(|row| Line::from(Span::styled(row.clone(), style)))
        .collect();
    frame.render_widget(
        Paragraph::new(Text::from(lines)).alignment(Alignment::Center),
        area,
    );
}

fn render_hint(frame: &mut Frame, area: Rect, timer: &Timer) {
    let pause_label = if timer.is_paused() { "resume" } else { "pause" };
    let hint = format!(
        "[space] {pause_label}  [r] reset  [+/-] ±15s  [s] settings  [q] quit"
    );
    frame.render_widget(
        Paragraph::new(hint)
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::DarkGray)),
        area,
    );
}

// ─── Settings overlay ────────────────────────────────────────────────────────

pub fn draw_settings(frame: &mut Frame, state: &SettingsState, config: &Config) {
    let area = popup_area(frame.area(), 62, 65);

    // Clear the background so the popup looks like a proper modal.
    frame.render_widget(Clear, area);

    let block = Block::default()
        .title(" Settings ")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .style(Style::default().fg(Color::White));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Split inner: top pad | items | hint
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // top padding
            Constraint::Min(0),    // settings items
            Constraint::Length(1), // hint bar
        ])
        .split(inner);

    let lines = build_settings_lines(state, config);
    frame.render_widget(Paragraph::new(lines), chunks[1]);

    let hint = if state.edit_mode {
        "  ↵ confirm path   Esc cancel"
    } else {
        "  ↑↓ move   ←→ Space change   ↵ edit file path   Esc save & close"
    };
    frame.render_widget(
        Paragraph::new(hint).style(Style::default().fg(Color::DarkGray)),
        chunks[2],
    );
}

/// Build one `Line` per settings item, with the selected row highlighted.
fn build_settings_lines(state: &SettingsState, config: &Config) -> Vec<Line<'static>> {
    (0..ITEM_COUNT)
        .map(|i| match i {
            ITEM_COLOR => cycle_line(
                state.selected == i,
                "Color theme:",
                config.colors.theme.label(),
            ),
            ITEM_SOUND_ENABLED => bool_line(
                state.selected == i,
                "Sound alert:",
                config.alert.sound_enabled,
            ),
            ITEM_SOUND_FILE => {
                let display = if state.selected == i && state.edit_mode {
                    // Show the live buffer with a block cursor appended.
                    format!("{}█", state.edit_buffer)
                } else {
                    config.alert.sound_file.clone()
                };
                text_line(state.selected == i, "Sound file:", &display)
            }
            ITEM_SOUND_DURATION => cycle_line(
                state.selected == i,
                "Alarm duration:",
                &format!("{}s", config.alert.sound_duration_secs),
            ),
            ITEM_NOTIFY_ENABLED => bool_line(
                state.selected == i,
                "Notification:",
                config.alert.notification_enabled,
            ),
            _ => Line::raw(""),
        })
        .collect()
}

// ─── Line builders ───────────────────────────────────────────────────────────

/// A line with left/right arrows indicating a cyclable value.
fn cycle_line(selected: bool, label: &str, value: &str) -> Line<'static> {
    let (pfx_s, lbl_s, val_s) = item_styles(selected);
    Line::from(vec![
        Span::styled(prefix(selected), pfx_s),
        Span::styled(format!("{label:<17}"), lbl_s),
        Span::styled("◀ ", Style::default().fg(Color::DarkGray)),
        Span::styled(value.to_string(), val_s),
        Span::styled(" ▶", Style::default().fg(Color::DarkGray)),
    ])
}

/// A line showing a boolean toggle as a colored checkmark/cross.
fn bool_line(selected: bool, label: &str, enabled: bool) -> Line<'static> {
    let (pfx_s, lbl_s, _) = item_styles(selected);
    let (mark, mark_color, value_text, value_color) = if enabled {
        ("✓ ", Color::Green, "enabled", Color::White)
    } else {
        ("✗ ", Color::Red, "off", Color::DarkGray)
    };
    Line::from(vec![
        Span::styled(prefix(selected), pfx_s),
        Span::styled(format!("{label:<17}"), lbl_s),
        Span::styled(mark, Style::default().fg(mark_color).add_modifier(Modifier::BOLD)),
        Span::styled(value_text, Style::default().fg(value_color)),
    ])
}

/// A line showing a text value (used for file path, with optional edit cursor).
fn text_line(selected: bool, label: &str, value: &str) -> Line<'static> {
    let (pfx_s, lbl_s, val_s) = item_styles(selected);
    Line::from(vec![
        Span::styled(prefix(selected), pfx_s),
        Span::styled(format!("{label:<17}"), lbl_s),
        Span::styled(value.to_string(), val_s),
    ])
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

/// The three styles for (prefix, label, value) depending on whether selected.
fn item_styles(selected: bool) -> (Style, Style, Style) {
    if selected {
        (
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            Style::default().fg(Color::Gray),
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        )
    } else {
        (
            Style::default().fg(Color::DarkGray),
            Style::default().fg(Color::DarkGray),
            Style::default().fg(Color::White),
        )
    }
}

fn prefix(selected: bool) -> &'static str {
    if selected { "► " } else { "  " }
}

/// Centre a popup of `w`% width and `h`% height within `area`.
fn popup_area(area: Rect, w: u16, h: u16) -> Rect {
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - h) / 2),
            Constraint::Percentage(h),
            Constraint::Percentage((100 - h) / 2),
        ])
        .split(area);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - w) / 2),
            Constraint::Percentage(w),
            Constraint::Percentage((100 - w) / 2),
        ])
        .split(vert[1])[1]
}

// ─── Utility ─────────────────────────────────────────────────────────────────

/// Format a `Duration` as `MM:SS` (or `H:MM:SS` when ≥ 1 hour).
pub fn format_time(d: Duration) -> String {
    let total_secs = d.as_secs();
    let h = total_secs / 3600;
    let m = (total_secs % 3600) / 60;
    let s = total_secs % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_under_one_hour() {
        assert_eq!(format_time(Duration::from_secs(90)), "01:30");
        assert_eq!(format_time(Duration::from_secs(0)), "00:00");
        assert_eq!(format_time(Duration::from_secs(3599)), "59:59");
    }

    #[test]
    fn format_over_one_hour() {
        assert_eq!(format_time(Duration::from_secs(3600)), "1:00:00");
        assert_eq!(format_time(Duration::from_secs(4830)), "1:20:30");
    }
}

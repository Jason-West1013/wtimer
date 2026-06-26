use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use std::time::Duration;

use crate::{digits, timer::Timer};

pub fn draw(frame: &mut Frame, timer: &Timer) {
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

    // Colour shifts:
    //  - Normal: bright white on dark background
    //  - Last 10 seconds: yellow
    //  - Last 5 seconds: red
    //  - Done: green (finished)
    let digit_color = if timer.is_finished() {
        Color::Green
    } else if remaining <= Duration::from_secs(5) {
        Color::Red
    } else if remaining <= Duration::from_secs(10) {
        Color::Yellow
    } else {
        Color::White
    };

    let block_style = Style::default().fg(digit_color);

    // --- Layout: vertical thirds — top padding | digits | bottom controls ---
    let area = frame.area();

    // Outer bordered block gives us the title and box drawing.
    let outer_block = Block::default()
        .title(title)
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .style(block_style);

    let inner = outer_block.inner(area);
    frame.render_widget(outer_block, area);

    // Split the inner area: padded top, 7 rows for digits+spacing, hint bar.
    let digit_block_height = 7u16; // 5 rows of digits + 1 top + 1 bottom padding
    let hint_height = 1u16;

    let v_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),                    // flexible top padding
            Constraint::Length(digit_block_height),
            Constraint::Length(hint_height),
            Constraint::Length(1),                 // bottom margin
        ])
        .split(inner);

    // Render the 5 digit rows centred horizontally in the digit area.
    let digit_area = v_chunks[1];
    render_digits(frame, &digit_rows, digit_area, digit_color, timer.is_finished());

    // Hint bar
    let hint_area = v_chunks[2];
    render_hint(frame, hint_area, timer);
}

fn render_digits(
    frame: &mut Frame,
    rows: &[String; 5],
    area: Rect,
    color: Color,
    finished: bool,
) {
    // Build a Text block with one Line per row, each centred.
    let mut style = Style::default().fg(color).add_modifier(Modifier::BOLD);
    if finished {
        style = style.add_modifier(Modifier::SLOW_BLINK);
    }

    let lines: Vec<Line> = rows
        .iter()
        .map(|row| Line::from(Span::styled(row.clone(), style)))
        .collect();

    let para = Paragraph::new(Text::from(lines)).alignment(Alignment::Center);
    frame.render_widget(para, area);
}

fn render_hint(frame: &mut Frame, area: Rect, timer: &Timer) {
    let pause_label = if timer.is_paused() { "resume" } else { "pause" };
    let hint = format!(
        "[space] {pause_label}  [r] reset  [+/-] ±15s  [q] quit"
    );

    let para = Paragraph::new(hint)
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::DarkGray));

    frame.render_widget(para, area);
}

/// Format a `Duration` as `MM:SS` (or `H:MM:SS` when >= 1 hour).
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

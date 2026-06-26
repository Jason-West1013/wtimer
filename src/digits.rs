// 5-row ASCII block font. Each character is represented as 5 rows of 4 columns.
// The colon ':' is narrower (2 columns) — we special-case it.
const DIGIT_HEIGHT: usize = 5;

// Each row of a character glyph.
type Glyph = [&'static str; DIGIT_HEIGHT];

const ZERO: Glyph = ["████", "█  █", "█  █", "█  █", "████"];
const ONE: Glyph = ["  █ ", "  █ ", "  █ ", "  █ ", "  █ "];
const TWO: Glyph = ["████", "   █", "████", "█   ", "████"];
const THREE: Glyph = ["████", "   █", "████", "   █", "████"];
const FOUR: Glyph = ["█  █", "█  █", "████", "   █", "   █"];
const FIVE: Glyph = ["████", "█   ", "████", "   █", "████"];
const SIX: Glyph = ["████", "█   ", "████", "█  █", "████"];
const SEVEN: Glyph = ["████", "   █", "   █", "   █", "   █"];
const EIGHT: Glyph = ["████", "█  █", "████", "█  █", "████"];
const NINE: Glyph = ["████", "█  █", "████", "   █", "████"];
const COLON: Glyph = [" ", "█", " ", "█", " "];

fn glyph_for(c: char) -> Glyph {
    match c {
        '0' => ZERO,
        '1' => ONE,
        '2' => TWO,
        '3' => THREE,
        '4' => FOUR,
        '5' => FIVE,
        '6' => SIX,
        '7' => SEVEN,
        '8' => EIGHT,
        '9' => NINE,
        ':' => COLON,
        _ => [" ", " ", " ", " ", " "],
    }
}

/// Render a time string (e.g. `"01:29"`) into 5 lines of block text.
/// The caller can then print or draw these lines centred in the terminal.
pub fn render(time_str: &str) -> [String; DIGIT_HEIGHT] {
    let mut rows: [String; DIGIT_HEIGHT] = Default::default();
    for (i, row) in rows.iter_mut().enumerate() {
        let mut line = String::new();
        for ch in time_str.chars() {
            let glyph = glyph_for(ch);
            line.push_str(glyph[i]);
            line.push(' '); // single space gap between characters
        }
        *row = line;
    }
    rows
}

/// Measured width (in display columns) of the rendered output for `time_str`.
#[allow(dead_code)]
pub fn render_width(time_str: &str) -> u16 {
    // Each char contributes its glyph width + 1 gap space.
    // Glyph widths: digits = 4, colon = 1.
    time_str
        .chars()
        .map(|c| if c == ':' { 1u16 } else { 4u16 } + 1)
        .sum::<u16>()
        .saturating_sub(1) // no trailing gap after last char, but we added one —
                           // subtract to keep the API simple (close enough for centering)
}

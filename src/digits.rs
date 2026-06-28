const DIGIT_HEIGHT: usize = 5;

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

pub fn render(time_str: &str) -> [String; DIGIT_HEIGHT] {
    let mut rows: [String; DIGIT_HEIGHT] = Default::default();
    for (i, row) in rows.iter_mut().enumerate() {
        let mut line = String::new();
        for ch in time_str.chars() {
            let glyph = glyph_for(ch);
            line.push_str(glyph[i]);
            line.push(' ');
        }
        *row = line;
    }
    rows
}

#[allow(dead_code)]
pub fn render_width(time_str: &str) -> u16 {
    time_str
        .chars()
        .map(|c| if c == ':' { 1u16 } else { 4u16 } + 1)
        .sum::<u16>()
        .saturating_sub(1)
}

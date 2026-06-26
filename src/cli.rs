use std::time::Duration;

pub const USAGE: &str = "\
Usage: wtimer <duration>
       wtimer config [show | set <key> <value> | reset]

Duration formats:
  90         bare seconds
  90s        seconds (s suffix)
  5m         minutes
  1m30s      minutes and seconds composed
  1:30       MM:SS clock form
  1:30:00    HH:MM:SS clock form

Controls while running:
  space      pause / resume
  r          reset to full time
  +          add 15 seconds
  -          subtract 15 seconds
  s          open settings menu
  q / Esc    quit

Config keys (use with `wtimer config set`):
  color                 digit color: white, green, blue, cyan, magenta, yellow
  sound-enabled         true/false
  sound-file            path to a .oga/.wav/.ogg file
  sound-duration        seconds the alarm plays before stopping (default: 10)
  notification-enabled  true/false

Options:
  -h, --help   Show this help message

Examples:
  wtimer 90s
  wtimer 1:30
  wtimer 5m
  wtimer config
  wtimer config set color green
  wtimer config set sound-duration 15
  wtimer config set sound-enabled false
  wtimer config reset
";

// ─── Command enum ─────────────────────────────────────────────────────────────

/// Top-level command parsed from CLI arguments.
pub enum Command {
    /// Start the countdown timer with the given duration.
    Run(Duration),
    /// Inspect or modify the persisted config file.
    Config(ConfigSubcommand),
    /// Print help and exit.
    Help,
}

pub enum ConfigSubcommand {
    /// Print the current config to stdout.
    Show,
    /// Set a single config key to a value, then save.
    Set { key: String, value: String },
    /// Reset config to defaults.
    Reset,
}

/// Parse `std::env::args().skip(1)` into a `Command`.
pub fn parse_args(args: &[String]) -> Result<Command, String> {
    match args.first().map(String::as_str) {
        None => Err("No arguments provided.".into()),
        Some("-h") | Some("--help") => Ok(Command::Help),
        Some("config") => parse_config_subcommand(&args[1..]),
        Some(arg) => {
            let d = parse_duration(arg)?;
            Ok(Command::Run(d))
        }
    }
}

fn parse_config_subcommand(args: &[String]) -> Result<Command, String> {
    match args.first().map(String::as_str) {
        None | Some("show") => Ok(Command::Config(ConfigSubcommand::Show)),
        Some("reset") => Ok(Command::Config(ConfigSubcommand::Reset)),
        Some("set") => {
            if args.len() < 3 {
                return Err("Usage: wtimer config set <key> <value>".into());
            }
            Ok(Command::Config(ConfigSubcommand::Set {
                key: args[1].clone(),
                value: args[2].clone(),
            }))
        }
        Some(unknown) => Err(format!(
            "Unknown config subcommand '{unknown}'. Use: show, set, reset"
        )),
    }
}

/// Parse a human-friendly duration string into a `Duration`.
///
/// Accepts:
/// - Bare seconds:    `90`
/// - Unit suffixes:   `90s`, `5m`, `2h`, `1m30s`, `1h20m30s`
/// - Clock notation:  `MM:SS` or `HH:MM:SS`
pub fn parse_duration(input: &str) -> Result<Duration, String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("Duration cannot be empty.".into());
    }

    // Try clock form first: [H+:]MM:SS
    if s.contains(':') {
        return parse_clock(s);
    }

    // Try unit-suffix form or bare integer.
    parse_units(s)
}

fn parse_clock(s: &str) -> Result<Duration, String> {
    let parts: Vec<&str> = s.split(':').collect();
    match parts.len() {
        2 => {
            let m = parse_u64(parts[0], "minutes")?;
            let sec = parse_u64(parts[1], "seconds")?;
            if sec >= 60 {
                return Err(format!("Seconds value {} must be 0–59.", sec));
            }
            Ok(Duration::from_secs(m * 60 + sec))
        }
        3 => {
            let h = parse_u64(parts[0], "hours")?;
            let m = parse_u64(parts[1], "minutes")?;
            let sec = parse_u64(parts[2], "seconds")?;
            if m >= 60 {
                return Err(format!("Minutes value {} must be 0–59.", m));
            }
            if sec >= 60 {
                return Err(format!("Seconds value {} must be 0–59.", sec));
            }
            Ok(Duration::from_secs(h * 3600 + m * 60 + sec))
        }
        _ => Err(format!("Invalid clock format '{}'. Use MM:SS or HH:MM:SS.", s)),
    }
}

fn parse_units(s: &str) -> Result<Duration, String> {
    // If there are no letters, treat the whole thing as bare seconds.
    if s.chars().all(|c| c.is_ascii_digit()) {
        let secs = parse_u64(s, "seconds")?;
        return Ok(Duration::from_secs(secs));
    }

    let mut total_secs: u64 = 0;
    let mut remaining = s;

    // Walk through the string consuming (digits)(unit) pairs.
    while !remaining.is_empty() {
        // Read digits.
        let digit_end = remaining
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(remaining.len());
        if digit_end == 0 {
            return Err(format!(
                "Expected a number before '{}' in '{}'.",
                &remaining[..1],
                s
            ));
        }
        let value = parse_u64(&remaining[..digit_end], "value")?;
        remaining = &remaining[digit_end..];

        // Read a single unit character.
        let unit = remaining.chars().next().ok_or_else(|| {
            format!(
                "Expected a unit (h/m/s) after the number in '{}'. \
                 Use '{}s' for seconds.",
                s, value
            )
        })?;
        remaining = &remaining[unit.len_utf8()..];

        match unit {
            'h' => total_secs += value * 3600,
            'm' => total_secs += value * 60,
            's' => total_secs += value,
            other => {
                return Err(format!(
                    "Unknown unit '{}' in '{}'. Use h, m, or s.",
                    other, s
                ));
            }
        }
    }

    Ok(Duration::from_secs(total_secs))
}

fn parse_u64(s: &str, label: &str) -> Result<u64, String> {
    s.parse::<u64>()
        .map_err(|_| format!("'{}' is not a valid {}.", s, label))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    #[test]
    fn bare_integer() {
        assert_eq!(parse_duration("90").unwrap(), secs(90));
    }

    #[test]
    fn seconds_suffix() {
        assert_eq!(parse_duration("90s").unwrap(), secs(90));
    }

    #[test]
    fn minutes_suffix() {
        assert_eq!(parse_duration("5m").unwrap(), secs(300));
    }

    #[test]
    fn hours_suffix() {
        assert_eq!(parse_duration("2h").unwrap(), secs(7200));
    }

    #[test]
    fn minutes_and_seconds() {
        assert_eq!(parse_duration("1m30s").unwrap(), secs(90));
    }

    #[test]
    fn hours_minutes_seconds() {
        assert_eq!(parse_duration("1h20m30s").unwrap(), secs(4830));
    }

    #[test]
    fn clock_mm_ss() {
        assert_eq!(parse_duration("1:30").unwrap(), secs(90));
    }

    #[test]
    fn clock_hh_mm_ss() {
        assert_eq!(parse_duration("1:00:00").unwrap(), secs(3600));
    }

    #[test]
    fn clock_zero() {
        // Zero is technically valid to parse; the caller decides if it's useful.
        assert_eq!(parse_duration("0:00").unwrap(), secs(0));
    }

    #[test]
    fn invalid_seconds_in_clock() {
        assert!(parse_duration("1:60").is_err());
    }

    #[test]
    fn invalid_unit() {
        assert!(parse_duration("5x").is_err());
    }

    #[test]
    fn empty_string() {
        assert!(parse_duration("").is_err());
    }

    #[test]
    fn letters_only() {
        assert!(parse_duration("abc").is_err());
    }

    #[test]
    fn with_whitespace() {
        assert_eq!(parse_duration("  60s  ").unwrap(), secs(60));
    }
}

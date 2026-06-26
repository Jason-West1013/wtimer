use std::process::Command;

const DEFAULT_SOUND: &str =
    "/usr/share/sounds/freedesktop/stereo/alarm-clock-elapsed.oga";

/// Fire all finish alerts. Every step is best-effort — if a binary is missing
/// or returns an error, we continue to the next one rather than panicking.
/// This keeps the timer functional on minimal or headless Linux systems.
pub fn fire() {
    // 1. Terminal bell — always works, zero dependencies.
    print!("\x07");

    // 2. Sound via PipeWire (pw-play) or PulseAudio (paplay) as a fallback.
    let sound_file = std::env::var("WTIMER_SOUND")
        .unwrap_or_else(|_| DEFAULT_SOUND.to_string());

    let played = Command::new("pw-play")
        .arg(&sound_file)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if !played {
        let _ = Command::new("paplay").arg(&sound_file).status();
    }

    // 3. Desktop notification.
    let _ = Command::new("notify-send")
        .args(["wtimer", "Time's up! ⏱"])
        .status();
}

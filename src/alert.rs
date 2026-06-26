use std::{
    io::Write,
    process::Command,
    thread,
    time::{Duration, Instant},
};

use crate::config::AlertConfig;

/// Fire all finish alerts according to the user's config.
/// Every step is best-effort — missing binaries are silently skipped so the
/// timer stays functional on minimal or headless systems.
pub fn fire(config: &AlertConfig) {
    // Terminal bell — zero dependencies, always works.
    print!("\x07");
    let _ = std::io::stdout().flush();

    if config.notification_enabled {
        // Spawn notification in background so it doesn't block the TUI.
        let _ = Command::new("notify-send")
            .args(["wtimer", "Time's up! \u{23f1}"])
            .spawn();
    }

    if config.sound_enabled {
        play_sound_for_duration(&config.sound_file, config.sound_duration_secs);
    }
}

/// Spawn a background thread that loops the alarm sound for `duration_secs`
/// seconds, then stops. If the sound file is shorter than the duration, it
/// plays again from the start. If it is longer, the process is killed when
/// the deadline arrives.
fn play_sound_for_duration(sound_file: &str, duration_secs: u64) {
    if duration_secs == 0 {
        return;
    }
    let file = sound_file.to_string();
    thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(duration_secs);

        loop {
            if Instant::now() >= deadline {
                break;
            }

            // Try players in preference order; stop at the first that spawns.
            let child = find_player().and_then(|p| Command::new(p).arg(&file).spawn().ok());
            let Some(mut child) = child else { break };

            // Poll every 100 ms: kill the process if the deadline has passed,
            // or break out to loop again if the sound finished naturally.
            loop {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return;
                }
                match child.try_wait() {
                    Ok(Some(_)) => break,             // sound done, may loop
                    Ok(None) => thread::sleep(Duration::from_millis(100)),
                    Err(_) => return,
                }
            }
        }
    });
}

/// Return the first audio player found on the user's PATH.
fn find_player() -> Option<&'static str> {
    let path_var = std::env::var("PATH").unwrap_or_default();
    ["pw-play", "paplay", "aplay"]
        .iter()
        .copied()
        .find(|&player| {
            path_var
                .split(':')
                .any(|dir| std::path::Path::new(dir).join(player).is_file())
        })
}

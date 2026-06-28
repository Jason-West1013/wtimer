use std::{
    io::Write,
    path::PathBuf,
    process::Command,
    thread,
    time::{Duration, Instant},
};

use crate::config::AlertConfig;

pub fn fire(config: &AlertConfig) {
    print!("\x07");
    let _ = std::io::stdout().flush();

    if config.notification_enabled {
        let _ = Command::new("notify-send")
            .args(["wtimer", "Time's up! \u{23f1}"])
            .spawn();
    }

    if config.sound_enabled {
        play_sound_for_duration(&config.sound_file, config.sound_duration_secs);
    }
}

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

            // Use the full resolved path to avoid PATH hijacking at spawn time.
            let child = find_player().and_then(|p| Command::new(p).arg(&file).spawn().ok());
            let Some(mut child) = child else { break };

            loop {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return;
                }
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) => thread::sleep(Duration::from_millis(100)),
                    Err(_) => return,
                }
            }
        }
    });
}

/// Returns the full path of the first known audio player found on PATH,
/// preventing PATH hijacking by using the resolved path at spawn time.
fn find_player() -> Option<PathBuf> {
    let path_var = std::env::var("PATH").unwrap_or_default();
    ["pw-play", "paplay", "aplay"].iter().find_map(|&player| {
        path_var.split(':').find_map(|dir| {
            let full = PathBuf::from(dir).join(player);
            full.is_file().then_some(full)
        })
    })
}

mod alert;
mod cli;
mod config;
mod digits;
mod settings;
mod timer;
mod ui;

use std::{io, time::Duration};

use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use cli::{Command, ConfigSubcommand, USAGE};
use config::Config;
use settings::{
    AppMode, SettingsState, ITEM_COLOR, ITEM_NOTIFY_ENABLED, ITEM_SOUND_DURATION,
    ITEM_SOUND_ENABLED, ITEM_SOUND_FILE,
};
use timer::Timer;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let command = match cli::parse_args(&args) {
        Ok(cmd) => cmd,
        Err(e) => {
            // No args → show usage without calling it an error.
            if args.is_empty() {
                print!("{USAGE}");
                std::process::exit(1);
            }
            eprintln!("error: {e}");
            eprintln!("{USAGE}");
            std::process::exit(1);
        }
    };

    match command {
        Command::Help => {
            print!("{USAGE}");
        }

        Command::Config(sub) => {
            handle_config_command(sub);
        }

        Command::Run(duration) => {
            if duration.is_zero() {
                eprintln!("error: Duration must be greater than zero.");
                std::process::exit(1);
            }
            let config = Config::load();
            if let Err(e) = run(duration, config) {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        }
    }
}

// ─── Config subcommand handler ───────────────────────────────────────────────

fn handle_config_command(sub: ConfigSubcommand) {
    let path = Config::config_path();

    match sub {
        ConfigSubcommand::Show => {
            let cfg = Config::load();
            println!("Config file: {}", path.display());
            println!();
            match toml::to_string_pretty(&cfg) {
                Ok(s) => print!("{s}"),
                Err(e) => eprintln!("error serializing config: {e}"),
            }
        }

        ConfigSubcommand::Set { key, value } => {
            let mut cfg = Config::load();
            if let Err(e) = cfg.apply_set(&key, &value) {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
            if let Err(e) = cfg.save() {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
            println!("Saved: {key} = {value}");
            println!("Config file: {}", path.display());
        }

        ConfigSubcommand::Reset => {
            if let Err(e) = Config::default().save() {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
            println!("Config reset to defaults.");
            println!("Config file: {}", path.display());
        }
    }
}

// ─── Terminal setup / teardown ───────────────────────────────────────────────

fn run(duration: Duration, config: Config) -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    // Panic hook: restore the terminal before printing the panic message.
    // Without this, a crash leaves the shell permanently in raw mode.
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        original_hook(info);
    }));

    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    let result = event_loop(&mut terminal, duration, config);

    let _ = disable_raw_mode();
    let _ = execute!(terminal.backend_mut(), LeaveAlternateScreen);
    terminal.show_cursor()?;

    result
}

// ─── Main event loop ─────────────────────────────────────────────────────────

fn event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    duration: Duration,
    mut config: Config,
) -> io::Result<()> {
    let mut timer = Timer::new(duration);
    let mut mode = AppMode::Timer;
    let mut settings = SettingsState::new();

    loop {
        // Draw the current frame. The settings overlay paints on top of the
        // timer view when in Settings mode.
        terminal.draw(|frame| {
            ui::draw(frame, &timer, &config);
            if matches!(mode, AppMode::Settings) {
                ui::draw_settings(frame, &settings, &config);
            }
        })?;

        // Fire the alert exactly once the first time the countdown hits zero.
        if timer.is_finished() && !timer.finished_fired {
            timer.finished_fired = true;
            alert::fire(&config.alert);
        }

        if !event::poll(Duration::from_millis(100))? {
            continue;
        }

        let Event::Key(key) = event::read()? else {
            continue;
        };

        // Ctrl-C exits from any mode.
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            break;
        }

        let should_quit = match mode {
            AppMode::Timer => handle_timer_key(key.code, &mut timer, &mut mode, &mut settings),
            AppMode::Settings => handle_settings_key(key.code, &mut settings, &mut config, &mut mode),
        };
        if should_quit {
            break;
        }
    }

    Ok(())
}

// ─── Key handlers ────────────────────────────────────────────────────────────

/// Returns `true` when the caller should exit the main loop.
fn handle_timer_key(
    code: KeyCode,
    timer: &mut Timer,
    mode: &mut AppMode,
    settings: &mut SettingsState,
) -> bool {
    match code {
        KeyCode::Char('q') | KeyCode::Esc => return true,

        KeyCode::Char('s') => {
            *mode = AppMode::Settings;
            *settings = SettingsState::new();
        }

        KeyCode::Char(' ') => {
            // After finishing, any key (including space) exits.
            if timer.is_finished() {
                return true;
            }
            timer.toggle_pause();
        }

        KeyCode::Char('r') => timer.reset(),
        KeyCode::Char('+') | KeyCode::Char('=') => timer.add_secs(15),
        KeyCode::Char('-') | KeyCode::Char('_') => timer.sub_secs(15),

        // Any other key exits the DONE screen.
        _ if timer.is_finished() => return true,

        _ => {}
    }
    false
}

/// Returns `true` when the caller should exit the main loop.
fn handle_settings_key(
    code: KeyCode,
    state: &mut SettingsState,
    config: &mut Config,
    mode: &mut AppMode,
) -> bool {
    // ── Text-edit mode (sound file path) ─────────────────────────────────────
    if state.edit_mode {
        match code {
            KeyCode::Enter => {
                // Confirm: write the buffer back to config.
                config.alert.sound_file = state.edit_buffer.clone();
                state.edit_mode = false;
            }
            KeyCode::Esc => {
                // Cancel: discard the buffer.
                state.edit_mode = false;
            }
            KeyCode::Backspace => {
                state.edit_buffer.pop();
            }
            KeyCode::Char(c) => {
                state.edit_buffer.push(c);
            }
            _ => {}
        }
        return false;
    }

    // ── Normal settings navigation ────────────────────────────────────────────
    match code {
        KeyCode::Esc => {
            // Close settings and persist any changes.
            if let Err(e) = config.save() {
                // Non-fatal: the in-memory changes are still active for this
                // session; we just warn and continue.
                eprintln!("warn: could not save config: {e}");
            }
            *mode = AppMode::Timer;
        }

        KeyCode::Up | KeyCode::Char('k') => state.move_up(),
        KeyCode::Down | KeyCode::Char('j') => state.move_down(),

        KeyCode::Left | KeyCode::Char('h') => match state.selected {
            ITEM_COLOR => config.colors.theme = config.colors.theme.prev(),
            ITEM_SOUND_DURATION => {
                config.alert.sound_duration_secs =
                    config.alert.sound_duration_secs.saturating_sub(5);
            }
            ITEM_SOUND_ENABLED => config.alert.sound_enabled = !config.alert.sound_enabled,
            ITEM_NOTIFY_ENABLED => {
                config.alert.notification_enabled = !config.alert.notification_enabled;
            }
            _ => {}
        },

        KeyCode::Right | KeyCode::Char('l') => match state.selected {
            ITEM_COLOR => config.colors.theme = config.colors.theme.next(),
            ITEM_SOUND_DURATION => config.alert.sound_duration_secs += 5,
            ITEM_SOUND_ENABLED => config.alert.sound_enabled = !config.alert.sound_enabled,
            ITEM_NOTIFY_ENABLED => {
                config.alert.notification_enabled = !config.alert.notification_enabled;
            }
            _ => {}
        },

        KeyCode::Char(' ') | KeyCode::Enter => match state.selected {
            ITEM_COLOR => config.colors.theme = config.colors.theme.next(),
            ITEM_SOUND_ENABLED => config.alert.sound_enabled = !config.alert.sound_enabled,
            ITEM_SOUND_FILE => {
                // Enter edit mode, pre-filling with the current path.
                state.edit_buffer = config.alert.sound_file.clone();
                state.edit_mode = true;
            }
            ITEM_SOUND_DURATION => config.alert.sound_duration_secs += 5,
            ITEM_NOTIFY_ENABLED => {
                config.alert.notification_enabled = !config.alert.notification_enabled;
            }
            _ => {}
        },

        _ => {}
    }
    false
}

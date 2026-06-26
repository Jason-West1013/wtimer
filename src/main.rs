mod alert;
mod cli;
mod digits;
mod timer;
mod ui;

use std::{
    io,
    time::Duration,
};

use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use cli::USAGE;
use timer::Timer;

fn main() {
    // --- Argument parsing ---
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        print!("{USAGE}");
        std::process::exit(if args.is_empty() { 1 } else { 0 });
    }

    let duration = match cli::parse_duration(&args[0]) {
        Ok(d) if d.is_zero() => {
            eprintln!("error: Duration must be greater than zero.");
            eprintln!("{USAGE}");
            std::process::exit(1);
        }
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: {e}");
            eprintln!("{USAGE}");
            std::process::exit(1);
        }
    };

    if let Err(e) = run(duration) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run(duration: Duration) -> io::Result<()> {
    // Set up the terminal. The panic hook below ensures we restore it even on
    // a crash, so the shell is never left in raw mode.
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    // Install a panic hook that restores the terminal before printing the panic
    // message. Without this, a bug would leave the shell in raw mode.
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        original_hook(info);
    }));

    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    let result = event_loop(&mut terminal, duration);

    // Always restore the terminal before returning, regardless of result.
    let _ = disable_raw_mode();
    let _ = execute!(terminal.backend_mut(), LeaveAlternateScreen);
    terminal.show_cursor()?;

    result
}

fn event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    duration: Duration,
) -> io::Result<()> {
    let mut timer = Timer::new(duration);

    loop {
        terminal.draw(|frame| ui::draw(frame, &timer))?;

        // Fire the alert exactly once when the timer first reaches zero.
        if timer.is_finished() && !timer.finished_fired {
            timer.finished_fired = true;
            alert::fire();
        }

        // Poll for key events; redraw roughly 10x per second.
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                // Ctrl-C always exits.
                if key.modifiers.contains(KeyModifiers::CONTROL)
                    && key.code == KeyCode::Char('c')
                {
                    break;
                }

                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,

                    KeyCode::Char(' ') => {
                        // After finishing, spacebar exits (same as q).
                        if timer.is_finished() {
                            break;
                        }
                        timer.toggle_pause();
                    }

                    KeyCode::Char('r') => timer.reset(),

                    KeyCode::Char('+') | KeyCode::Char('=') => timer.add_secs(15),

                    KeyCode::Char('-') | KeyCode::Char('_') => timer.sub_secs(15),

                    // Any key exits the "DONE" screen.
                    _ if timer.is_finished() => break,

                    _ => {}
                }
            }
        }
    }

    Ok(())
}

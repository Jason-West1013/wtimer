# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo build                  # debug build
cargo build --release        # release build (with strip=true)
cargo test                   # all 24 unit tests
cargo test <test_name>       # single test, e.g. cargo test clock_mm_ss
cargo run -- 90s             # run the timer
cargo run -- config          # show config
cargo run -- config set color green
```

## Architecture

The app is a single binary with no subprocesses at runtime except for optional alert tools (`pw-play`/`paplay`, `notify-send`).

**Module responsibilities:**

- `main.rs` — entry point; dispatches CLI commands; owns the terminal lifecycle (raw mode, alternate screen, panic hook for restore); runs the event loop with a `~100ms` poll tick
- `cli.rs` — parses `std::env::args` into a `Command` enum (`Run(Duration)`, `Config(ConfigSubcommand)`, `Help`); contains `parse_duration()` which is unit-tested
- `config.rs` — `Config` struct serialized to `~/.config/wtimer/config.toml` via `serde` + `toml`; `Config::load()` silently falls back to defaults on any error; `Config::apply_set()` handles `wtimer config set <key> <value>`
- `timer.rs` — drift-free countdown using `std::time::Instant`; tracks `elapsed_accumulated` so pause/resume stays accurate; unit-tested in isolation
- `ui.rs` — all ratatui rendering; `draw()` for the timer view, `draw_settings()` for the modal overlay; `format_time()` is unit-tested
- `digits.rs` — 5-row block-character font; `render(time_str)` returns `[String; 5]`
- `alert.rs` — fires terminal bell, `notify-send`, and loops a sound player in a background thread for `sound_duration_secs`; gracefully skips missing binaries
- `settings.rs` — `SettingsState` (cursor + text-edit buffer) and `AppMode` enum; the `ITEM_*` constants are shared between `main.rs` (key handling) and `ui.rs` (rendering) to keep item indices in sync

**Settings flow:** Pressing `s` switches `AppMode` to `Settings`. `handle_settings_key()` in `main.rs` mutates `Config` in place; `Esc` calls `config.save()` and returns to `AppMode::Timer`.

**Color urgency override:** The theme color from config applies only in normal state. The last 10s force yellow and last 5s force red — this logic lives in `ui::draw()` and is intentional/not configurable.

**Alert sound looping:** `play_sound_for_duration()` in `alert.rs` spawns a thread that repeatedly spawns the player process until a `deadline: Instant` is reached, then kills the child process. This handles sound files shorter or longer than the configured duration.

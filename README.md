# wtimer

A terminal countdown timer built for workout rest periods.

Big ASCII digits, keyboard controls, and an audible + desktop notification alert
when time runs out. Zero config — just type a time and go.

```
$ wtimer 1:30
```

```
┌────────────── Rest Timer ──────────────┐
│                                        │
│  ████   ████    ████  █  ████   ████   │
│  █  █   █  █    █  █  █  █  █   █  █   │
│  █  █ : █  █    █  █  █  ████   ████   │
│  █  █   █  █    █  █  █      █  █  █   │
│  ████   ████    ████  █  ████   ████   │
│                                        │
│  [space] pause  [r] reset  [+/-] ±15s  [q] quit  │
└────────────────────────────────────────┘
```

## Install

```bash
git clone <your-repo-url>
cd wtimer
cargo build --release
# Binary is at target/release/wtimer
# Optionally copy to somewhere on your PATH:
cp target/release/wtimer ~/.local/bin/
```

## Usage

```bash
wtimer 90        # 90 seconds
wtimer 90s       # 90 seconds (explicit suffix)
wtimer 5m        # 5 minutes
wtimer 1m30s     # 1 minute 30 seconds
wtimer 1:30      # MM:SS clock format
wtimer 1:30:00   # HH:MM:SS clock format
wtimer -h        # show help
```

## Controls

| Key         | Action                    |
|-------------|---------------------------|
| `space`     | Pause / resume            |
| `r`         | Reset to full time        |
| `+` or `=`  | Add 15 seconds            |
| `-` or `_`  | Subtract 15 seconds       |
| `q` / `Esc` | Quit                      |
| `Ctrl-C`    | Quit                      |

## Alert on finish

When the countdown reaches zero, `wtimer` will:

1. Play an audio alert (via `pw-play` or `paplay`)
2. Pop a desktop notification via `notify-send`
3. Emit a terminal bell as a guaranteed fallback

### Custom sound

Set the `WTIMER_SOUND` environment variable to any `.oga`, `.wav`, or `.ogg` file:

```bash
WTIMER_SOUND=/path/to/your/beep.wav wtimer 90s
```

Default: `/usr/share/sounds/freedesktop/stereo/alarm-clock-elapsed.oga`

## Dependencies

Runtime (optional — the timer works without them, alerts degrade gracefully):

- **`pw-play`** or **`paplay`** — for audio alerts (PipeWire / PulseAudio)
- **`notify-send`** — for desktop notifications (`libnotify`)

These are installed by default on most Fedora / GNOME desktops.

## Development

```bash
cargo build          # debug build
cargo test           # run unit tests (24 tests)
cargo build --release  # optimised release build
```

## License

MIT

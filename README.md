# wtimer

A terminal countdown timer built for workout rest periods.

Big ASCII digits, keyboard controls, and an audible + desktop notification alert
when time runs out. Fully configurable — customize colors, alerts, and alarm duration
via CLI or an in-app settings menu.

```
$ wtimer 2:30
```

```
┌───────────────────────── Rest Timer ─────────────────────────┐
│                                                              │
│                    ████ ████   ████ ████                     │
│                    █  █    █ █    █ █  █                     │
│                    █  █ ████   ████ █  █                     │
│                    █  █ █    █    █ █  █                     │
│                    ████ ████   ████ ████                     │
│                                                              │
│ [space] pause  [r] reset  [+/-] ±15s  [s] settings  [q] quit │
└──────────────────────────────────────────────────────────────┘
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
| `s`         | Open settings menu        |
| `q` / `Esc` | Quit                      |
| `Ctrl-C`    | Quit                      |

## Configuration

Config is persisted to `~/.config/wtimer/config.toml` and can be edited three ways:

### CLI config commands

```bash
wtimer config                               # show current config
wtimer config set color green               # change digit color theme
wtimer config set sound-duration 15         # alarm plays for 15 seconds
wtimer config set sound-enabled false       # disable sound alert
wtimer config set notification-enabled off  # disable notifications
wtimer config set sound-file /path/to/beep.wav
wtimer config reset                         # restore defaults
```

### Settings menu (in-app)

Press `s` while the timer runs to open the settings overlay. Navigate with `↑↓`, toggle/change values with `←→` or `space`, edit the sound file path with `↵`, and press `Esc` to save and close.

### Config options

| Option | Values | Default |
|--------|--------|---------|
| `color` | white, green, blue, cyan, magenta, yellow | white |
| `sound-enabled` | true / false | true |
| `sound-file` | path to `.oga` / `.wav` / `.ogg` | system alarm sound |
| `sound-duration` | seconds the alarm plays | 10 |
| `notification-enabled` | true / false | true |

**Note:** Urgency colors (yellow at 10s, red at 5s) always override the chosen theme color so the final seconds stand out.

## Dependencies

**Optional at runtime** — the timer works without them; alerts degrade gracefully:

- **`pw-play`** or **`paplay`** — for audio alerts (PipeWire / PulseAudio)
- **`notify-send`** — for desktop notifications (`libnotify`)

These are installed by default on most Fedora / GNOME desktops. If either is missing, the timer still works — just without that alert type.

## Development

```bash
cargo build          # debug build
cargo test           # run unit tests (24 tests)
cargo build --release  # optimised release build
```

## License

MIT

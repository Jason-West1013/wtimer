/// Which screen the app is currently showing.
pub enum AppMode {
    Timer,
    Settings,
}

/// Indices of the rows in the settings menu — used in both main.rs (key
/// handling) and ui.rs (rendering) so they stay in sync.
pub const ITEM_COLOR: usize = 0;
pub const ITEM_SOUND_ENABLED: usize = 1;
pub const ITEM_SOUND_FILE: usize = 2;
pub const ITEM_SOUND_DURATION: usize = 3;
pub const ITEM_NOTIFY_ENABLED: usize = 4;
pub const ITEM_COUNT: usize = 5;

/// State for the settings overlay (cursor position, text-edit mode).
pub struct SettingsState {
    /// Which row is highlighted (0..ITEM_COUNT).
    pub selected: usize,
    /// True while the user is typing a new sound-file path.
    pub edit_mode: bool,
    /// Scratch buffer for in-progress text edits.
    pub edit_buffer: String,
}

impl SettingsState {
    pub fn new() -> Self {
        Self {
            selected: 0,
            edit_mode: false,
            edit_buffer: String::new(),
        }
    }

    pub fn move_up(&mut self) {
        if self.selected == 0 {
            self.selected = ITEM_COUNT - 1;
        } else {
            self.selected -= 1;
        }
    }

    pub fn move_down(&mut self) {
        self.selected = (self.selected + 1) % ITEM_COUNT;
    }
}

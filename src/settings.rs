pub enum AppMode {
    Timer,
    Settings,
}

pub const ITEM_COLOR: usize = 0;
pub const ITEM_SOUND_ENABLED: usize = 1;
pub const ITEM_SOUND_FILE: usize = 2;
pub const ITEM_SOUND_DURATION: usize = 3;
pub const ITEM_NOTIFY_ENABLED: usize = 4;
pub const ITEM_COUNT: usize = 5;

pub struct SettingsState {
    pub selected: usize,
    pub edit_mode: bool,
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

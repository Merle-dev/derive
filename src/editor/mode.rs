use std::io::stdout;

use crossterm::{cursor::SetCursorStyle, execute};

use crate::{editor::Editor, keys::Mode};

impl Editor {
    pub fn into_normal_mode(&mut self) {
        self.mode = Mode::Normal;
        self.key_map.set_mode(Mode::Normal);
        execute!(stdout(), SetCursorStyle::SteadyBlock).unwrap();
        self.selection = None;
    }
    pub fn into_insert_mode(&mut self) {
        self.mode = Mode::Insert;
        self.key_map.set_mode(Mode::Insert);
        execute!(stdout(), SetCursorStyle::SteadyBar).unwrap();
        self.selection = None;
    }
    pub fn into_visual_mode(&mut self) {
        self.mode = Mode::Visual;
        self.key_map.set_mode(Mode::Visual);
        execute!(stdout(), SetCursorStyle::SteadyUnderScore).unwrap();
        self.selection = self.cursor;
    }
}

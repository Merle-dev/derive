use ratatui::layout::Position;
use ropey::Rope;

use crate::{Context, components::buffer::TextBuffer, editor::Cursor};

impl TextBuffer {
    pub fn cursor_up(&mut self, _rope: &Rope) {
        self.true_cursor.y = self.true_cursor.y.saturating_sub(1);
    }
    pub fn cursor_down(&mut self, rope: &Rope) {
        let last_line = rope.len_lines().saturating_sub(1);
        self.true_cursor.y = (self.true_cursor.y + 1).min(last_line);
    }

    pub fn cursor_left(&mut self, rope: &Rope) {
        let max_col = self.line_end(rope);
        self.true_cursor.x = self.true_cursor.x.min(max_col).saturating_sub(1);

        self.extend = None;
    }
    pub fn cursor_right(&mut self, rope: &Rope) {
        let max_col = self.line_end(rope);
        self.true_cursor.x = (self.true_cursor.x + 1).min(max_col);

        self.extend = Some(self.true_cursor.x);
    }

    pub fn cursor_extend(&mut self, rope: &Rope) {
        let max_col = self.line_end(rope);
        if let Some(extend) = self.extend {
            self.true_cursor.x = max_col.min(extend);
        } else {
            self.true_cursor.x = max_col.min(self.true_cursor.x);
        }
    }

    pub fn set_line<'a, 'b>(&'a mut self, line: &'b str, rope: &Rope) {
        if line != "0" {
            if let Ok(n) = line.parse::<usize>() {
                self.true_cursor.y = n.saturating_sub(1).min(rope.len_lines() - 1);
                self.true_cursor.x = 0;
            }
        }
    }

    pub fn handle_scroll(&mut self) {
        if self.true_cursor.y < self.scroll.y {
            self.scroll.y = self.true_cursor.y;
        }
        if let Some(last_rect) = self.last_rect.get() {
            if self.true_cursor.y > (self.scroll.y + last_rect.height as usize - 1) {
                self.scroll.y = self.true_cursor.y - last_rect.height as usize + 1;
            }
        }
    }
    pub(crate) fn update_show_cursor(&mut self) {
        self.show_cursor = Position {
            x: self.true_cursor.x.saturating_sub(self.scroll.x) as u16,
            y: self.true_cursor.y.saturating_sub(self.scroll.y) as u16,
        }
    }

    pub(crate) fn update_app_cursor<'a, 'b>(&'a self, ctx: &'b mut Context) {
        if let Some(last_rect) = self.last_rect.get() {
            ctx.editor.cursor = Some(Cursor {
                position: self.show_cursor,
                rect: last_rect,
                scroll: self.scroll.y,
            });
        }
    }

    pub(crate) fn clamp_cursor(&mut self, rope: &Rope) {
        let last_line = rope.len_lines().saturating_sub(1);
        if self.true_cursor.y > last_line {
            self.true_cursor.y = last_line;
        }

        let max_col = self.line_end(rope);
        if self.true_cursor.x > max_col {
            self.true_cursor.x = max_col;
        }
    }

    pub(crate) fn update_cursor(&mut self, ctx: &mut Context) {
        let rope = self.get_rope(ctx).unwrap();
        self.handle_scroll();
        self.cursor_extend(rope);
        self.update_show_cursor();
        self.update_app_cursor(ctx);
    }

    pub(super) fn line_end(&self, rope: &Rope) -> usize {
        let Some(line) = rope.get_line(self.true_cursor.y) else {
            return 0;
        };
        let mut len = line.len_chars();
        if len > 0 && line.char(len - 1) == '\n' {
            len -= 1;
        }
        if len > 0 && line.char(len - 1) == '\r' {
            len -= 1;
        }
        len
    }
}

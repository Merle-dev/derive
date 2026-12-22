use ropey::Rope;

use crate::{
    Context,
    components::buffer::{TextBuffer, TruePosition},
};

impl TextBuffer {
    pub(crate) fn to_end(&mut self, rope: &Rope) {
        let max_col_line = self.line_end(rope);
        self.true_cursor.x = max_col_line;
        self.extend = Some(max_col_line);
    }

    pub(crate) fn to_start(&mut self) {
        self.true_cursor.x = 0;
        self.extend = None;
    }

    pub(crate) fn next_line(&mut self, rope: &mut Rope) {
        let char_idx = rope.try_line_to_char(self.true_cursor.y).unwrap() + self.true_cursor.x;
        rope.insert(char_idx, "\n");

        self.true_cursor.x = 0;
        self.true_cursor.y += 1;
        self.extend = None;
    }

    pub(crate) fn add(&mut self, rope: &mut Rope, ch: char) {
        let char_idx = rope.try_line_to_char(self.true_cursor.y).unwrap() + self.true_cursor.x;
        rope.insert(char_idx, &ch.to_string());
        self.cursor_right(rope);
    }
    pub(crate) fn delete(&mut self, rope: &mut Rope) {
        let line_start = rope.try_line_to_char(self.true_cursor.y).unwrap();
        let char_idx = line_start + self.true_cursor.x;
        if char_idx < rope.len_chars() {
            rope.remove(char_idx..=char_idx);
            self.extend = None;
        }
    }

    pub(crate) fn delete_range(&mut self, ctx: &mut Context) {
        if let Some(selection) = ctx.editor.selection {
            let rope = self.get_rope(ctx).unwrap();
            let (a, b) = self.min_max_selection(selection.position);

            // TODO Error scroll messes up cursor because scroll could not be previous scroll

            let a = self.pos_to_true_pos(a);
            let b = self.pos_to_true_pos(b);

            let start = rope.try_line_to_char(a.y).unwrap() + a.x;
            let end = rope.try_line_to_char(b.y).unwrap() + b.x;

            if rope.try_remove(start..=end).is_ok() {
                self.extend = None;
                self.clamp_cursor(rope);
                ctx.editor.into_normal_mode();
            } else if rope.try_remove(start..end).is_ok() {
                self.extend = None;
                self.clamp_cursor(rope);
                ctx.editor.into_normal_mode();
            }
        }
    }

    pub(crate) fn remove(&mut self, rope: &mut Rope) {
        let char_idx = rope.line_to_char(self.true_cursor.y) + self.true_cursor.x - 1;
        if self.true_cursor != TruePosition::default() {
            if self.true_cursor.x == 0 {
                self.true_cursor.y = self.true_cursor.y.saturating_sub(1);
                self.true_cursor.x = rope.line(self.true_cursor.y).len_chars() - 1;
            } else {
                self.true_cursor.x -= 1;
            }
        }

        if rope.try_remove(char_idx..=char_idx).is_ok() {
            self.extend = None;
        }
    }
}

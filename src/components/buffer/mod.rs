use std::cell::Cell;

use crossterm::event::KeyCode;
use ratatui::{
    buffer::Buffer,
    layout::{Position, Rect},
};
use ropey::Rope;

mod cursor;
mod editing;
mod menu;
mod movement;
mod render;

use crate::{
    Context, components::UIComponentTrait, editor::document::FilePath, event::CommandEvent,
    keys::Mode,
};

#[derive(Default, PartialEq, Clone, Copy)]
pub struct TruePosition {
    x: usize,
    y: usize,
}

pub struct TextBuffer {
    show_cursor: Position,
    true_cursor: TruePosition,
    scroll: TruePosition,
    extend: Option<usize>,

    file: FilePath,
    last_rect: Cell<Option<Rect>>,
}

impl TruePosition {
    pub fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}

impl TextBuffer {
    pub fn new(file: FilePath) -> Self {
        Self {
            show_cursor: Position::default(),
            true_cursor: TruePosition::default(),
            scroll: TruePosition::default(),
            extend: None,
            last_rect: Cell::new(None),
            file,
        }
    }

    pub fn file(&self) -> FilePath {
        self.file.clone()
    }

    pub(crate) fn get_rope<'a, 'b>(&'a self, ctx: &'b mut Context) -> Option<&'b mut Rope> {
        let id = self.file.clone();
        ctx.buffers.0.get_mut(&id).map(|doc| &mut doc.rope)
    }

    pub(crate) fn update_last_pos(&self, rect: Rect) {
        self.last_rect.set(Some(rect));
    }

    pub(crate) fn min_max_selection(&self, position: Position) -> (Position, Position) {
        if (position.y, position.x) <= (self.show_cursor.y, self.show_cursor.x) {
            (position, self.show_cursor)
        } else {
            (self.show_cursor, position)
        }
    }
    pub(crate) fn pos_to_true_pos(&self, position: Position) -> TruePosition {
        TruePosition {
            x: position.x as usize + self.scroll.x,
            y: position.y as usize + self.scroll.y,
        }
    }
}

impl UIComponentTrait for TextBuffer {
    fn is_visible(&self, _ctx: &mut Context) -> bool {
        true
    }

    fn captures_input(&self, _ctx: &mut Context) -> bool {
        true
    }
    fn kb_input(
        &mut self,
        key_event: crossterm::event::KeyEvent,
        ctx: &mut Context,
    ) -> Option<crossterm::event::KeyEvent> {
        let mode = ctx.editor.mode.clone();
        let rope = self.get_rope(ctx).unwrap();
        match (key_event.code, mode) {
            (KeyCode::Char(ch), Mode::Insert) => self.add(rope, ch),
            (KeyCode::Backspace, Mode::Insert) => self.remove(rope),
            (KeyCode::Delete, Mode::Insert) => self.delete(rope),

            (KeyCode::Enter, Mode::Insert) => self.next_line(rope),

            (KeyCode::Home, _) => self.to_start(),
            (KeyCode::End, _) => self.to_end(rope),

            (KeyCode::Char('d'), Mode::Visual) => {
                let _ = rope;
                self.delete_range(ctx);
            }

            _ => return Some(key_event),
        };
        self.update_cursor(ctx);
        None
    }

    fn command_input(&mut self, command: CommandEvent, ctx: &mut Context) {
        let rope = self.get_rope(ctx).unwrap();
        let times = 0..command.args.try_into().unwrap_or(1).max(1);
        match command.cmd.as_str() {
            "up" => times.for_each(|_| self.cursor_up(&rope)),
            "down" => times.for_each(|_| self.cursor_down(&rope)),
            "left" => times.for_each(|_| self.cursor_left(&rope)),
            "right" => times.for_each(|_| self.cursor_right(&rope)),
            line if line.contains(&['0', '1', '2', '3', '4', '5', '6', '7', '8', '9']) => {
                self.set_line(line, rope)
            }
            _ => (),
        };

        self.update_cursor(ctx);
    }

    fn render(&self, area: Rect, buffer: &mut Buffer, ctx: &mut Context) {
        self.render_internal(area, buffer, ctx);
        self.render_menu(area, buffer, ctx);
        self.render_selection(area, buffer, ctx);
    }
}

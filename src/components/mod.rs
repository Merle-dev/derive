use std::any::Any;

use crossterm::event::KeyEvent;
use ratatui::{buffer::Buffer, layout::Rect};

use crate::{Context, event::CommandEvent};

pub mod buffer;
// pub mod buffer_menu;
pub mod bottombar;
pub mod logview;
pub mod topbar;

pub trait UIComponentTrait: Any {
    #[allow(unused_variables)]
    fn redraw(&self, ctx: &mut Context) -> bool {
        true
    }
    #[allow(unused_variables)]
    fn kb_input(&mut self, key_event: KeyEvent, ctx: &mut Context) -> Option<KeyEvent> {
        Some(key_event)
    }
    #[allow(unused_variables)]
    fn command_input(&mut self, command: CommandEvent, ctx: &mut Context) {}
    #[allow(unused_variables)]
    fn captures_input(&self, ctx: &mut Context) -> bool {
        false
    }

    fn is_visible(&self, ctx: &mut Context) -> bool;
    fn render(&self, area: Rect, buffer: &mut Buffer, ctx: &mut Context);
}

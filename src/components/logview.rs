use crossterm::event::KeyCode;
use ratatui::widgets::{List, ListItem, Widget};

use crate::components::UIComponentTrait;

#[derive(Default)]
pub struct LogView {
    scroll: usize,
}

impl UIComponentTrait for LogView {
    fn is_visible(&self, ctx: &mut crate::Context) -> bool {
        ctx.editor.logview
    }

    fn render(
        &self,
        area: ratatui::prelude::Rect,
        buffer: &mut ratatui::prelude::Buffer,
        ctx: &mut crate::Context,
    ) {
        ctx.editor.cursor = None;
        let scroll = if ctx.log.len() > area.height as usize {
            self.scroll
        } else {
            0
        };
        List::new(
            ctx.log[ctx.log.len().saturating_sub(scroll + area.height as usize)
                ..ctx.log.len() - scroll]
                .iter()
                .cloned()
                .map(ListItem::from)
                .collect::<Vec<ListItem>>(),
        )
        .render(area, buffer);
    }
    fn captures_input(&self, ctx: &mut crate::Context) -> bool {
        ctx.editor.logview
    }
    fn redraw(&self, ctx: &mut crate::Context) -> bool {
        ctx.editor.logview
    }
    fn kb_input(
        &mut self,
        key_event: crossterm::event::KeyEvent,
        ctx: &mut crate::Context,
    ) -> Option<crossterm::event::KeyEvent> {
        match key_event.code {
            KeyCode::Down => {
                self.scroll = self.scroll.saturating_sub(1).min(ctx.log.len() - 1);
                None
            }
            KeyCode::Up => {
                self.scroll = self.scroll.saturating_add(1).min(ctx.log.len() - 1);
                None
            }
            _ => Some(key_event),
        }
    }
}

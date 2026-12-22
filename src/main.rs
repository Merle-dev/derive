use ratatui::layout::Position;

use crate::{
    components::{bottombar, logview::LogView, topbar},
    compositor::ComponentPosition,
    editor::Cursor,
};

mod app;
mod components;
mod compositor;
mod config;
mod editor;
mod event;
mod keys;
mod lsp_server;
mod search;
mod utils;

pub use app::*;

fn main() -> anyhow::Result<()> {
    let files = std::env::args().skip(1).collect::<Vec<String>>();

    ratatui::run(|terminal| {
        let mut app = App::new(terminal.size()?)?;

        app.compositor
            .add(ComponentPosition::TopBar, topbar::TopBar);
        app.compositor
            .add(ComponentPosition::BottomBar, bottombar::BottomBar::new());
        app.compositor
            .add(ComponentPosition::Main, LogView::default());

        for file in files.into_iter() {
            app.open_file(file)?;
        }

        while !app.editor.quit {
            if app.compositor.size.height > 5 || app.compositor.size.width > 10 {
                app.render_cursor(terminal)?;
                terminal.draw(|frame| {
                    app.render(frame.buffer_mut());
                    if let Some(Cursor { position, rect, .. }) = app.editor.cursor {
                        frame.set_cursor_position(Position {
                            x: position.x + rect.x,
                            y: position.y + rect.y,
                        });
                    }
                })?;
            }
            app.process_event(app.receiver.recv()?);
        }

        std::fs::write("log.txt", app.log.join("\n")).unwrap();

        anyhow::Ok(())
    })?;
    Ok(())
}

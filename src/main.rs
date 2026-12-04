use crossterm::event::KeyEvent;
use ratatui::{
    buffer::Buffer,
    layout::{Position, Size},
};

use crate::{
    components::{bottombar, buffer, logview::LogView, topbar},
    compositor::{ComponentPosition, Compositor},
    editor::{Cursor, Editor},
    event::Event,
};

mod components;
mod compositor;
mod editor;
mod event;
mod keys;
mod lsp_server;

struct Context<'e> {
    editor: &'e mut Editor,
    sender: &'e mut kanal::Sender<Event>,
    log: &'e Vec<String>,
}

struct App {
    compositor: Compositor,
    sender: kanal::Sender<Event>,
    receiver: kanal::Receiver<Event>,
    editor: Editor,
    log: Vec<String>,
}

impl App {
    pub fn new(size: Size) -> anyhow::Result<Self> {
        let (sender, receiver) = kanal::bounded(16);
        let key_sender = sender.clone();

        std::thread::spawn(move || {
            loop {
                key_sender
                    .send(Event::Terminal(crossterm::event::read().unwrap()))
                    .unwrap();
            }
        });

        Ok(Self {
            compositor: Compositor::new(size),
            editor: Editor::new()?,
            receiver,
            sender,
            log: vec!["LOG".into()],
        })
    }

    pub fn render(&mut self, buffer: &mut Buffer) {
        let App {
            compositor,
            editor,
            sender,
            log,
            ..
        } = self;
        compositor.calculate_visibility(&mut Context {
            editor,
            sender,
            log,
        });
        compositor.render(
            buffer,
            &mut Context {
                editor,
                sender,
                log,
            },
        );
        compositor.update_capture_components(&mut Context {
            editor,
            sender,
            log,
        });
    }

    pub fn process_key_event(&mut self, key_event: KeyEvent) -> Option<KeyEvent> {
        let App {
            compositor,
            editor,
            sender,
            log,
            ..
        } = self;

        compositor.process_key_event(
            key_event,
            &mut Context {
                editor,
                sender,
                log,
            },
        )
    }
}

// Comment made by Derive
fn main() -> anyhow::Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<String>>();
    ratatui::run(|terminal| {
        let mut app = App::new(terminal.size()?)?;
        let doc_id = app.editor.add_doc(args.first().unwrap().clone())?;

        app.compositor
            .add(ComponentPosition::Main, buffer::TextBuffer::new(doc_id));
        app.compositor
            .add(ComponentPosition::TopBar, topbar::TopBar);
        app.compositor
            .add(ComponentPosition::BottomBar, bottombar::BottomBar::new());

        app.compositor
            .add(ComponentPosition::Main, LogView::default());

        while !app.editor.quit {
            if app.editor.cursor.is_some() {
                terminal.show_cursor()?;
            } else {
                terminal.hide_cursor()?;
            }
            terminal.draw(|frame| {
                app.render(frame.buffer_mut());
                if let Some(Cursor { position, rect, .. }) = app.editor.cursor {
                    frame.set_cursor_position(Position {
                        x: position.x + rect.x,
                        y: position.y + rect.y,
                    });
                }
            })?;

            app.process_event(app.receiver.recv()?);
        }

        std::fs::write("log.txt", app.log.join("\n")).unwrap();

        anyhow::Ok(())
    })?;
    Ok(())
}

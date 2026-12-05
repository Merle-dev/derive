use chrono::Local;
use lsp_types::{Position, SemanticToken};

use crate::{
    App,
    editor::{DocumentId, LspConnection},
    lsp_server::{EditorRequest, spawn_server},
};

mod command;

pub use command::*;

pub enum LspResponse {
    SemanticTokens {
        doc_id: DocumentId,
        start: Position,
        end: Position,
        data: Vec<SemanticToken>,
    },
}

pub enum Event {
    Terminal(crossterm::event::Event),
    Command(CommandEvent),
    Error(anyhow::Error),
    Info(String),
    Lsp(LspResponse),
}

impl App {
    pub fn process_event(&mut self, event: Event) {
        match event {
            Event::Terminal(ev) => self.process_terminal_event(ev),
            Event::Command(cmd) => self.process_command(cmd),
            Event::Error(err) => self.process_error(err),
            Event::Lsp(res) => self.process_lsp(res),
            Event::Info(info) => {
                let now = Local::now();
                info.lines()
                    .map(|l| format!("[{}]: {l}", now.format("%H:%M:%S")))
                    .for_each(|l| {
                        self.log.push(l);
                    });
            }
        }
    }
    fn process_terminal_event(&mut self, terminal_event: crossterm::event::Event) {
        match terminal_event {
            crossterm::event::Event::Key(key_event) => {
                if let Some(cmd_event) = self
                    .process_key_event(key_event)
                    .and_then(|key_event| self.editor.key_map.process(key_event))
                {
                    self.process_event(Event::Command(cmd_event));
                }
            }
            _ => (),
        }
    }
    fn process_command(&mut self, commad_event: CommandEvent) {
        match commad_event.cmd.as_str() {
            "quit" | "q" => self.editor.quit = true,
            "write" | "w" => self.editor.write().unwrap(),
            "wq" => {
                if self.editor.write().is_ok() {
                    self.editor.quit = true;
                }
            }
            "normal" => self.editor.into_normal_mode(),
            "insert" => self.editor.into_insert_mode(),
            "visual" => self.editor.into_visual_mode(),
            "into_search" => {
                self.editor.bartask = crate::components::bottombar::BottomBarTask::Search
            }
            "into_command_line" => {
                self.editor.bartask = crate::components::bottombar::BottomBarTask::Command
            }
            "toggle_log" => self.editor.logview = !self.editor.logview,
            "spawn_lsp" => {
                let name = "rust-analyzer".to_string();
                let sender = spawn_server(name.clone(), self.sender.clone()).unwrap();
                sender.send(crate::lsp_server::EditorRequest::Init).unwrap();
                self.editor
                    .lsp_connections
                    .push(LspConnection { name, sender });
            }
            "hover" => {
                if let Some(((lsp_con, cursor), doc)) = self
                    .editor
                    .lsp_connections
                    .first()
                    .zip(self.editor.cursor)
                    .zip(self.editor.buffers.first_entry())
                {
                    let uri = doc.get().file.uri().unwrap();
                    lsp_con
                        .sender
                        .send(crate::lsp_server::EditorRequest::Hover {
                            uri,
                            line: cursor.position.y as u32 + cursor.scroll as u32,
                            index: cursor.position.x as u32,
                        })
                        .unwrap();
                }
            }
            "semtoks" => {
                if let Some(((lsp_con, cursor), doc)) = self
                    .editor
                    .lsp_connections
                    .first()
                    .zip(self.editor.cursor)
                    .zip(self.editor.buffers.first_entry())
                {
                    let uri = doc.get().file.uri().unwrap();
                    lsp_con
                        .sender
                        .send(EditorRequest::SemanticTokenRange {
                            uri,
                            start: lsp_types::Position {
                                line: cursor.position.y as u32 + cursor.scroll as u32,
                                character: cursor.position.x as u32,
                            },
                            end: lsp_types::Position {
                                line: cursor.position.y as u32
                                    + cursor.scroll as u32
                                    + cursor.rect.height as u32
                                    + 1,
                                character: 0,
                            },
                        })
                        .unwrap();
                }
            }
            _ => self.compositor.process_command_event(
                commad_event,
                &mut crate::Context {
                    editor: &mut self.editor,
                    sender: &mut self.sender,
                    log: &self.log,
                },
            ),
        }
    }
    fn process_error(&mut self, err: anyhow::Error) {
        format!("ERROR: {:#?}", err)
            .lines()
            .for_each(|l| self.log.push(l.to_string()));
    }
    fn process_lsp(&mut self, lsp: LspResponse) {
        match lsp {
            LspResponse::SemanticTokens {
                doc_id,
                start,
                end,
                data,
            } => {
                let buf = self.editor.buffers.get(&doc_id).unwrap();
                // TODO information must be 'piped' to the buffer
            }
        }
    }
}

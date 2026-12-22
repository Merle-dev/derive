use std::rc::Rc;

use chrono::Local;
use lsp_types::{Hover, Position, SemanticToken};

use crate::{
    App,
    components::{bottombar::BottomBarTask, buffer::TruePosition},
    editor::document::FilePath,
    utils,
};

mod command;
mod commands;

pub use command::*;

pub enum LspResponse {
    Initialized,
    SemanticTokenRange {
        doc_id: FilePath,
        start: Position,
        end: Position,
        data: Vec<SemanticToken>,
    },
    SemanticTokens {
        doc_id: FilePath,
        data: Vec<SemanticToken>,
    },
    HoverResponse {
        doc_id: FilePath,
        position: TruePosition,
        hover: Hover,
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
        self.buffers
            .0
            .iter_mut()
            .for_each(|buf| buf.1.menu_information = None);

        match terminal_event {
            crossterm::event::Event::Key(key_event) => {
                if let Some(cmd_event) = self
                    .process_key_event(key_event)
                    .and_then(|key_event| self.editor.key_map.process(key_event))
                {
                    self.process_event(Event::Command(cmd_event));
                }
            }
            crossterm::event::Event::Resize(width, height) => {
                self.compositor.size = ratatui::layout::Size { width, height }
            }
            _ => (),
        }
    }
    fn process_command(&mut self, commad_event: CommandEvent) {
        match commad_event.cmd.as_str() {
            "quit" | "q" => self.editor.quit = true,
            "write" | "w" => self.buffers.write().unwrap(),
            "wq" if self.buffers.write().is_ok() => self.editor.quit = true,

            "open" | "e" if let Some(path) = commad_event.args.clone().try_into().ok() => {
                self.open_file(path).unwrap()
            }
            "close" => self.close_first_main(),

            "normal" => self.editor.into_normal_mode(),
            "insert" => self.editor.into_insert_mode(),
            "visual" => self.editor.into_visual_mode(),

            "into_search" => self.editor.bartask = BottomBarTask::Search,
            "into_command_line" => self.editor.bartask = BottomBarTask::Command,

            "toggle_log" => self.compositor.swap_back(),
            "finder" => self.search(),

            "spawn_lsp" => self.spawn_lsp().unwrap(),
            "hover" => self.hover().unwrap(),

            _ => {
                let (mut ctx, compositor) = self.context_with_compositor();
                compositor.process_command_event(commad_event, &mut ctx);
            }
        }
    }
    fn process_error(&mut self, err: anyhow::Error) {
        format!("ERROR: {:#?}", err)
            .lines()
            .for_each(|l| self.log.push(l.to_string()));
    }
    fn process_lsp(&mut self, lsp: LspResponse) {
        match lsp {
            LspResponse::Initialized => {
                for doc_id in self
                    .buffers
                    .0
                    .iter()
                    .map(|(doc, _)| doc.clone())
                    .collect::<Vec<_>>()
                {
                    self.full_semantic_tokens(doc_id).unwrap();
                }
            }
            LspResponse::SemanticTokenRange {
                doc_id,
                start,
                end,
                data,
            } => {
                let doc = self.buffers.0.get_mut(&doc_id).unwrap();
                if let Some(doc) = self.buffers.0.get_mut(&doc_id) {
                    doc.semantic_tokens = Some(Rc::new(data));
                }
            }
            LspResponse::SemanticTokens { doc_id, data } => {
                if let Some(doc) = self.buffers.0.get_mut(&doc_id) {
                    doc.semantic_tokens = Some(Rc::new(data));
                }
            }
            LspResponse::HoverResponse {
                doc_id,
                position,
                hover,
            } => {
                if let Some(doc) = self.buffers.0.get_mut(&doc_id) {
                    let (rect, str) = utils::hover_to_string(hover);
                    doc.menu_information = Some((str, rect, position));
                }
            }
        }
    }
}

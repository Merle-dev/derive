use std::{collections::BTreeMap, sync::Arc};

use crossterm::event::KeyEvent;
use ratatui::{DefaultTerminal, buffer::Buffer, layout::Size};

use crate::{
    compositor::Compositor,
    config::Config,
    editor::{
        Editor,
        document::{Document, FilePath},
    },
    event::Event,
};

pub struct Buffers(pub BTreeMap<FilePath, Document>);

pub struct Context<'e> {
    pub editor: &'e mut Editor,
    pub config: Arc<Config>,
    pub buffers: &'e mut Buffers,
    pub sender: &'e mut kanal::Sender<Event>,
    pub log: &'e Vec<String>,
}

pub struct App {
    pub editor: Editor,
    pub buffers: Buffers,
    pub compositor: Compositor,
    pub sender: kanal::Sender<Event>,
    pub receiver: kanal::Receiver<Event>,
    pub config: Arc<Config>,
    pub log: Vec<String>,
}

impl Buffers {
    pub fn new() -> Self {
        Self(BTreeMap::new())
    }
    pub fn add_doc(&mut self, file: FilePath) -> anyhow::Result<()> {
        self.0.insert(file.clone(), Document::new(file)?);
        Ok(())
    }
    pub fn write(&mut self) -> anyhow::Result<()> {
        self.0
            .iter()
            .fold(Ok(()), |a, doc| a.and_then(|_| doc.1.write()))
    }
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
            editor: Editor::new()?,
            buffers: Buffers::new(),
            compositor: Compositor::new(size),
            receiver,
            sender,
            log: vec![],
            config: Arc::new(Config::new()?),
        })
    }

    pub fn render(&mut self, buffer: &mut Buffer) {
        let (mut ctx, compositor) = self.context_with_compositor();

        compositor.render(buffer, &mut ctx)
    }

    pub fn process_key_event(&mut self, key_event: KeyEvent) -> Option<KeyEvent> {
        let (mut ctx, compositor) = self.context_with_compositor();

        compositor.process_key_event(key_event, &mut ctx)
    }

    pub fn context_with_compositor<'e>(&'e mut self) -> (Context<'e>, &'e mut Compositor) {
        let App {
            compositor,
            buffers,
            editor,
            sender,
            log,
            config,
            ..
        } = self;

        (
            Context {
                buffers,
                editor,
                sender,
                log,
                config: config.clone(),
            },
            compositor,
        )
    }
    pub fn context<'e>(&'e mut self) -> Context<'e> {
        self.context_with_compositor().0
    }
    pub fn render_cursor(&mut self, terminal: &mut DefaultTerminal) -> anyhow::Result<()> {
        if self.editor.cursor.is_some() {
            terminal.show_cursor()?;
        } else {
            terminal.hide_cursor()?;
        }

        Ok(())
    }
}

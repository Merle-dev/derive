use crate::{App, components::buffer, compositor::ComponentPosition, editor::document::FilePath};

impl App {
    pub(crate) fn open_file(&mut self, path: String) -> anyhow::Result<()> {
        let mut full_path = self.editor.current_dir.clone();
        full_path.push(path);
        let file = FilePath::new(full_path.clone());
        if full_path.try_exists()? && self.buffers.0.get(&file).is_none() {
            self.buffers.add_doc(file.clone())?;

            self.compositor.add(
                ComponentPosition::Main,
                buffer::TextBuffer::new(file.clone()),
            );

            if !self.editor.lsp_connections.is_empty() {
                self.full_semantic_tokens(file)?;
            }
            self.editor.into_normal_mode();
        }
        Ok(())
    }
    pub(crate) fn close_first_main(&mut self) {
        if let Some((index, file)) = self.compositor.get_buffer_id() {
            self.buffers.0.remove(&file);
            self.compositor.remove_main(index);
            self.editor.into_normal_mode();
        }
    }
}

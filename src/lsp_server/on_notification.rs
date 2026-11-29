use serde_json::Value;

use crate::lsp_server::LspServer;

impl LspServer {
    pub(crate) fn process_notification(
        &mut self,
        command_name: String,
        params: Value,
    ) -> anyhow::Result<()> {
        match command_name {
            r => Ok(self.app_sender.send(crate::event::Event::Info(format!(
                "\"{r}\" is not implmented in {} yet",
                file!()
            )))?),
        }
    }
}

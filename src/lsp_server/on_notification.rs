use lsp_types::notification::{Notification, PublishDiagnostics};
use serde_json::Value;

use crate::lsp_server::LspServer;

impl LspServer {
    pub(crate) fn process_notification(
        &mut self,
        command_name: String,
        params: Value,
    ) -> anyhow::Result<()> {
        match command_name.as_str() {
            PublishDiagnostics::METHOD => self.publish_diagnostics(params),
            r => Ok(self.app_sender.send(crate::event::Event::Info(format!(
                "\"{r}\" is not implmented in {} yet",
                file!()
            )))?),
        }
    }

    fn publish_diagnostics(&mut self, params: Value) -> anyhow::Result<()> {
        let o = serde_json::from_value::<<PublishDiagnostics as Notification>::Params>(params)?;
        Ok(())
    }
}

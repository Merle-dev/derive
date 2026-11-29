use lsp_types::request::{RegisterCapability, Request};
use serde_json::Value;

use crate::lsp_server::LspServer;

impl LspServer {
    pub(crate) fn process_request(
        &mut self,
        command_name: String,
        id: u32,
        params: Value,
    ) -> anyhow::Result<()> {
        match command_name.as_str() {
            RegisterCapability::METHOD => self.on_register_capability(id, params),
            r => Ok(self.app_sender.send(crate::event::Event::Info(format!(
                "\"{r}\" is not implmented in {} yet",
                file!()
            )))?),
        }
    }
    fn on_register_capability(&mut self, id: u32, params: Value) -> anyhow::Result<()> {
        let reg_params = serde_json::from_value::<<RegisterCapability as Request>::Params>(params)?;

        // TODO do the capability registration

        self.response_register_capability(id)?;
        Ok(())
    }
}

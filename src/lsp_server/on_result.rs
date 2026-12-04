use anyhow::Context;
use lsp_types::request::{RegisterCapability, Request, WorkspaceDiagnosticRefresh};
use serde_json::Value;

use crate::lsp_server::LspServer;

impl LspServer {
    pub(crate) fn process_request(
        &mut self,
        command_name: String,
        id: u32,
        params: Option<Value>,
    ) -> anyhow::Result<()> {
        match command_name.as_str() {
            RegisterCapability::METHOD => {
                self.on_register_capability(id, params.context("No Params on Register Capability")?)
            }
            WorkspaceDiagnosticRefresh::METHOD => self.workspace_diagnostic_refresh(),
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
    fn workspace_diagnostic_refresh(&mut self) -> anyhow::Result<()> {
        Ok(())
    }
}

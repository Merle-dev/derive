use anyhow::Context;
use lsp_types::request::{Initialize, Request};
use serde_json::Value;

use crate::lsp_server::LspServer;

impl LspServer {
    pub(crate) fn process_response(&mut self, id: u32, params: Value) -> anyhow::Result<()> {
        let str = self
            .pending
            .remove(&id)
            .context("No such pending Request for Response")?;

        match str {
            Initialize::METHOD => self.on_initialize_result(params)?,
            r => self.app_sender.send(crate::event::Event::Info(format!(
                "\"{r}\" is not implmented in {} yet",
                file!()
            )))?,
        };
        Ok(())
    }
    fn on_initialize_result(&mut self, params: Value) -> anyhow::Result<()> {
        let init_res = serde_json::from_value::<<Initialize as Request>::Result>(params)?;
        self.app_sender
            .send(crate::event::Event::Info(serde_json::to_string_pretty(
                &init_res,
            )?))?;

        self.initialized()?;
        Ok(())
    }
}

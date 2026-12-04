use anyhow::Context;
use lsp_types::{
    SemanticToken, SemanticTokens,
    request::{HoverRequest, Initialize, Request, SemanticTokensRangeRequest},
};
use serde_json::Value;

use crate::{event::Event, lsp_server::LspServer};

impl LspServer {
    pub(crate) fn process_response(&mut self, id: u32, params: Value) -> anyhow::Result<()> {
        let str = self
            .pending
            .remove(&id)
            .context(anyhow::anyhow!("No such pending Request for {}", id))?;

        match str {
            Initialize::METHOD => self.on_initialize_result(params)?,
            HoverRequest::METHOD => self.on_hover_result(params)?,
            SemanticTokensRangeRequest::METHOD => self.on_semantic_token_range_result(params)?,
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
            .send(Event::Info(serde_json::to_string_pretty(&init_res)?))?;

        self.initialized()?;
        Ok(())
    }
    fn on_hover_result(&mut self, params: Value) -> anyhow::Result<()> {
        let hover_res = serde_json::from_value::<<HoverRequest as Request>::Result>(params)?;
        self.app_sender
            .send(Event::Info(serde_json::to_string_pretty(&hover_res)?))?;

        Ok(())
    }
    fn on_semantic_token_range_result(&mut self, params: Value) -> anyhow::Result<()> {
        let semantic_token_range =
            serde_json::from_value::<<SemanticTokensRangeRequest as Request>::Result>(params)?;

        let Some(s) = semantic_token_range else {
            return Ok(());
        };

        let semantic_tokens = match s {
            lsp_types::SemanticTokensRangeResult::Tokens(semantic_tokens) => semantic_tokens.data,
            lsp_types::SemanticTokensRangeResult::Partial(partial_semantic_tokens) => {
                partial_semantic_tokens.data
            }
        };

        self.app_sender
            .send(Event::Info(serde_json::to_string_pretty(&semantic_tokens)?))?;

        Ok(())
    }
}

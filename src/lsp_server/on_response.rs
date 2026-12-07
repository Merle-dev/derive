use anyhow::{Context, anyhow};
use lsp_types::{
    Position, Uri,
    request::{
        HoverRequest, Initialize, Request, SemanticTokensFullRequest, SemanticTokensRangeRequest,
    },
};
use serde_json::Value;

use crate::{
    editor::DocumentId,
    event::{Event, LspResponse},
    lsp_server::LspServer,
};

impl LspServer {
    pub(crate) fn process_response(&mut self, id: u32, params: Value) -> anyhow::Result<()> {
        let str = self
            .pending
            .remove(&id)
            .context(anyhow::anyhow!("No such pending Request for {}", id))?;

        match str {
            Initialize::METHOD => self.on_initialize_result(params)?,
            HoverRequest::METHOD => self.on_hover_result(params)?,
            SemanticTokensFullRequest::METHOD => self.on_semantic_token_full_result(params, id)?,
            SemanticTokensRangeRequest::METHOD => {
                self.on_semantic_token_range_result(params, id)?
            }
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
    fn on_semantic_token_full_result(&mut self, params: Value, id: u32) -> anyhow::Result<()> {
        let semantic_token_full =
            serde_json::from_value::<<SemanticTokensFullRequest as Request>::Result>(params)?;

        let doc_id = *self.get_pending_data::<DocumentId>(id)?;

        let semantic_tokens = match semantic_token_full {
            Some(lsp_types::SemanticTokensResult::Tokens(semantic_tokens)) => semantic_tokens.data,
            Some(lsp_types::SemanticTokensResult::Partial(partial_semantic_tokens)) => {
                partial_semantic_tokens.data
            }
            None => return Ok(()),
        };

        self.app_sender
            .send(Event::Lsp(LspResponse::SemanticTokens {
                doc_id,
                data: semantic_tokens,
            }))?;
        Ok(())
    }
    fn on_semantic_token_range_result(&mut self, params: Value, id: u32) -> anyhow::Result<()> {
        let semantic_token_range =
            serde_json::from_value::<<SemanticTokensRangeRequest as Request>::Result>(params)?;

        let (doc_id, start, end) = self
            .get_pending_data::<(DocumentId, Position, Position)>(id)
            .map(|b| (b.0, b.1, b.2))?;

        let semantic_tokens = match semantic_token_range {
            Some(lsp_types::SemanticTokensRangeResult::Tokens(semantic_tokens)) => {
                semantic_tokens.data
            }
            Some(lsp_types::SemanticTokensRangeResult::Partial(partial_semantic_tokens)) => {
                partial_semantic_tokens.data
            }
            None => return Ok(()),
        };

        self.app_sender
            .send(Event::Lsp(LspResponse::SemanticTokenRange {
                doc_id,
                start,
                end,
                data: semantic_tokens,
            }))?;

        Ok(())
    }
}

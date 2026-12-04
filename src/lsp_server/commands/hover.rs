use lsp_types::{
    HoverParams, TextDocumentIdentifier, Uri,
    request::{HoverRequest, Request},
};

use crate::lsp_server::{
    LspServer,
    commands::{ClientRequest, LspCommand},
};

impl LspServer {
    pub fn hover(&mut self, uri: Uri, line: u32, character: u32) -> anyhow::Result<()> {
        let hover_params = HoverParams {
            text_document_position_params: lsp_types::TextDocumentPositionParams {
                text_document: TextDocumentIdentifier { uri },
                position: lsp_types::Position { line, character },
            },
            work_done_progress_params: lsp_types::WorkDoneProgressParams {
                work_done_token: None,
            },
        };

        let id = self.next_id();

        self.pending.insert(id, HoverRequest::METHOD);

        let command = LspCommand::Request(ClientRequest {
            jsonrpc: "2.0".to_string(),
            method: HoverRequest::METHOD.to_string(),
            id,
            params: serde_json::to_value(hover_params)?,
        });

        self.send(command)
    }
}

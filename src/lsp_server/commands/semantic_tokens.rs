use lsp_types::{
    Position, SemanticToken, SemanticTokensParams, SemanticTokensRangeParams, Uri,
    request::{Request, SemanticTokensFullRequest, SemanticTokensRangeRequest},
};

use crate::{
    editor::DocumentId,
    lsp_server::{
        LspServer,
        commands::{ClientRequest, LspCommand},
    },
};

impl LspServer {
    pub fn semantic_tokens_document(&mut self, uri: Uri, doc_id: DocumentId) -> anyhow::Result<()> {
        let semantic_tokens_params = SemanticTokensParams {
            text_document: lsp_types::TextDocumentIdentifier { uri },
            work_done_progress_params: lsp_types::WorkDoneProgressParams {
                work_done_token: None,
            },
            partial_result_params: lsp_types::PartialResultParams {
                partial_result_token: None,
            },
        };

        let id = self.next_id();

        self.pending.insert(id, SemanticTokensRangeRequest::METHOD);
        self.pending_data.insert(id, Box::new(doc_id));

        let command = LspCommand::Request(ClientRequest {
            jsonrpc: "2.0".to_string(),
            method: SemanticTokensFullRequest::METHOD.to_string(),
            id,
            params: serde_json::to_value(semantic_tokens_params)?,
        });

        self.send(command)
    }
    pub fn semantic_token_range(
        &mut self,
        uri: Uri,
        start: Position,
        end: Position,
        doc_id: DocumentId,
    ) -> anyhow::Result<()> {
        let semantic_tokens_params = SemanticTokensRangeParams {
            partial_result_params: lsp_types::PartialResultParams {
                partial_result_token: None,
            },
            work_done_progress_params: lsp_types::WorkDoneProgressParams {
                work_done_token: None,
            },
            text_document: lsp_types::TextDocumentIdentifier { uri: uri.clone() },
            range: lsp_types::Range { start, end },
        };
        let id = self.next_id();

        self.pending.insert(id, SemanticTokensRangeRequest::METHOD);
        self.pending_data.insert(id, Box::new((doc_id, start, end)));

        let command = LspCommand::Request(ClientRequest {
            jsonrpc: "2.0".to_string(),
            method: SemanticTokensRangeRequest::METHOD.to_string(),
            id,
            params: serde_json::to_value(semantic_tokens_params)?,
        });

        self.send(command)
    }
}

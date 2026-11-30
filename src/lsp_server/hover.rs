use lsp_types::{HoverParams, TextDocumentIdentifier, Uri};

use crate::lsp_server::LspServer;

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
        Ok(())
    }
}

use crate::lsp_server::{
    LspServer,
    commands::{ClientResponse, LspCommand},
};

impl LspServer {
    pub(crate) fn response_register_capability(&mut self, id: u32) -> anyhow::Result<()> {
        let command = LspCommand::Response(ClientResponse {
            jsonrpc: "2.0".to_string(),
            result: serde_json::Value::Null,
            id: Some(id),
        });
        self.send(command)
    }
}

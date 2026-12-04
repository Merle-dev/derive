use std::io::Write;

use serde::Serialize;
use serde_json::Value;

use crate::lsp_server::LspServer;

mod hover;
mod initialize;
mod semantic_tokens;

#[derive(Serialize)]
pub(crate) struct ClientRequest {
    pub jsonrpc: String,
    pub method: String,
    pub id: u32,
    pub params: Value,
}

#[derive(Serialize)]
pub(crate) struct ClientResponse {
    pub jsonrpc: String,
    pub result: Value,
    pub id: Option<u32>,
}

#[derive(Serialize)]
pub(crate) struct ClientNotification {
    pub jsonrpc: String,
    pub method: String,
    pub params: Value,
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum LspCommand {
    Request(ClientRequest),
    Response(ClientResponse),
    Notification(ClientNotification),
}

impl LspCommand {
    fn serialize(&self) -> anyhow::Result<String> {
        Ok(serde_json::to_string(self)?)
    }
}

impl LspServer {
    pub fn send(&mut self, command: LspCommand) -> anyhow::Result<()> {
        let str = command.serialize()?;
        write!(self.writer, "Content-Length: {}\r\n\r\n", str.len())?;
        self.writer.write_all(str.as_bytes())?;
        self.writer.flush()?;
        Ok(())
    }
}

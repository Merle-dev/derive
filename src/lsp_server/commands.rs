use std::io::Write;

use serde::Serialize;
use serde_json::Value;

use crate::lsp_server::LspServer;

#[derive(Serialize)]
pub(crate) struct Request {
    pub jsonrpc: String,
    pub id: u32,
    pub method: String,
    pub params: Value,
}

#[derive(Serialize)]
pub(crate) struct Response {
    jsonrpc: String,
    method: String,
}

#[derive(Serialize)]
pub enum LspCommand {
    Request(Request),
    Response(Response),
}

impl LspCommand {
    fn to_string(&self) -> anyhow::Result<String> {
        Ok(match self {
            LspCommand::Request(req) => serde_json::to_string(req)?,
            LspCommand::Response(res) => serde_json::to_string(res)?,
        })
    }
}

impl LspServer {
    pub fn send(&mut self, command: LspCommand) -> anyhow::Result<()> {
        let str = command.to_string()?;
        write!(self.writer, "Content-Length: {}\r\n\r\n", str.len())?;
        self.writer.write_all(str.as_bytes())?;
        self.writer.flush()?;
        Ok(())
    }
}

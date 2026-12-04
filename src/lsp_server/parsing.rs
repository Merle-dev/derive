use anyhow::anyhow;
use serde::Deserialize;
use serde_json::Value;

use crate::lsp_server::LspServer;

#[derive(Deserialize, Debug)]
#[serde(untagged)]
enum ServerMessage {
    Request(ServerRequest),
    Response(ServerResponse),
    Notification(ServerNotification),
}

#[derive(Deserialize, Debug)]
pub(crate) struct ServerRequest {
    pub id: u32,
    #[allow(dead_code)]
    pub jsonrpc: String,
    pub method: String,
    pub params: Option<Value>,
}

#[derive(Deserialize, Debug)]
pub(crate) struct ServerResponse {
    pub id: u32,
    #[allow(dead_code)]
    pub jsonrpc: String,
    pub result: Value,
}

#[derive(Deserialize, Debug)]
pub(crate) struct ServerNotification {
    #[allow(dead_code)]
    pub jsonrpc: String,
    pub method: String,
    pub params: Value,
}

impl LspServer {
    pub fn process_string(&mut self, string: String) -> anyhow::Result<()> {
        let msg = serde_json::from_str::<ServerMessage>(&string)
            .map_err(|_| anyhow!("could not parse ServerMessage: {string}"))?;
        match msg {
            ServerMessage::Request(req) => {
                self.process_request(req.method.to_string(), req.id, req.params)
            }
            ServerMessage::Response(res) => self.process_response(res.id, res.result),
            ServerMessage::Notification(not) => self.process_notification(not.method, not.params),
        }
    }
}

use serde::{Deserialize, Serialize};

use crate::lsp::message::{Request, Response};

#[derive(Serialize, Deserialize)]
pub struct InitializeRequest {
    #[serde(flatten)]
    pub request: Request,
    pub params: InitializeRequestParams,
}

#[derive(Serialize, Deserialize)]
pub struct Info {
    pub name: String,
    pub version: String,
}

#[derive(Serialize, Deserialize)]
pub struct InitializeRequestParams {
    #[serde(rename = "clientInfo")]
    pub client_info: Info,
}

#[derive(Serialize, Deserialize)]
pub struct NewInitializeResponse {
    #[serde(flatten)]
    pub response: Response,
    pub result: InitializeResult,
}

#[derive(Serialize, Deserialize)]
pub struct InitializeResult {
    pub capabilities: Capabilites,

    #[serde(rename = "serverInfo")]
    pub server_info: Info,
}
impl NewInitializeResponse {
    pub fn default(id: i32) -> Self {
        NewInitializeResponse {
            response: Response {
                json_rpc: "2.0".into(),
                id,
            },
            result: InitializeResult {
                capabilities: Capabilites {
                    text_document_sync: TextDocumentSyncOptions {
                        open_close: true,
                        change: 1,
                    },
                    hover_provider: true,
                },
                server_info: Info {
                    name: "rustlsp".into(),
                    version: "0.0".into(),
                },
            },
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Capabilites {
    #[serde(rename = "textDocumentSync")]
    text_document_sync: TextDocumentSyncOptions,

    #[serde(rename = "hoverProvider")]
    hover_provider: bool,
}

#[derive(Serialize, Deserialize)]
pub struct TextDocumentSyncOptions {
    #[serde(rename = "openClose")]
    pub open_close: bool,

    #[serde(rename = "change")]
    pub change: i32,
}

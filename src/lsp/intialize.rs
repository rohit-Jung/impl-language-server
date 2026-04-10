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
    pub capabilites: Capabilites,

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
            capabilites: Capabilites {},
            server_info: Info {
                name: "rustlsp".into(),
                version: "0.0".into(),
            },
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Capabilites {}

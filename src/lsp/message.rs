use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Request {
    #[serde(rename = "jsonrpc")]
    pub json_rpc: String,
    pub id: i32,
    pub method: String,
}

#[derive(Serialize, Deserialize)]
pub struct Response {
    #[serde(rename = "jsonrpc")]
    pub json_rpc: String,
    pub id: i32,
}

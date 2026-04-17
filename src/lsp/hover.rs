use serde::{Deserialize, Serialize};

use crate::lsp::{
    message::{Request, Response},
    textdocument::TextDocumentPositionParams,
};

#[derive(Serialize, Deserialize)]
pub struct HoverRequest {
    #[serde(flatten)]
    pub request: Request,
    pub params: HoverParams,
}

#[derive(Serialize, Deserialize)]
pub struct HoverParams {
    #[serde(flatten)]
    pub text_doc_position_params: TextDocumentPositionParams,
}

#[derive(Serialize, Deserialize)]
pub struct HoverResponse {
    #[serde(flatten)]
    pub request: Response,
    pub result: HoverResult,
}

#[derive(Serialize, Deserialize)]
pub struct HoverResult {
    pub contents: String,
}

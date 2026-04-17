use serde::{Deserialize, Serialize};

use crate::lsp::{message::Notification, textdocument::TextDocumentItem};

#[derive(Serialize, Deserialize)]
pub struct DidOpenTextDocumentParams {
    #[serde(rename = "textDocument")]
    pub text_document: TextDocumentItem,
}

#[derive(Serialize, Deserialize)]
pub struct DidOpenTextDocumentNotification {
    #[serde(flatten)]
    pub notification: Notification,
    pub params: DidOpenTextDocumentParams,
}

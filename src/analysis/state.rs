use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::lsp::{
    hover::{HoverResponse, HoverResult},
    message::Response,
};

#[derive(Serialize, Deserialize, Default)]
pub struct State {
    pub docs: HashMap<String, String>,
}

impl State {
    pub fn open_document(&mut self, uri: String, contents: String) {
        self.docs.insert(uri, contents);
    }

    pub fn hover(&self, uri: String, id: i32) -> HoverResponse {
        let doc = self.docs.get(&uri).unwrap();
        HoverResponse {
            request: Response {
                json_rpc: "2.0".into(),
                id,
            },
            result: HoverResult {
                contents: format!("File {uri} Character {char_len}", char_len = doc.len()),
            },
        }
    }
}

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Serialize, Deserialize)]
pub struct TextDocumentItem {
    /**
     * The text document's URI.
     */
    uri: String,

    /**
     * The text document's language identifier.
     */
    #[serde(rename = "languageId")]
    language_id: String,

    /**
     * The version number of this document (it will increase after each
     * change, including undo/redo).
     */
    version: u64,

    /**
     * The content of the opened text document.
     */
    text: String,
}

#[derive(Serialize, Deserialize)]
pub struct TextDocumentIdentifier {
    pub uri: String,
}

#[derive(Serialize, Deserialize)]
pub struct VersionTextDocumentIdentifier {
    #[serde(flatten)]
    pub text_doc_identifier: TextDocumentIdentifier,
    pub version: u64,
}

#[derive(Serialize, Deserialize)]
pub struct Position {
    pub line: u64,
    pub character: u64,
}

#[derive(Serialize, Deserialize)]
pub struct TextDocumentPositionParams {
    #[serde(rename = "textDocument")]
    pub text_doc: TextDocumentIdentifier,
    pub position: Position,
}

#[derive(Serialize, Deserialize)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

#[derive(Serialize, Deserialize)]
pub struct Location {
    pub uri: String,
    pub range: Range,
}

#[derive(Serialize, Deserialize)]
pub struct WorkspaceEdit {
    pub changes: Map<String, Value>,
}

#[derive(Serialize, Deserialize)]
pub struct TextEdit {
    pub range: Range,
    #[serde(rename = "newText")]
    pub new_text: String,
}

use std::{
    io::{self, StdoutLock},
    process::exit,
    sync::mpsc::channel,
};

use rust_lsp::{
    analysis::state::State,
    lsp::{
        document_open::DidOpenTextDocumentNotification,
        hover::HoverRequest,
        intialize::{InitializeRequest, NewInitializeResponse},
        message::Request,
    },
    rpc::rpc_methods::{decode_message, encode_write_response},
    utils::log,
};

fn main() {
    let (tx, rx) = channel();

    std::thread::spawn(move || {
        let stdin = io::stdin();
        let mut handle = stdin.lock();
        decode_message(&mut handle, tx);
    });

    let stdout = io::stdout();
    let mut out = stdout.lock();
    let mut state = State::default();

    // receive messages elsewhere
    for msg in rx {
        let request: Result<Request, serde_json::Error> = serde_json::from_str(msg.as_str());

        if let Ok(req) = request {
            handle_methods(msg, req.method, &mut out, &mut state);
        } else {
            log("Couldn't convert the request".into());
            exit(1);
        }
    }
}

fn handle_methods(msg: String, method: String, out: &mut StdoutLock, state: &mut State) {
    log(format!("Method received is {method}"));
    match method.as_str() {
        "initialize" => {
            // have faith to unwrap :>
            let request: InitializeRequest = serde_json::from_str(msg.as_str()).unwrap();
            log(format!(
                "Connected to {client} {version}",
                client = request.params.client_info.name,
                version = request.params.client_info.version
            ));

            let response = NewInitializeResponse::default(request.request.id);

            encode_write_response(out, &response);
            log("Reply sent for initialize".into());
        }
        "textDocument/didOpen" => {
            let request: DidOpenTextDocumentNotification =
                serde_json::from_str(msg.as_str()).unwrap();

            let uri = request.params.text_document.uri;
            let contents = request.params.text_document.text;

            log(format!("Document opened {uri}"));
            state.open_document(uri, contents);
        }
        "textDocument/hover" => {
            let request: HoverRequest = serde_json::from_str(msg.as_str()).unwrap();
            let uri = request.params.text_doc_position_params.text_doc.uri;
            let pos = request.params.text_doc_position_params.position.character;
            let id = request.request.id;
            log(format!("Uri and Char {uri} {pos}"));
            let response = state.hover(uri, id);
            encode_write_response(out, &response);
        }
        _ => {}
    }
}

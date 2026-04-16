use std::{
    io::{self, StdoutLock},
    process::exit,
    sync::mpsc::channel,
};

use rust_lsp::{
    lsp::{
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

    // receive messages elsewhere
    for msg in rx {
        let request: Result<Request, serde_json::Error> = serde_json::from_str(msg.as_str());

        if let Ok(req) = request {
            handle_methods(msg, req.method, &mut out);
        } else {
            log("Couldn't convert the request".into());
            exit(1);
        }
    }
}

fn handle_methods(msg: String, method: String, out: &mut StdoutLock) {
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
        "textDocument/didOpen" => {}
        "textDocument/hover" => {
            let request: HoverRequest = serde_json::from_str(msg.as_str()).unwrap();
            log(format!(
                "Uri and Char {uri} {pos}",
                uri = request.params.text_doc_position_params.text_doc.uri,
                pos = request.params.text_doc_position_params.position.character,
            ));
        }
        _ => {}
    }
}

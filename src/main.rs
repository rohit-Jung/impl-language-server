use std::{
    io::{self, Stdout, Write},
    sync::mpsc::channel,
};

use rust_lsp::{
    lsp::{
        intialize::{InitializeRequest, NewInitializeResponse},
        message::Request,
    },
    rpc::rpc_methods::decode_message,
    utils::log,
};

fn main() {
    let (tx, rx) = channel();

    std::thread::spawn(move || {
        let stdin = io::stdin();
        let mut handle = stdin.lock();
        decode_message(&mut handle, tx);
    });

    let mut out = io::stdout();

    // receive messages elsewhere
    for msg in rx {
        let request: Request = serde_json::from_str(msg.as_str()).unwrap();
        handle_methods(msg, request.method, &mut out);
    }
}

fn handle_methods(msg: String, method: String, out: &mut Stdout) {
    match method.as_str() {
        "initialize" => {
            let request: InitializeRequest = serde_json::from_str(msg.as_str()).unwrap();
            log(format!(
                "Connected to {client} {version}",
                client = request.params.client_info.name,
                version = request.params.client_info.version
            ));

            let response = NewInitializeResponse::default(request.request.id);

            let json = serde_json::to_string(&response).unwrap();
            let final_res: String = format!("Content-Length: {}\r\n\r\n{}", json.len(), json);
            write!(out, "{}", final_res).unwrap();

            log("Reply sent for initialize".into());
        }
        "textDocument/didOpen" => {}
        _ => {}
    }
}

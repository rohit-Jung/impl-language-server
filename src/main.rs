use std::{
    io::{self},
    sync::mpsc::channel,
};

use rust_lsp::{rpc::rpc::handle_message, utils::log};

fn main() {
    let (tx, rx) = channel();

    std::thread::spawn(move || {
        let stdin = io::stdin();
        let mut handle = stdin.lock();
        handle_message(&mut handle, tx);
    });

    // receive messages elsewhere
    for msg in rx {
        log(format!("Received {}", msg));
    }
}

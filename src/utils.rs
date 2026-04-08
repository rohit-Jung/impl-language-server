use std::{
    fs::OpenOptions,
    io::Write,
    time::{SystemTime, UNIX_EPOCH},
};

const LOG_PATH: &str = "/home/rokshh/Documents/coding/projects/rust-lsp/log.txt";

pub fn log(msg: String) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG_PATH)
        .unwrap_or_else(|err| {
            println!("{:?}", err);
            panic!("Error opening log file");
        });

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    writeln!(file, "[LspLog] [{}] {}", timestamp, msg).unwrap()
}

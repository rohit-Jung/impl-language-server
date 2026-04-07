use std::{
    fs::OpenOptions,
    io::{self, BufRead, Write},
    time::{SystemTime, UNIX_EPOCH},
};

const LOG_PATH: &str = "/home/rokshh/documents/coding/projects/rust-lsp/log.txt";
const REGISTERED_NURSE: &str = "\r\n";

fn main() {
    let stdin = io::stdin();
    let mut handle = stdin.lock();
    loop {
        let body = handle_message(&mut handle).unwrap();
        log(format!("Read Some Message: {:?}", body));
    }
}

fn handle_message(handle: &mut impl BufRead) -> Option<String> {
    let mut content_length = 0;
    log("Reading content".to_string());
    loop {
        let mut line = String::new();
        log("Reading content line".to_string());
        match handle.read_line(&mut line) {
            Ok(0) => return None, // EOF
            Ok(_) => {}
            Err(err) => {
                log(format!("Error reading line: {:?}", err));
                return None;
            }
        }
        if line == REGISTERED_NURSE {
            break;
        }
        if let Some(stripped) = line.strip_prefix("Content-Length: ") {
            content_length = stripped.trim().parse().unwrap_or(0);
        }
    }

    let mut body = vec![0u8; content_length];
    handle.read_exact(&mut body).ok()?;
    String::from_utf8(body).ok()
}

fn log(msg: String) {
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

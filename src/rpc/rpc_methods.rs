use std::{
    io::{BufRead, StdoutLock, Write},
    sync::mpsc::Sender,
};

use serde::Serialize;

use crate::utils::log;

pub fn decode_message(handle: &mut impl BufRead, tx: Sender<String>) {
    // buffer to store data
    let mut buffer = Vec::new();

    loop {
        let mut chunk = [0u8; 4];

        let bytes_read = match handle.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => n,
            Err(_) => break,
        };

        buffer.extend_from_slice(&chunk[..bytes_read]);
        loop {
            let Some(pos) = buffer.windows(4).position(|w| w == b"\r\n\r\n") else {
                break;
            };

            let header_end = pos + 4; // 4 for the registered nurses
            let header_bytes = &buffer[..header_end];
            let header_str = match str::from_utf8(header_bytes) {
                Ok(str) => str,
                Err(_) => {
                    eprintln!("Error while converting header to string");
                    break;
                }
            };

            let content_length = header_str
                .lines()
                .find_map(|line| {
                    if line.starts_with("Content-Length: ") {
                        line.split(":")
                            .nth(1)
                            .and_then(|idx| idx.trim().parse::<usize>().ok())
                    } else {
                        None
                    }
                })
                .unwrap_or(0);

            let total_length = content_length + header_end;

            // see if we have the length of that
            if buffer.len() < total_length {
                break;
            }

            let body = &buffer[header_end..total_length];
            if let Ok(body_str) = str::from_utf8(body) {
                let _ = tx.send(body_str.to_string());
            }

            buffer.drain(..total_length);
        }
    }
}

pub fn encode_write_response(out: &mut StdoutLock, response: &impl Serialize) {
    let json = serde_json::to_string(&response).unwrap();
    let final_res: String = format!("Content-Length: {}\r\n\r\n{}", json.len(), json);
    log(final_res.clone());
    write!(out, "{}", final_res).unwrap();
    out.flush().unwrap();
}

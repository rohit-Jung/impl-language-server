use std::{io::BufRead, sync::mpsc::Sender};

pub fn decode_message(handle: &mut impl BufRead, tx: Sender<String>) {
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
            // look for end of headers
            let Some(pos) = buffer.windows(4).position(|w| w == b"\r\n\r\n") else {
                break;
            };

            // split headers
            let headers_end = pos + 4; // +4 for the registered nurses
            // convert headers to string
            let headers_str = match str::from_utf8(&buffer[..headers_end]) {
                Ok(s) => s,
                Err(_) => break, // break on error
            };

            // get the content length
            let content_length = headers_str
                .lines()
                .find_map(|line| {
                    if line.starts_with("Content-Length: ") {
                        line.split(":")
                            .nth(1)
                            .and_then(|v| v.trim().parse::<usize>().ok())
                    } else {
                        None
                    }
                })
                .unwrap_or(0);

            let total_length = headers_end + content_length;

            // check if full body is in buffer
            if buffer.len() < total_length {
                break; // continue reading
            }

            // make buffer for content length
            let body = &buffer[headers_end..total_length];
            if let Ok(body_str) = str::from_utf8(body) {
                let _ = tx.send(body_str.to_owned());
            }

            // body.copy_from_slice();
            // remove the read thing;
            buffer.drain(..total_length);
        }
    }
}

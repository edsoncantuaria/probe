//! A tiny local HTTP fixture server so transport tests never touch the network.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{Receiver, channel};
use std::thread;

pub struct Fixture {
    pub base_url: String,
    pub received: Receiver<String>,
}

/// Serves exactly one request with `status` and `body`, then stops. The raw request text
/// (request line, headers and body) is delivered through `received`.
pub fn serve_once(status: u16, body: &'static str) -> Fixture {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base_url = format!("http://{}", listener.local_addr().expect("addr"));
    let (sender, received) = channel();
    thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let mut raw = Vec::new();
        let mut buffer = [0u8; 4096];
        loop {
            let n = stream.read(&mut buffer).unwrap_or(0);
            raw.extend_from_slice(&buffer[..n]);
            if n == 0 || complete(&raw) {
                break;
            }
        }
        let _ = sender.send(String::from_utf8_lossy(&raw).into_owned());
        let reply = format!(
            "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(reply.as_bytes());
    });
    Fixture { base_url, received }
}

fn complete(raw: &[u8]) -> bool {
    let text = String::from_utf8_lossy(raw);
    let Some((head, body)) = text.split_once("\r\n\r\n") else {
        return false;
    };
    let length = head
        .lines()
        .find_map(|l| {
            l.to_ascii_lowercase()
                .strip_prefix("content-length:")
                .map(|v| v.trim().parse::<usize>().unwrap_or(0))
        })
        .unwrap_or(0);
    body.len() >= length
}

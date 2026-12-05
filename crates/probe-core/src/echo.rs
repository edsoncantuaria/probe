//! A local echo server for demos: it answers every request with a JSON description of what it
//! received. It binds to 127.0.0.1 only, so demo requests never leave the machine.

use crate::error::Result;
use serde_json::json;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub struct EchoServer {
    pub addr: SocketAddr,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl EchoServer {
    /// Binds to `127.0.0.1:port` (`0` picks a free port).
    pub fn start(port: u16) -> Result<EchoServer> {
        let listener = TcpListener::bind(("127.0.0.1", port))?;
        listener.set_nonblocking(true)?;
        let addr = listener.local_addr()?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let worker = thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = handle(stream);
                    }
                    Err(_) => thread::sleep(Duration::from_millis(25)),
                }
            }
        });
        Ok(EchoServer {
            addr,
            stop,
            worker: Some(worker),
        })
    }

    pub fn base_url(&self) -> String {
        format!("http://{}", self.addr)
    }
}

impl Drop for EchoServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn read_request(stream: &mut TcpStream) -> std::io::Result<String> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut raw = Vec::new();
    let mut buffer = [0u8; 4096];
    loop {
        let n = stream.read(&mut buffer)?;
        raw.extend_from_slice(&buffer[..n]);
        if n == 0 || is_complete(&raw) {
            return Ok(String::from_utf8_lossy(&raw).into_owned());
        }
    }
}

fn is_complete(raw: &[u8]) -> bool {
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

fn handle(mut stream: TcpStream) -> std::io::Result<()> {
    let raw = read_request(&mut stream)?;
    let (head, body) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
    let mut lines = head.lines();
    let mut start = lines.next().unwrap_or_default().split_whitespace();
    let (method, path) = (
        start.next().unwrap_or_default(),
        start.next().unwrap_or_default(),
    );
    let headers: serde_json::Map<String, serde_json::Value> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), json!(v.trim())))
        .collect();
    let payload =
        json!({ "method": method, "path": path, "headers": headers, "body": body }).to_string();
    let reply = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
        payload.len()
    );
    stream.write_all(reply.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http;
    use crate::model::{Header, Method, Request};

    #[test]
    fn echoes_what_it_received_and_stops_cleanly() {
        let server = EchoServer::start(0).expect("start");
        let mut request = Request::new(
            "e",
            Method::Post,
            format!("{}/items?a=1", server.base_url()),
        );
        request.headers.push(Header::new("X-Demo", "yes"));
        request.body = "{\"k\":1}".into();
        let response = http::send(&request, Duration::from_secs(3)).expect("send");
        let echoed: serde_json::Value = serde_json::from_str(&response.body).expect("json");
        assert_eq!(echoed["method"], "POST");
        assert_eq!(echoed["path"], "/items?a=1");
        assert_eq!(echoed["headers"]["x-demo"], "yes");
        assert_eq!(echoed["body"], "{\"k\":1}");
        drop(server);
    }
}

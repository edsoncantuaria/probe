//! Blocking HTTP transport. The UI runs it on a worker thread.

use crate::error::{Error, Result};
use crate::model::{Header, Request, Response};
use std::time::{Duration, Instant};

const MAX_BODY: u64 = 5 * 1024 * 1024;

pub fn send(request: &Request, timeout: Duration) -> Result<Response> {
    if !(request.url.starts_with("http://") || request.url.starts_with("https://")) {
        return Err(Error::Url(request.url.clone()));
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(timeout))
        .build()
        .into();
    let mut builder = ureq::http::Request::builder()
        .method(request.method.as_str())
        .uri(&request.url);
    for header in &request.headers {
        builder = builder.header(&header.name, &header.value);
    }
    let prepared = builder
        .body(request.body.clone())
        .map_err(|e| Error::Transport(e.to_string()))?;
    let started = Instant::now();
    let mut response = agent
        .run(prepared)
        .map_err(|e| Error::Transport(e.to_string()))?;
    let status = response.status();
    let headers = response
        .headers()
        .iter()
        .map(|(name, value)| Header::new(name.as_str(), String::from_utf8_lossy(value.as_bytes())))
        .collect();
    let body = response
        .body_mut()
        .with_config()
        .limit(MAX_BODY)
        .read_to_string()
        .map_err(|e| Error::Transport(e.to_string()))?;
    Ok(Response {
        status: status.as_u16(),
        reason: status.canonical_reason().unwrap_or_default().to_owned(),
        headers,
        body,
        elapsed_ms: started.elapsed().as_millis(),
    })
}

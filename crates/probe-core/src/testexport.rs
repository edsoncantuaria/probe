//! Export a request plus a fixture response as a cassette that a test can replay and check.
//! Secrets never reach the file: sensitive headers are replaced by `<masked>`.

use crate::error::{Error, Result};
use crate::model::{Header, Request, Response};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

const FORMAT: &str = "probe.cassette";
const MASKED: &str = "<masked>";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cassette {
    pub format: String,
    pub request: Request,
    pub expect_status: u16,
    /// Top-level scalar fields of a JSON response body, compared by equality on replay.
    #[serde(default)]
    pub expect_json: Map<String, Value>,
}

fn is_sensitive(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [
        "authorization",
        "cookie",
        "token",
        "secret",
        "api-key",
        "apikey",
        "signature",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

pub fn mask_headers(headers: &[Header]) -> Vec<Header> {
    headers
        .iter()
        .map(|h| {
            Header::new(
                h.name.clone(),
                if is_sensitive(&h.name) {
                    MASKED
                } else {
                    &h.value
                },
            )
        })
        .collect()
}

pub fn build(request: &Request, response: &Response) -> Cassette {
    let mut masked = request.clone();
    masked.headers = mask_headers(&request.headers);
    let expect_json = serde_json::from_str::<Value>(&response.body)
        .ok()
        .and_then(|v| v.as_object().cloned())
        .map(|object| {
            object
                .into_iter()
                .filter(|(_, v)| !v.is_object() && !v.is_array())
                .collect()
        })
        .unwrap_or_default();
    Cassette {
        format: FORMAT.into(),
        request: masked,
        expect_status: response.status,
        expect_json,
    }
}

pub fn to_text(cassette: &Cassette) -> Result<String> {
    Ok(serde_json::to_string_pretty(cassette)?)
}

pub fn from_text(text: &str) -> Result<Cassette> {
    let cassette: Cassette = serde_json::from_str(text)?;
    if cassette.format != FORMAT {
        return Err(Error::Document(format!(
            "expected `{FORMAT}`, found `{}`",
            cassette.format
        )));
    }
    Ok(cassette)
}

/// Compares a (replayed or live) response with the cassette. Returns the list of mismatches.
pub fn check(cassette: &Cassette, response: &Response) -> Vec<String> {
    let mut problems = Vec::new();
    if response.status != cassette.expect_status {
        problems.push(format!(
            "status: expected {}, got {}",
            cassette.expect_status, response.status
        ));
    }
    let body: Value = serde_json::from_str(&response.body).unwrap_or(Value::Null);
    for (key, expected) in &cassette.expect_json {
        if body.get(key) != Some(expected) {
            problems.push(format!(
                "field `{key}`: expected {expected}, got {}",
                body.get(key).unwrap_or(&Value::Null)
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Method;

    fn response(status: u16, body: &str) -> Response {
        Response {
            status,
            reason: "OK".into(),
            headers: vec![],
            body: body.into(),
            elapsed_ms: 1,
        }
    }

    #[test]
    fn masks_secrets_and_records_scalar_fields() {
        let mut request = Request::new("r", Method::Get, "https://x.test");
        request.headers = vec![
            Header::new("Authorization", "Bearer s3cr3t"),
            Header::new("Accept", "application/json"),
        ];
        let cassette = build(
            &request,
            &response(200, r#"{"id":7,"ok":true,"nested":{"a":1}}"#),
        );
        let text = to_text(&cassette).expect("text");
        assert!(!text.contains("s3cr3t"));
        assert!(text.contains("<masked>") && text.contains("application/json"));
        assert_eq!(cassette.expect_json.len(), 2);
    }

    #[test]
    fn replay_check_reports_mismatches() {
        let request = Request::new("r", Method::Get, "https://x.test");
        let cassette =
            from_text(&to_text(&build(&request, &response(200, r#"{"id":7}"#))).expect("text"))
                .expect("read");
        assert!(check(&cassette, &response(200, r#"{"id":7,"extra":1}"#)).is_empty());
        let problems = check(&cassette, &response(500, r#"{"id":8}"#));
        assert_eq!(problems.len(), 2);
    }

    #[test]
    fn rejects_foreign_formats() {
        assert!(from_text(r#"{"format":"x","request":{"name":"a","method":"GET","url":"u"},"expect_status":200}"#).is_err());
    }
}

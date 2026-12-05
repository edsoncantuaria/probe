//! Postman collection v2.1 import (subset): folders, method, URL, headers and raw body.
//! Auth blocks, scripts and environments are intentionally not imported.

use crate::error::{Error, Result};
use crate::model::{Collection, Header, Method, Request};
use serde_json::Value;

pub fn import(text: &str) -> Result<Collection> {
    let doc: Value = serde_json::from_str(text)?;
    let schema = doc["info"]["schema"].as_str().unwrap_or_default();
    if !schema.contains("collection/v2") {
        return Err(Error::Unsupported(format!(
            "Postman schema `{schema}` (only v2.x)"
        )));
    }
    let name = doc["info"]["name"].as_str().unwrap_or("Postman collection");
    let mut collection = Collection::new(name);
    walk(
        doc["item"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default(),
        "",
        &mut collection,
    )?;
    Ok(collection)
}

fn walk(items: &[Value], prefix: &str, out: &mut Collection) -> Result<()> {
    for item in items {
        let name = item["name"].as_str().unwrap_or("request");
        let label = if prefix.is_empty() {
            name.to_owned()
        } else {
            format!("{prefix} / {name}")
        };
        if let Some(children) = item["item"].as_array() {
            walk(children, &label, out)?;
        } else if item.get("request").is_some() {
            out.requests.push(request(&label, &item["request"])?);
        }
    }
    Ok(())
}

fn request(label: &str, node: &Value) -> Result<Request> {
    let method = node["method"]
        .as_str()
        .and_then(Method::parse)
        .unwrap_or(Method::Get);
    let url = match &node["url"] {
        Value::String(raw) => raw.clone(),
        other => other["raw"].as_str().unwrap_or_default().to_owned(),
    };
    if url.is_empty() {
        return Err(Error::Document(format!("request `{label}` has no URL")));
    }
    let mut request = Request::new(label, method, url);
    for header in node["header"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        if header["disabled"].as_bool().unwrap_or(false) {
            continue;
        }
        if let (Some(key), Some(value)) = (header["key"].as_str(), header["value"].as_str()) {
            request.headers.push(Header::new(key, value));
        }
    }
    if node["body"]["mode"].as_str() == Some("raw") {
        request.body = node["body"]["raw"].as_str().unwrap_or_default().to_owned();
    }
    Ok(request)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = r#"{
      "info": {"name": "Demo", "schema": "https://schema.getpostman.com/json/collection/v2.1.0/collection.json"},
      "item": [
        {"name": "Users", "item": [
          {"name": "List", "request": {"method": "GET", "url": {"raw": "{{baseUrl}}/users"},
            "header": [{"key": "Accept", "value": "application/json"}, {"key": "X-Off", "value": "1", "disabled": true}]}},
          {"name": "Create", "request": {"method": "POST", "url": "{{baseUrl}}/users",
            "body": {"mode": "raw", "raw": "{\"name\":\"Ana\"}"}}}
        ]}
      ]}"#;

    #[test]
    fn flattens_folders_and_reads_requests() {
        let c = import(DOC).expect("import");
        assert_eq!(c.name, "Demo");
        assert_eq!(c.requests.len(), 2);
        assert_eq!(c.requests[0].name, "Users / List");
        assert_eq!(
            c.requests[0].headers,
            vec![Header::new("Accept", "application/json")]
        );
        assert_eq!(c.requests[1].method, Method::Post);
        assert_eq!(c.requests[1].body, "{\"name\":\"Ana\"}");
    }

    #[test]
    fn rejects_other_schemas_and_missing_urls() {
        assert!(matches!(
            import(r#"{"info":{"schema":"v1"},"item":[]}"#),
            Err(Error::Unsupported(_))
        ));
        let no_url = r#"{"info":{"schema":"https://x/collection/v2.1.0/c.json"},"item":[{"name":"a","request":{"method":"GET"}}]}"#;
        assert!(matches!(import(no_url), Err(Error::Document(_))));
    }
}

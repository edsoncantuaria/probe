//! OpenAPI 3.x export: only what the model can state faithfully.

use crate::error::{Error, Result};
use crate::model::Collection;
use serde_json::{Map, Value, json};

/// Exports only what the model can state faithfully: server (common origin), paths, methods,
/// summaries and JSON example bodies. Responses and schemas are not invented.
pub fn export(collection: &Collection) -> Result<String> {
    let mut paths = Map::new();
    let mut origin: Option<String> = None;
    for request in &collection.requests {
        let (base, path) = split_url(&request.url)?;
        match &origin {
            None => origin = Some(base),
            Some(existing) if *existing != base => {
                return Err(Error::Unsupported(
                    "requests with different origins in one OpenAPI export".into(),
                ));
            }
            Some(_) => {}
        }
        let mut operation =
            json!({ "summary": request.name, "responses": { "default": { "description": "" } } });
        if let Ok(example) = serde_json::from_str::<Value>(&request.body) {
            operation["requestBody"] =
                json!({ "content": { "application/json": { "example": example } } });
        }
        let entry = paths.entry(path).or_insert_with(|| json!({}));
        entry[request.method.as_str().to_ascii_lowercase()] = operation;
    }
    let doc = json!({
        "openapi": "3.0.3",
        "info": { "title": collection.name, "version": "1.0.0" },
        "servers": origin.map(|o| vec![json!({ "url": o })]).unwrap_or_default(),
        "paths": paths,
    });
    Ok(serde_json::to_string_pretty(&doc)?)
}

fn split_url(url: &str) -> Result<(String, String)> {
    let without_query = url.split(['?', '#']).next().unwrap_or(url);
    let scheme_end = without_query.find("://").map_or(0, |i| i + 3);
    let path_start = without_query[scheme_end..]
        .find('/')
        .map_or(without_query.len(), |i| scheme_end + i);
    let (base, path) = without_query.split_at(path_start);
    if base.is_empty() {
        return Err(Error::Url(url.to_owned()));
    }
    Ok((
        base.to_owned(),
        if path.is_empty() {
            "/".into()
        } else {
            path.to_owned()
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Method, Request};

    #[test]
    fn export_is_faithful_and_refuses_mixed_origins() {
        let mut c = Collection::new("API");
        let mut post = Request::new("Create", Method::Post, "https://api.test/items");
        post.body = "{\"a\":1}".into();
        c.requests.push(post);
        c.requests.push(Request::new(
            "List",
            Method::Get,
            "https://api.test/items?x=1",
        ));
        let out: Value = serde_json::from_str(&export(&c).expect("export")).expect("json");
        assert_eq!(out["servers"][0]["url"], "https://api.test");
        assert_eq!(
            out["paths"]["/items"]["post"]["requestBody"]["content"]["application/json"]["example"],
            json!({"a":1})
        );
        assert_eq!(out["paths"]["/items"]["get"]["summary"], "List");
        c.requests
            .push(Request::new("Other", Method::Get, "https://other.test/x"));
        assert!(export(&c).is_err());
    }
}

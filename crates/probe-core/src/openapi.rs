//! OpenAPI 3.x import (JSON or YAML) and a faithful minimal export.
//!
//! Import covers paths, methods, summaries, required query parameters with an `example`,
//! path parameters and JSON request bodies (example, or a skeleton built from the schema).
//! `$ref` is resolved only for `#/components/schemas/*`; callbacks, `oneOf`/`allOf` and
//! non-JSON bodies are out of scope and are skipped, never invented.

use crate::error::{Error, Result};
use crate::model::{Collection, Header, Method, Request, Variable};
use serde_json::{Map, Value, json};

pub struct Imported {
    pub collection: Collection,
    /// Variables the imported requests refer to (`baseUrl` plus path parameters).
    pub variables: Vec<Variable>,
}

pub fn import(text: &str) -> Result<Imported> {
    let doc: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(_) => serde_yaml_ng::from_str(text).map_err(|e| Error::Document(e.to_string()))?,
    };
    let version = doc["openapi"].as_str().unwrap_or_default();
    if !version.starts_with("3.") {
        return Err(Error::Unsupported(format!(
            "OpenAPI `{version}` (only 3.x)"
        )));
    }
    let mut variables = vec![Variable {
        name: "baseUrl".into(),
        value: doc["servers"][0]["url"]
            .as_str()
            .unwrap_or("http://localhost:8080")
            .to_owned(),
        secret: false,
    }];
    let mut collection = Collection::new(doc["info"]["title"].as_str().unwrap_or("OpenAPI"));
    let empty = Map::new();
    for (path, item) in doc["paths"].as_object().unwrap_or(&empty) {
        for method in Method::ALL {
            let operation = &item[method.as_str().to_ascii_lowercase()];
            if operation.is_object() {
                collection.requests.push(operation_request(
                    &doc,
                    path,
                    method,
                    operation,
                    &mut variables,
                ));
            }
        }
    }
    Ok(Imported {
        collection,
        variables,
    })
}

fn operation_request(
    doc: &Value,
    path: &str,
    method: Method,
    op: &Value,
    vars: &mut Vec<Variable>,
) -> Request {
    let name = op["summary"]
        .as_str()
        .map_or_else(|| format!("{} {path}", method.as_str()), str::to_owned);
    let mut request = Request::new(
        name,
        method,
        format!("{{{{baseUrl}}}}{}", path_params(path, op, vars)),
    );
    let query: Vec<String> = op["parameters"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter(|p| p["in"] == "query" && p["required"].as_bool().unwrap_or(false))
        .filter_map(|p| {
            Some(format!(
                "{}={}",
                p["name"].as_str()?,
                scalar_text(&p["example"])?
            ))
        })
        .collect();
    if !query.is_empty() {
        request.url = format!("{}?{}", request.url, query.join("&"));
    }
    if let Some(body) = json_body(doc, op) {
        request.body = serde_json::to_string_pretty(&body).unwrap_or_default();
        request
            .headers
            .push(Header::new("Content-Type", "application/json"));
    }
    request
}

/// Rewrites `/users/{id}` to `/users/{{id}}` and registers `id` as a variable.
fn path_params(path: &str, op: &Value, vars: &mut Vec<Variable>) -> String {
    let mut out = String::new();
    let mut rest = path;
    while let Some(start) = rest.find('{') {
        let Some(end) = rest[start..].find('}') else {
            break;
        };
        let name = &rest[start + 1..start + end];
        out.push_str(&rest[..start]);
        out.push_str(&format!("{{{{{name}}}}}"));
        if !vars.iter().any(|v| v.name == name) {
            vars.push(Variable {
                name: name.to_owned(),
                value: param_example(op, name),
                secret: false,
            });
        }
        rest = &rest[start + end + 1..];
    }
    out.push_str(rest);
    out
}

fn param_example(op: &Value, name: &str) -> String {
    op["parameters"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .find(|p| p["name"] == name)
        .and_then(|p| scalar_text(&p["example"]))
        .unwrap_or_default()
}

fn scalar_text(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn json_body(doc: &Value, op: &Value) -> Option<Value> {
    let media = &op["requestBody"]["content"]["application/json"];
    if !media.is_object() {
        return None;
    }
    if !media["example"].is_null() {
        return Some(media["example"].clone());
    }
    skeleton(doc, &media["schema"], 0)
}

fn skeleton(doc: &Value, schema: &Value, depth: usize) -> Option<Value> {
    if depth > 4 {
        return None;
    }
    if let Some(reference) = schema["$ref"].as_str() {
        let name = reference.strip_prefix("#/components/schemas/")?;
        return skeleton(doc, &doc["components"]["schemas"][name], depth + 1);
    }
    if !schema["example"].is_null() {
        return Some(schema["example"].clone());
    }
    match schema["type"].as_str()? {
        "object" => {
            let mut out = Map::new();
            for (key, child) in schema["properties"].as_object()? {
                if let Some(value) = skeleton(doc, child, depth + 1) {
                    out.insert(key.clone(), value);
                }
            }
            Some(Value::Object(out))
        }
        "array" => Some(Value::Array(
            skeleton(doc, &schema["items"], depth + 1)
                .into_iter()
                .collect(),
        )),
        "string" => Some(json!("string")),
        "integer" | "number" => Some(json!(0)),
        "boolean" => Some(json!(false)),
        _ => None,
    }
}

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

    const SPEC: &str = r##"{
      "openapi": "3.0.3",
      "info": {"title": "Pets", "version": "1"},
      "servers": [{"url": "https://pets.example.test/v1"}],
      "paths": {
        "/pets": {
          "get": {"summary": "List pets", "parameters": [{"name": "limit", "in": "query", "required": true, "example": 10}]},
          "post": {"summary": "Create pet", "requestBody": {"content": {"application/json": {"schema": {"$ref": "#/components/schemas/Pet"}}}}}
        },
        "/pets/{petId}": {"get": {"parameters": [{"name": "petId", "in": "path", "example": "p-1"}]}}
      },
      "components": {"schemas": {"Pet": {"type": "object", "properties": {"name": {"type": "string"}, "age": {"type": "integer", "example": 3}}}}}
    }"##;

    #[test]
    fn imports_operations_params_and_bodies() {
        let imported = import(SPEC).expect("import");
        let names: Vec<_> = imported
            .collection
            .requests
            .iter()
            .map(|r| r.name.as_str())
            .collect();
        assert_eq!(names, vec!["List pets", "Create pet", "GET /pets/{petId}"]);
        assert_eq!(
            imported.collection.requests[0].url,
            "{{baseUrl}}/pets?limit=10"
        );
        assert_eq!(
            imported.collection.requests[2].url,
            "{{baseUrl}}/pets/{{petId}}"
        );
        let body: Value =
            serde_json::from_str(&imported.collection.requests[1].body).expect("json");
        assert_eq!(body, json!({"name": "string", "age": 3}));
        assert_eq!(imported.variables[0].value, "https://pets.example.test/v1");
        assert_eq!(
            imported
                .variables
                .iter()
                .find(|v| v.name == "petId")
                .map(|v| v.value.as_str()),
            Some("p-1")
        );
    }

    #[test]
    fn accepts_yaml_and_rejects_other_versions() {
        let yaml = "openapi: 3.1.0\ninfo: {title: Y, version: '1'}\npaths:\n  /a:\n    get: {summary: A}\n";
        assert_eq!(import(yaml).expect("yaml").collection.requests.len(), 1);
        assert!(matches!(
            import(r#"{"swagger":"2.0"}"#),
            Err(Error::Unsupported(_))
        ));
    }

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

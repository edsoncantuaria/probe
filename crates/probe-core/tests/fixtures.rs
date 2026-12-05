//! Importers, contracts and transport exercised against the fixtures in `/fixtures`.

mod support;

use probe_core::model::{Environment, Method, Variable};
use probe_core::vault::{MemoryVault, SecretVault};
use probe_core::{collection_file, curl, http, openapi, postman, signing, testexport, vars};
use std::path::PathBuf;
use std::time::Duration;

fn fixture(path: &str) -> String {
    let full = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(path);
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{}: {e}", full.display()))
}

#[test]
fn curl_fixture_becomes_an_editable_request() {
    let request = curl::parse(&fixture("curl/demo.curl.txt")).expect("parse");
    assert_eq!(request.method, Method::Post);
    assert_eq!(request.url, "https://api.demo.example.test/v1/orders");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer {{demoToken}}")
    );
    assert!(request.body.contains("CAFE-250"));
}

#[test]
fn postman_fixture_flattens_folders() {
    let collection =
        postman::import(&fixture("postman/demo.postman_collection.json")).expect("import");
    let names: Vec<_> = collection
        .requests
        .iter()
        .map(|r| r.name.as_str())
        .collect();
    assert_eq!(
        names,
        vec!["Orders / List orders", "Orders / Create order", "Health"]
    );
    assert_eq!(
        collection.requests[0].url,
        "{{baseUrl}}/v1/orders?status=open"
    );
}

#[test]
fn openapi_yaml_fixture_imports_with_variables() {
    let imported = openapi::import(&fixture("openapi/demo-store.yaml")).expect("import");
    assert_eq!(imported.collection.requests.len(), 3);
    assert_eq!(
        imported.collection.requests[0].url,
        "{{baseUrl}}/v1/orders?status=open"
    );
    assert!(imported.collection.requests[1].body.contains("\"qty\": 2"));
    let order_id = imported
        .variables
        .iter()
        .find(|v| v.name == "orderId")
        .expect("orderId");
    assert_eq!(order_id.value, "ord_1001");
}

#[test]
fn contract_58_collection_opens_and_round_trips_to_openapi() {
    let imported =
        openapi::import(&fixture("contracts/58/rota-horizonte.openapi.json")).expect("import");
    assert_eq!(imported.collection.requests.len(), 4);
    let ids: Vec<_> = imported.variables.iter().map(|v| v.name.as_str()).collect();
    assert!(ids.contains(&"deliveryId") && ids.contains(&"courierId"));
    assert!(
        imported
            .collection
            .requests
            .iter()
            .all(|r| r.url.starts_with("{{baseUrl}}/v1/"))
    );
}

#[test]
fn contract_59_signature_is_valid_and_tampering_is_rejected() {
    let headers: serde_json::Value =
        serde_json::from_str(&fixture("contracts/59/delivery.completed.headers.json"))
            .expect("json");
    let body = fixture("contracts/59/delivery.completed.body.json");
    let (id, secret, signature) = (
        headers["webhook-id"].as_str().expect("id"),
        headers["secret"].as_str().expect("secret"),
        headers["webhook-signature"].as_str().expect("sig"),
    );
    let ts: i64 = headers["webhook-timestamp"]
        .as_str()
        .expect("ts")
        .parse()
        .expect("number");
    // The fixture signature was produced by a different implementation (Python hmac), so this
    // proves interoperability, not just self-consistency.
    assert_eq!(
        signing::verify(secret, id, ts, &body, signature, ts + 1),
        signing::Verdict::Valid
    );
    let tampered = body.replace("delivered", "cancelled");
    assert_eq!(
        signing::verify(secret, id, ts, &tampered, signature, ts + 1),
        signing::Verdict::BadSignature
    );
    assert_eq!(
        signing::verify(secret, id, ts, &body, signature, ts + 10_000),
        signing::Verdict::Expired
    );
}

#[test]
fn contract_59_collection_holds_one_valid_and_one_tampered_request() {
    let collection =
        collection_file::import(&fixture("contracts/59/webhooks.probe.json")).expect("import");
    assert_eq!(collection.requests.len(), 2);
    let verdicts: Vec<_> = collection
        .requests
        .iter()
        .map(|r| {
            let ts = r
                .header("webhook-timestamp")
                .expect("ts")
                .parse()
                .expect("number");
            let secret = "whsec_cHJvYmUtZml4dHVyZS1rZXktMDEyMzQ1Njc4OWFiY2Q=";
            signing::verify(
                secret,
                r.header("webhook-id").expect("id"),
                ts,
                &r.body,
                r.header("webhook-signature").expect("sig"),
                ts,
            )
        })
        .collect();
    assert_eq!(
        verdicts,
        vec![signing::Verdict::Valid, signing::Verdict::BadSignature]
    );
}

#[test]
fn send_resolves_secrets_hits_the_local_server_and_exports_a_clean_cassette() {
    let server = support::serve_once(201, r#"{"id":"ord_1","status":"created"}"#);
    let environment = Environment {
        name: "demo".into(),
        variables: vec![
            Variable {
                name: "baseUrl".into(),
                value: server.base_url.clone(),
                secret: false,
            },
            Variable {
                name: "demoToken".into(),
                value: String::new(),
                secret: true,
            },
        ],
    };
    let vault = MemoryVault::default();
    vault.set("demoToken", "tok-fixture-123").expect("set");

    let mut request = curl::parse(&fixture("curl/demo.curl.txt")).expect("parse");
    request.url = "{{baseUrl}}/v1/orders".into();
    let ready = vars::resolve_request(&request, &environment, &vault).expect("resolve");
    let response = http::send(&ready, Duration::from_secs(5)).expect("send");

    let raw = server
        .received
        .recv_timeout(Duration::from_secs(5))
        .expect("request seen");
    assert!(raw.starts_with("POST /v1/orders HTTP/1.1"), "{raw}");
    assert!(
        raw.to_ascii_lowercase()
            .contains("authorization: bearer tok-fixture-123")
    );
    assert!(raw.contains("CAFE-250"));
    assert_eq!((response.status, response.is_success()), (201, true));
    assert_eq!(response.header("content-type"), Some("application/json"));

    // The cassette is built from the template (with `{{demoToken}}`) and the resolved copy is masked.
    let cassette = testexport::build(&ready, &response);
    let text = testexport::to_text(&cassette).expect("text");
    assert!(!text.contains("tok-fixture-123"));
    let replay = testexport::from_text(&text).expect("read");
    assert!(testexport::check(&replay, &response).is_empty());
}

#[test]
fn undefined_secret_blocks_the_send_before_any_network_call() {
    let environment = Environment {
        name: "demo".into(),
        variables: vec![Variable {
            name: "demoToken".into(),
            value: String::new(),
            secret: true,
        }],
    };
    let request = curl::parse(&fixture("curl/demo.curl.txt")).expect("parse");
    assert!(vars::resolve_request(&request, &environment, &MemoryVault::default()).is_err());
}

#[test]
fn non_http_urls_are_refused() {
    let request = probe_core::model::Request::new("x", Method::Get, "file:///etc/passwd");
    assert!(matches!(
        http::send(&request, Duration::from_secs(1)),
        Err(probe_core::Error::Url(_))
    ));
}

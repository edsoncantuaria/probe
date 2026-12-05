use crate::config;
use crate::state::{App, EditorTab, Message};
use probe_core::i18n::Lang;
use probe_core::model::{Header, Response};
use probe_core::store;
use probe_core::vault::MemoryVault;

fn app() -> App {
    let ws = store::demo().expect("demo workspace");
    App::new(
        ws,
        None,
        Box::new(MemoryVault::default()),
        std::env::temp_dir().join("probe-ui-tests"),
    )
}

fn canned_response() -> Response {
    Response {
        status: 200,
        reason: "OK".into(),
        headers: vec![
            Header::new("content-type", "application/json"),
            Header::new("x-request-id", "7f3a"),
        ],
        body: "{\"ok\":true,\"items\":[1,2,3]}".into(),
        elapsed_ms: 42,
    }
}

fn press(app: &mut App, label: &str) {
    let mut ui = config::test_simulator(app.view());
    ui.click(label)
        .unwrap_or_else(|_| panic!("button {label} not found"));
    for message in ui.into_messages() {
        let _ = app.update(message);
    }
}

fn sees(app: &App, text: &str) -> bool {
    config::test_simulator(app.view()).find(text).is_ok()
}

#[test]
fn boots_with_the_first_demo_request_in_the_editor() {
    let app = app();
    assert_eq!(app.selected, Some((0, 0)));
    assert!(!app.draft.url.is_empty());
    assert!(sees(&app, "Send"));
    assert!(sees(&app, "Send a request to see the response here."));
}

#[test]
fn a_response_shows_status_time_and_size() {
    let mut app = app();
    let _ = app.update(Message::Sent(Ok(canned_response())));
    assert!(sees(&app, "200 OK"));
    assert!(sees(&app, "time 42 ms"));
    assert_eq!(app.ws.history.len(), 1);
    assert!(!app.sending);
}

#[test]
fn transport_errors_become_a_readable_notice() {
    let mut app = app();
    let _ = app.update(Message::Sent(Err("connection refused".into())));
    assert!(
        app.notice
            .as_ref()
            .is_some_and(|n| n.error && n.text.contains("connection refused"))
    );
}

#[test]
fn switching_language_translates_the_window() {
    let mut app = app();
    let _ = app.update(Message::SetLang(Lang::PtBr));
    assert!(sees(&app, "Enviar"));
    let _ = app.update(Message::SetLang(Lang::Es));
    assert!(sees(&app, "Enviar"));
    assert!(sees(&app, "[ historial ]"));
}

#[test]
fn removing_a_request_asks_first_and_cancel_keeps_it() {
    let mut app = app();
    let before = app.ws.collections[0].requests.len();
    let _ = app.update(Message::AskDelete);
    assert!(sees(&app, "Remove this request?"));
    press(&mut app, "Cancel");
    assert_eq!(app.ws.collections[0].requests.len(), before);
    let _ = app.update(Message::AskDelete);
    let _ = app.update(Message::DeleteRequest);
    assert_eq!(app.ws.collections[0].requests.len(), before - 1);
    assert!(!app.confirm_delete);
}

#[test]
fn undefined_variables_block_the_send_with_a_clear_message() {
    let mut app = app();
    let _ = app.update(Message::UrlChanged("{{missing}}/x".into()));
    assert!(app.prepare_send().is_none());
    assert!(
        app.notice
            .as_ref()
            .is_some_and(|n| n.error && n.text.contains("{{missing}}"))
    );
}

#[test]
fn secrets_live_in_the_vault_and_resolve_at_send_time() {
    let mut app = app();
    let index = app
        .ws
        .environment()
        .expect("env")
        .variables
        .iter()
        .position(|v| v.name == "demoToken")
        .expect("token");
    let _ = app.update(Message::SecretSet(index));
    let _ = app.update(Message::SecretInput("s3cr3t-value".into()));
    let _ = app.update(Message::SecretSet(index));
    assert!(app.secret_input.is_empty());
    let _ = app.update(Message::HeaderAdd);
    let last = app.draft.headers.len() - 1;
    let _ = app.update(Message::HeaderName(last, "Authorization".into()));
    let _ = app.update(Message::HeaderValue(last, "Bearer {{demoToken}}".into()));
    let resolved = app.prepare_send().expect("resolves");
    assert!(
        resolved
            .headers
            .iter()
            .any(|h| h.value == "Bearer s3cr3t-value")
    );
    let workspace_json = serde_json::to_string(&app.ws).expect("json");
    assert!(
        !workspace_json.contains("s3cr3t-value"),
        "secret leaked into the workspace file"
    );
}

#[test]
fn copy_as_curl_keeps_secrets_as_placeholders() {
    let mut app = app();
    let _ = app.update(Message::HeaderAdd);
    let last = app.draft.headers.len() - 1;
    let _ = app.update(Message::HeaderName(last, "Authorization".into()));
    let _ = app.update(Message::HeaderValue(last, "Bearer {{demoToken}}".into()));
    let text = probe_core::curl::export(&app.draft);
    assert!(text.contains("{{demoToken}}"));
}

#[test]
fn importing_curl_adds_and_selects_the_request() {
    let mut app = app();
    let before = app.ws.collections[0].requests.len();
    let _ = app.update(Message::CurlInput(
        "curl -X POST https://example.test/a -H 'X-A: 1' -d '{\"k\":1}'".into(),
    ));
    let _ = app.update(Message::ImportCurl);
    assert_eq!(app.ws.collections[0].requests.len(), before + 1);
    assert_eq!(app.draft.url, "https://example.test/a");
}

#[test]
fn invalid_curl_reports_instead_of_failing_silently() {
    let mut app = app();
    let _ = app.update(Message::CurlInput("not a curl".into()));
    let _ = app.update(Message::ImportCurl);
    assert!(app.notice.as_ref().is_some_and(|n| n.error));
}

#[test]
fn the_echo_server_answers_a_real_send_end_to_end() {
    let mut app = app();
    let _ = app.update(Message::EchoToggle);
    let Some(server) = app.echo.as_ref() else {
        return;
    };
    let url = format!("{}/ping", server.base_url());
    let _ = app.update(Message::UrlChanged(url));
    let request = app.prepare_send().expect("resolves");
    let response =
        probe_core::http::send(&request, std::time::Duration::from_secs(3)).expect("echo answers");
    let _ = app.update(Message::Sent(Ok(response)));
    assert!(sees(&app, "200 OK"));
    let _ = app.update(Message::EchoToggle);
    assert!(app.echo.is_none());
}

#[test]
fn history_entry_reopens_its_request() {
    let mut app = app();
    let _ = app.update(Message::UrlChanged("http://127.0.0.1:1/x".into()));
    let _ = app.update(Message::Sent(Ok(canned_response())));
    let _ = app.update(Message::SelectRequest(0, 1));
    let _ = app.update(Message::SelectHistory(0));
    assert_eq!(app.draft.url, "http://127.0.0.1:1/x");
}

#[test]
fn every_screen_renders_in_every_language_and_theme() {
    for lang in Lang::ALL {
        for dark in [true, false] {
            let mut app = app();
            app.lang = lang;
            app.dark = dark;
            for tab in [EditorTab::Headers, EditorTab::Body, EditorTab::Variables] {
                app.tab = tab;
                let _ = config::test_simulator(app.view());
            }
            app.screen = crate::state::Screen::Transfer;
            let _ = config::test_simulator(app.view());
        }
    }
}

#[test]
fn generate_screenshots() {
    let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/screenshots");
    std::fs::create_dir_all(&base).expect("dir");
    for lang in Lang::ALL {
        for (dark, name) in [(true, "blueprint"), (false, "daylight")] {
            let mut app = app();
            app.lang = lang;
            app.dark = dark;
            let _ = app.update(Message::Sent(Ok(canned_response())));
            let mut ui = config::test_simulator(app.view());
            let snapshot = ui.snapshot(&app.theme()).expect("snapshot");
            assert!(
                snapshot
                    .matches_image(base.join(format!("workbench-{}-{name}", lang.code())))
                    .expect("image"),
                "screenshot mismatch: workbench-{}-{name}",
                lang.code()
            );
        }
    }
}

/// Frames of the README preview GIF; `scripts/make-preview.sh` assembles them.
#[test]
fn generate_preview_frames() {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/assets/frames");
    std::fs::create_dir_all(&dir).expect("dir");
    let mut frame = 0usize;
    let mut shoot = |app: &App, hold: usize| {
        let mut ui = config::test_simulator(app.view());
        let snapshot = ui.snapshot(&app.theme()).expect("snapshot");
        for _ in 0..hold {
            let path = dir.join(format!("f{frame:03}"));
            assert!(snapshot.matches_image(&path).expect("image"));
            frame += 1;
        }
    };
    let mut app = app();
    shoot(&app, 8);
    app.sending = true;
    for step in 0..12 {
        app.ping_phase = step as f32 / 12.0;
        shoot(&app, 1);
    }
    app.sending = false;
    let _ = app.update(Message::Sent(Ok(canned_response())));
    shoot(&app, 14);
    let _ = app.update(Message::AskDelete);
    shoot(&app, 8);
    let _ = app.update(Message::CancelDelete);
    let _ = app.update(Message::SetLang(Lang::PtBr));
    shoot(&app, 10);
    let _ = app.update(Message::ToggleTheme);
    shoot(&app, 10);
}

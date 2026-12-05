# Decisions

## Reference projects (issue #60)

| Reference | What I mirrored | Where | Divergence |
| --- | --- | --- | --- |
| egui / iced examples | One module per screen; state, update and view in separate files | `crates/probe/src/{state,update,actions}.rs`, `view/*.rs` | Screens are `impl App` blocks: they all read one shared state |
| cargo-dist / ripgrep | Workspace with a testable core library and a thin binary | `crates/probe-core`, `crates/probe` | No cargo-dist packaging yet; CI only builds |
| slint gallery | Theme as one palette function and styled widgets, not inline colors | `crates/probe/src/theme.rs` | Two palettes (Blueprint, Daylight) with computed WCAG tests |
| Standard Webhooks spec | Signed content `id.timestamp.body`, `whsec_` secrets, `v1,` signatures | `crates/probe-core/src/signing.rs` | Verification returns a typed `Verdict` (ok, tampered, expired) |

## Choices that are not obvious

- **Secrets:** a secret variable keeps only its name in the workspace; the value goes to the OS keychain through a `SecretVault` trait, with an in-memory vault for tests. If the keychain is unreachable the UI says so instead of storing the value in the file.
- **One thread per send:** `ureq` is blocking, so each Send runs on a short-lived thread and returns through a oneshot channel; the UI never blocks and the sonar rings animate only while `sending`.
- **No native dialogs:** removal asks through an in-app modal (`view/modal.rs`).
- **Echo server:** demo requests resolve to `127.0.0.1:8787` so a first run cannot hit a third party.
- **Contract fixtures:** `fixtures/contracts/58` and `59` mirror epics #58 and #59 as of 2026-12-05; they are test data, not live services.
- **Identity:** Cyanotype (cobalt print, white lines, square panels, capsule Send, bracketed tabs, Ubuntu + DM Mono); signature interaction is the sonar ping on Send.

## Size check (2026-12-05)

Largest production files: `theme.rs` 283, `curl.rs` 242, `openapi.rs` 245 (export split into `openapi_export.rs`); no `unwrap` outside tests; clippy `-D warnings` clean.

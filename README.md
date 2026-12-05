# Probe

English · [Português](README.pt-BR.md) · [Español](README.es.md)

![Probe, Blueprint theme](docs/screenshots/hero.png)

A native desktop HTTP client for people who send one request at a time and want to keep it right. Import cURL, Postman and OpenAPI, keep secrets in the OS keychain, sign webhooks, and export a request as a test. No account, no cloud, no telemetry.

![Probe: sending a request, the response, the removal dialog, Portuguese and the Daylight theme](docs/assets/preview.gif)

| Blueprint (dark) | Daylight (light) |
| --- | --- |
| ![Blueprint](docs/screenshots/workbench-en-blueprint-tiny-skia.png) | ![Daylight](docs/screenshots/workbench-en-daylight-tiny-skia.png) |

Captures in Portuguese and Spanish: `docs/screenshots/workbench-pt-BR-*` and `workbench-es-*`.

## Quickstart

Requirements: Rust 1.88+ (edition 2024). On Linux, the X11/Wayland development libraries iced needs and `libdbus-1-dev` for the keychain.

```console
$ cargo run --release -p probe
```

First run opens a demo workspace (a store, the dispatch API contract and a webhooks receiver). Press **Start local echo server**, pick a request and press **Send**: the demo only reaches `127.0.0.1:8787`.

Expected output when verifying the build:

```console
$ cargo test --workspace
test result: ok. 22 passed   (app: UI, theme contrast, ping geometry)
test result: ok. 34 passed   (core: formats, variables, signing, cassette, i18n, store)
test result: ok. 9 passed    (core: fixtures against a local TCP server)
test result: ok. 3 passed    (landing page guards)
```

## What it validates

- Variables: an undefined `{{name}}` blocks the send with a message; a secret without a stored value is an error, never an empty string.
- Secrets live in the OS keychain (Secret Service / Credential Manager). A test proves the value is absent from the workspace JSON; copied cURL, collections and cassettes keep `{{name}}`.
- Standard Webhooks signing and verification (HMAC-SHA256 over `id.timestamp.body`, `v1,<base64>`, 300 s tolerance), checked against a signature produced independently with Python's `hmac` (`fixtures/contracts/59`).
- OpenAPI 3.x JSON/YAML import (`{id}` becomes `{{id}}`, skeleton bodies from schemas) and a faithful minimal export that refuses mixed origins.
- Only `http://` and `https://` are sent; responses are capped at 5 MB.
- Every UI string exists in English, Portuguese and Spanish (a test fails otherwise); text and status colors meet WCAG AA in both themes (computed, not eyeballed).
- 68 automated tests, including headless iced UI tests and snapshot images in three languages and both themes.

## Features

- Method, URL, headers and body editor; pretty-printed JSON response with status, time and size
- Collections, history (last 50) and an environment with plain and secret variables
- Import: cURL command, Postman v2.1, OpenAPI 3.x, Probe collection file
- Export: Probe collection file, OpenAPI (JSON), copy as cURL, request/response as a test cassette
- Local echo server for demos on `127.0.0.1`
- English, Português (Brasil), Español; Blueprint (dark) and Daylight (light)
- Confirmations use an in-app dialog; no native `alert`/`confirm`

## How to test

```console
$ make check    # cargo fmt --check, clippy -D warnings, cargo test --workspace
```

Refresh the preview GIF and social card: `make preview` (deterministic snapshots, no screen recording).

## What Probe is not

Not a team platform (no sync, no shared workspaces), not a load tester and not a mock server. It sends one request at a time from your machine and helps you keep that request correct.

## Layout

```
crates/probe-core   formats, variables, vault, signing, cassette, store, i18n, echo server, HTTP
crates/probe        iced app: state, update, actions, theme, view/*
site/               the landing page (static)
fixtures/           cURL, Postman, OpenAPI and webhook contracts used by the tests
docs/decisions.md   references mirrored and where this project diverges
```

## Limits

Tested on Linux only so far; Windows is built by CI but not exercised by me. Binaries are not packaged yet (no cargo-dist release). The demo contracts under `fixtures/contracts` are mirrors dated 2026-12-05, not live APIs.

Fonts: Ubuntu (Ubuntu Font Licence) and DM Mono (SIL OFL), see `OFL-*.txt`. Licence: MIT.

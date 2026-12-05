# Contributing

```sh
make check   # fmt, clippy -D warnings, tests
```

- Logic lives in `probe-core` and is tested there; `probe` (the iced app) only routes messages and draws.
- Every UI string needs English, Portuguese and Spanish (`crates/probe-core/src/i18n.rs`; a test fails if one is missing).
- Files stay under 300 lines and functions under 40. No `unwrap`/`expect` outside tests.
- Secrets never enter the workspace file, exports, cURL output or logs. A test guards this; keep it green.
- UI changes need refreshed screenshots: delete `docs/screenshots/*.png`, run `cargo test -p probe`, and review the new images in both themes.

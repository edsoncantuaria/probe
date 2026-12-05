# Security

Probe sends only the requests you press Send on. The demo requests point to a local echo server on `127.0.0.1`. Secret variables are stored in the operating system keychain (Secret Service on Linux, Credential Manager on Windows) and are masked in the UI, in the workspace file, in exported cURL, in collections and in test cassettes.

Probe has no telemetry and no account.

To report a vulnerability, open a private security advisory on the repository. Do not file a public issue.

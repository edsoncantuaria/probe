//! cURL import and export (the common subset: method, URL, headers, data, basic auth).

use crate::error::{Error, Result};
use crate::model::{Header, Method, Request};
use base64::Engine;

/// Splits a command line like a POSIX shell would: quotes, backslashes and `\<newline>` continuations.
fn tokenize(input: &str) -> Result<Vec<String>> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_token = false;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('\n') | None => {}
                Some(next) => {
                    current.push(next);
                    in_token = true;
                }
            },
            '\'' => {
                in_token = true;
                loop {
                    match chars.next() {
                        Some('\'') => break,
                        Some(ch) => current.push(ch),
                        None => return Err(Error::Curl("unterminated single quote".into())),
                    }
                }
            }
            '"' => {
                in_token = true;
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some('\\') => match chars.next() {
                            Some(ch @ ('"' | '\\' | '$' | '`')) => current.push(ch),
                            Some('\n') => {}
                            Some(ch) => {
                                current.push('\\');
                                current.push(ch);
                            }
                            None => return Err(Error::Curl("unterminated double quote".into())),
                        },
                        Some(ch) => current.push(ch),
                        None => return Err(Error::Curl("unterminated double quote".into())),
                    }
                }
            }
            c if c.is_whitespace() => {
                if in_token {
                    tokens.push(std::mem::take(&mut current));
                    in_token = false;
                }
            }
            c => {
                current.push(c);
                in_token = true;
            }
        }
    }
    if in_token {
        tokens.push(current);
    }
    Ok(tokens)
}

#[derive(Default)]
struct Parsed {
    method: Option<Method>,
    url: Option<String>,
    headers: Vec<Header>,
    data: Vec<String>,
}

fn split_header(raw: &str) -> Result<Header> {
    let (name, value) = raw
        .split_once(':')
        .ok_or_else(|| Error::Curl(format!("header without ':' → {raw}")))?;
    Ok(Header::new(name.trim(), value.trim()))
}

fn basic_auth(credentials: &str) -> Header {
    let encoded = base64::engine::general_purpose::STANDARD.encode(credentials);
    Header::new("Authorization", format!("Basic {encoded}"))
}

fn take_value<'a>(args: &mut impl Iterator<Item = &'a String>, flag: &str) -> Result<String> {
    args.next()
        .cloned()
        .ok_or_else(|| Error::Curl(format!("{flag} needs a value")))
}

fn apply_flag<'a>(
    flag: &str,
    args: &mut impl Iterator<Item = &'a String>,
    parsed: &mut Parsed,
) -> Result<()> {
    match flag {
        "-X" | "--request" => {
            let value = take_value(args, flag)?;
            parsed.method = Some(
                Method::parse(&value)
                    .ok_or_else(|| Error::Curl(format!("unknown method {value}")))?,
            );
        }
        "-H" | "--header" => parsed.headers.push(split_header(&take_value(args, flag)?)?),
        "-d" | "--data" | "--data-raw" | "--data-binary" | "--data-ascii" | "--data-urlencode" => {
            parsed.data.push(take_value(args, flag)?)
        }
        "--json" => {
            parsed.data.push(take_value(args, flag)?);
            parsed
                .headers
                .push(Header::new("Content-Type", "application/json"));
            parsed
                .headers
                .push(Header::new("Accept", "application/json"));
        }
        "-u" | "--user" => parsed.headers.push(basic_auth(&take_value(args, flag)?)),
        "-A" | "--user-agent" => parsed
            .headers
            .push(Header::new("User-Agent", take_value(args, flag)?)),
        "--url" => parsed.url = Some(take_value(args, flag)?),
        // Flags that do not change the request model.
        "-L" | "--location" | "-s" | "--silent" | "-S" | "--show-error" | "-k" | "--insecure"
        | "-i" | "--include" | "-v" | "--verbose" | "--compressed" | "-f" | "--fail" | "-g"
        | "--globoff" => {}
        other => return Err(Error::Curl(format!("unsupported option {other}"))),
    }
    Ok(())
}

pub fn parse(command: &str) -> Result<Request> {
    let tokens = tokenize(command)?;
    let mut args = tokens.iter().skip_while(|t| t.as_str() == "curl");
    let mut parsed = Parsed::default();
    while let Some(arg) = args.next() {
        if arg.starts_with('-') && arg.len() > 1 {
            apply_flag(arg, &mut args, &mut parsed)?;
        } else if parsed.url.is_none() {
            parsed.url = Some(arg.clone());
        } else {
            return Err(Error::Curl(format!("unexpected argument {arg}")));
        }
    }
    let url = parsed
        .url
        .ok_or_else(|| Error::Curl("no URL found".into()))?;
    let body = parsed.data.join("&");
    let method = parsed.method.unwrap_or(if body.is_empty() {
        Method::Get
    } else {
        Method::Post
    });
    let mut request = Request::new(name_from_url(&url), method, url);
    request.headers = parsed.headers;
    request.body = body;
    Ok(request)
}

fn name_from_url(url: &str) -> String {
    let without_scheme = url.split("://").last().unwrap_or(url);
    let path = without_scheme
        .split(['?', '#'])
        .next()
        .unwrap_or(without_scheme);
    path.trim_end_matches('/').to_owned()
}

fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// Exports a request as a multi-line cURL command. Header values are written as given:
/// callers that must not leak secrets pass a masked copy.
pub fn export(request: &Request) -> String {
    let mut parts = vec![format!(
        "curl -X {} {}",
        request.method.as_str(),
        shell_quote(&request.url)
    )];
    for header in &request.headers {
        parts.push(format!(
            "  -H {}",
            shell_quote(&format!("{}: {}", header.name, header.value))
        ));
    }
    if !request.body.is_empty() {
        parts.push(format!("  --data-raw {}", shell_quote(&request.body)));
    }
    parts.join(" \\\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_method_headers_and_body() {
        let r = parse("curl -X POST https://api.test/items -H 'Content-Type: application/json' -d '{\"a\":1}'")
            .expect("parse");
        assert_eq!(r.method, Method::Post);
        assert_eq!(r.url, "https://api.test/items");
        assert_eq!(r.header("content-type"), Some("application/json"));
        assert_eq!(r.body, "{\"a\":1}");
    }

    #[test]
    fn data_implies_post_and_continuations_work() {
        let r = parse("curl https://api.test/x \\\n  --data-raw 'a=1' \\\n  --data-raw 'b=2'")
            .expect("parse");
        assert_eq!(r.method, Method::Post);
        assert_eq!(r.body, "a=1&b=2");
    }

    #[test]
    fn basic_auth_becomes_a_header() {
        let r = parse("curl -u user:pass https://api.test").expect("parse");
        assert_eq!(r.header("Authorization"), Some("Basic dXNlcjpwYXNz"));
    }

    #[test]
    fn rejects_unknown_options_and_missing_url() {
        assert!(parse("curl --weird https://x").is_err());
        assert!(parse("curl -X GET").is_err());
        assert!(parse("curl 'unterminated").is_err());
    }

    #[test]
    fn export_then_parse_round_trips() {
        let mut original = Request::new("n", Method::Put, "https://api.test/a?b=it's");
        original.headers.push(Header::new("X-Id", "7"));
        original.body = "{\"k\":\"it's\"}".into();
        let again = parse(&export(&original)).expect("parse");
        assert_eq!(again.method, original.method);
        assert_eq!(again.url, original.url);
        assert_eq!(again.headers, original.headers);
        assert_eq!(again.body, original.body);
    }
}

//! `{{name}}` substitution. Secret variables are read from the vault at send time.

use crate::error::{Error, Result};
use crate::model::{Environment, Header, Request};
use crate::vault::SecretVault;

/// Replaces every `{{name}}` in `text`. An undefined name is an error, never an empty string.
pub fn resolve(text: &str, env: &Environment, vault: &dyn SecretVault) -> Result<String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            out.push_str(&rest[start..]);
            return Ok(out);
        };
        out.push_str(&lookup(after[..end].trim(), env, vault)?);
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

fn lookup(name: &str, env: &Environment, vault: &dyn SecretVault) -> Result<String> {
    let variable = env
        .variables
        .iter()
        .find(|v| v.name == name)
        .ok_or_else(|| Error::UndefinedVariable(name.to_owned()))?;
    if variable.secret {
        vault
            .get(name)?
            .ok_or_else(|| Error::UndefinedVariable(name.to_owned()))
    } else {
        Ok(variable.value.clone())
    }
}

/// A copy of the request with every variable replaced, ready to be sent.
pub fn resolve_request(
    request: &Request,
    env: &Environment,
    vault: &dyn SecretVault,
) -> Result<Request> {
    let headers = request
        .headers
        .iter()
        .map(|h| {
            Ok(Header::new(
                resolve(&h.name, env, vault)?,
                resolve(&h.value, env, vault)?,
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Request {
        name: request.name.clone(),
        method: request.method,
        url: resolve(&request.url, env, vault)?,
        headers,
        body: resolve(&request.body, env, vault)?,
    })
}

/// Names of the variables a text refers to, in order of appearance (no duplicates).
pub fn referenced(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else { break };
        let name = after[..end].trim().to_owned();
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
        rest = &after[end + 2..];
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Variable;
    use crate::vault::MemoryVault;

    fn env() -> Environment {
        Environment {
            name: "demo".into(),
            variables: vec![
                Variable {
                    name: "baseUrl".into(),
                    value: "https://api.example.test".into(),
                    secret: false,
                },
                Variable {
                    name: "demoToken".into(),
                    value: String::new(),
                    secret: true,
                },
            ],
        }
    }

    #[test]
    fn replaces_plain_and_secret_variables() {
        let vault = MemoryVault::default();
        vault.set("demoToken", "tok-123").expect("set");
        let text = "{{baseUrl}}/v1?t={{ demoToken }}";
        assert_eq!(
            resolve(text, &env(), &vault).expect("resolve"),
            "https://api.example.test/v1?t=tok-123"
        );
    }

    #[test]
    fn undefined_variable_is_an_error() {
        let vault = MemoryVault::default();
        assert!(matches!(
            resolve("{{missing}}", &env(), &vault),
            Err(Error::UndefinedVariable(name)) if name == "missing"
        ));
        assert!(matches!(
            resolve("{{demoToken}}", &env(), &vault),
            Err(Error::UndefinedVariable(_))
        ));
    }

    #[test]
    fn unterminated_braces_pass_through() {
        let vault = MemoryVault::default();
        assert_eq!(resolve("a {{b", &env(), &vault).expect("resolve"), "a {{b");
    }

    #[test]
    fn lists_referenced_names_once() {
        assert_eq!(referenced("{{a}} {{b}} {{a}}"), vec!["a", "b"]);
    }
}

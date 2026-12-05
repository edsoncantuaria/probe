//! Response body formatting.

/// Pretty-prints JSON; returns `None` when the text is not JSON so callers show it as is.
pub fn json(text: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    serde_json::to_string_pretty(&value).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_json_and_ignores_other_text() {
        assert_eq!(
            json(r#"{"a":[1,2]}"#).as_deref(),
            Some("{\n  \"a\": [\n    1,\n    2\n  ]\n}")
        );
        assert_eq!(json("plain text"), None);
    }
}

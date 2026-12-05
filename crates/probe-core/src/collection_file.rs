//! Probe's own collection file (`probe.collection`, version 1) used for save and export.

use crate::error::{Error, Result};
use crate::model::Collection;
use serde::{Deserialize, Serialize};

const FORMAT: &str = "probe.collection";
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct File {
    format: String,
    version: u32,
    collection: Collection,
}

pub fn export(collection: &Collection) -> Result<String> {
    let file = File {
        format: FORMAT.into(),
        version: VERSION,
        collection: collection.clone(),
    };
    Ok(serde_json::to_string_pretty(&file)?)
}

pub fn import(text: &str) -> Result<Collection> {
    let file: File = serde_json::from_str(text)?;
    if file.format != FORMAT {
        return Err(Error::Document(format!(
            "expected `{FORMAT}`, found `{}`",
            file.format
        )));
    }
    if file.version > VERSION {
        return Err(Error::Unsupported(format!(
            "collection version {}",
            file.version
        )));
    }
    Ok(file.collection)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Method, Request};

    #[test]
    fn round_trips() {
        let mut c = Collection::new("c");
        c.requests
            .push(Request::new("r", Method::Get, "https://x.test"));
        assert_eq!(import(&export(&c).expect("export")).expect("import"), c);
    }

    #[test]
    fn rejects_foreign_documents_and_newer_versions() {
        assert!(import(r#"{"format":"other","version":1,"collection":{"name":"x"}}"#).is_err());
        assert!(
            import(r#"{"format":"probe.collection","version":9,"collection":{"name":"x"}}"#)
                .is_err()
        );
    }
}

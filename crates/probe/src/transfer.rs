//! Import and export of collections from files.

use crate::state::{App, ExportKind, ImportKind};
use probe_core::i18n::{Key, fill};
use probe_core::model::{Collection, Variable};
use probe_core::{Result, collection_file, openapi, postman};

impl App {
    pub fn import_file(&mut self, kind: ImportKind) {
        match self.read_and_parse(kind) {
            Ok((collection, variables)) => {
                let (count, name) = (collection.requests.len(), collection.name.clone());
                self.ws.collections.push(collection);
                self.ws.ensure_variables(&variables);
                self.info(fill(
                    self.tr(Key::Imported),
                    &[("n", &count.to_string()), ("name", &name)],
                ));
            }
            Err(error) => self.fail(&error),
        }
    }

    fn read_and_parse(&self, kind: ImportKind) -> Result<(Collection, Vec<Variable>)> {
        let text = std::fs::read_to_string(self.path_input.trim())?;
        Ok(match kind {
            ImportKind::Postman => (postman::import(&text)?, Vec::new()),
            ImportKind::Probe => (collection_file::import(&text)?, Vec::new()),
            ImportKind::OpenApi => {
                let imported = openapi::import(&text)?;
                (imported.collection, imported.variables)
            }
        })
    }

    pub fn export_file(&mut self, kind: ExportKind) {
        let index = self.selected.map_or(0, |(c, _)| c);
        let Some(collection) = self.ws.collections.get(index).cloned() else {
            return;
        };
        let (suffix, content) = match kind {
            ExportKind::Probe => ("probe.json", collection_file::export(&collection)),
            ExportKind::OpenApi => ("openapi.json", openapi::export(&collection)),
        };
        let file_name = format!("{}.{suffix}", file_stem(&collection.name));
        match content.and_then(|text| self.write_export(&file_name, &text)) {
            Ok(path) => self.info(fill(self.tr(Key::Exported), &[("path", &path)])),
            Err(error) => self.fail(&error),
        }
    }
}

/// A safe file name: ASCII letters and digits, everything else becomes `-`.
pub fn file_stem(name: &str) -> String {
    let stem: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = stem.trim_matches('-');
    if trimmed.is_empty() {
        "collection".into()
    } else {
        trimmed.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::file_stem;

    #[test]
    fn file_names_are_safe() {
        assert_eq!(
            file_stem("Rota Horizonte dispatch (#58)"),
            "rota-horizonte-dispatch---58"
        );
        assert_eq!(file_stem("../../etc"), "etc");
        assert_eq!(file_stem("###"), "collection");
    }
}

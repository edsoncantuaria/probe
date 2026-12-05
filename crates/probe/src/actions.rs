//! Operations that touch the model, the vault, the transport or the disk. Each returns a
//! user-facing `Notice` instead of panicking; the update loop only routes messages here.

use crate::state::{App, EditorTab, Notice};
use iced::widget::text_editor;
use probe_core::i18n::{Key, fill, t};
use probe_core::model::{Method, Request, Variable};
use probe_core::store::{self, HistoryEntry};
use probe_core::{Error, curl, testexport, vars};

impl App {
    pub fn tr(&self, key: Key) -> &'static str {
        t(self.lang, key)
    }

    pub fn info(&mut self, text: String) {
        self.notice = Some(Notice { text, error: false });
    }

    pub fn fail(&mut self, error: &Error) {
        let key = match error {
            Error::UndefinedVariable(_) => Key::ErrUndefinedVariable,
            Error::Vault(_) => Key::ErrVault,
            Error::Transport(_) => Key::ErrTransport,
            Error::Url(_) => Key::ErrUrl,
            Error::Document(_) | Error::Json(_) => Key::ErrDocument,
            Error::Unsupported(_) => Key::ErrUnsupported,
            Error::Curl(_) => Key::ErrCurl,
            Error::Io(_) => Key::ErrIo,
        };
        let name = match error {
            Error::UndefinedVariable(name) => name.as_str(),
            _ => "",
        };
        let text = fill(
            self.tr(key),
            &[
                ("name", &format!("{{{{{name}}}}}")),
                ("detail", &error.to_string()),
            ],
        );
        self.notice = Some(Notice { text, error: true });
    }

    /// Makes `(collection, request)` the one in the editor.
    pub fn select(&mut self, collection: usize, request: usize) {
        let Some(found) = self
            .ws
            .collections
            .get(collection)
            .and_then(|c| c.requests.get(request))
        else {
            return;
        };
        self.selected = Some((collection, request));
        self.load_draft(found.clone());
    }

    pub fn load_draft(&mut self, request: Request) {
        self.body = text_editor::Content::with_text(&request.body);
        self.draft = request;
        self.response = None;
        self.response_view = text_editor::Content::new();
        self.notice = None;
    }

    /// Mirrors the editor back into the collection so edits are never lost.
    pub fn sync_draft(&mut self) {
        self.draft.body = self.body.text().trim_end_matches('\n').to_owned();
        if let Some((c, r)) = self.selected
            && let Some(slot) = self
                .ws
                .collections
                .get_mut(c)
                .and_then(|c| c.requests.get_mut(r))
        {
            *slot = self.draft.clone();
        }
    }

    pub fn new_request(&mut self) {
        let name = self.lang_new_name();
        let Some(collection) = self.ws.collections.first_mut() else {
            return;
        };
        collection
            .requests
            .push(Request::new(name, Method::Get, ""));
        let index = collection.requests.len() - 1;
        self.select(0, index);
        self.tab = EditorTab::Headers;
    }

    fn lang_new_name(&self) -> String {
        t(self.lang, Key::NewRequest).to_owned()
    }

    pub fn delete_request(&mut self) {
        let Some((c, r)) = self.selected.take() else {
            return;
        };
        if let Some(collection) = self.ws.collections.get_mut(c)
            && r < collection.requests.len()
        {
            collection.requests.remove(r);
        }
        self.draft = Request::new("", Method::Get, "");
        self.body = text_editor::Content::new();
    }

    /// Resolves variables and secrets; the result never leaves memory except through the transport.
    pub fn prepare_send(&mut self) -> Option<Request> {
        self.sync_draft();
        let environment = self.ws.environment().cloned().unwrap_or_default();
        match vars::resolve_request(&self.draft, &environment, self.vault.as_ref()) {
            Ok(request) => Some(request),
            Err(error) => {
                self.fail(&error);
                None
            }
        }
    }

    pub fn record_history(&mut self, status: u16, elapsed_ms: u128) {
        let entry = HistoryEntry {
            request: self.draft.clone(),
            status,
            elapsed_ms: elapsed_ms as u64,
        };
        self.ws.record(entry);
    }

    pub fn copy_curl(&mut self) -> iced::Task<crate::state::Message> {
        self.sync_draft();
        self.info(self.tr(Key::CurlCopied).to_owned());
        iced::clipboard::write(curl::export(&self.draft))
    }

    pub fn import_curl(&mut self) {
        match curl::parse(&self.curl_input) {
            Ok(request) => {
                let Some(collection) = self.ws.collections.first_mut() else {
                    return;
                };
                collection.requests.push(request);
                let index = collection.requests.len() - 1;
                let name = collection.name.clone();
                self.select(0, index);
                self.curl_input.clear();
                self.screen = crate::state::Screen::Workbench;
                self.info(fill(self.tr(Key::Imported), &[("n", "1"), ("name", &name)]));
            }
            Err(error) => self.fail(&error),
        }
    }

    /// First press opens the input for that variable; the next one stores the value in the vault.
    pub fn secret_action(&mut self, index: usize) {
        if self.secret_target == Some(index) {
            self.set_secret(index);
        } else {
            self.secret_target = Some(index);
            self.secret_input.clear();
        }
    }

    fn set_secret(&mut self, index: usize) {
        let Some(name) = self.variable(index).map(|v| v.name.clone()) else {
            return;
        };
        if self.secret_input.is_empty() {
            return;
        }
        match self.vault.set(&name, &self.secret_input) {
            Ok(()) => {
                self.secret_input.clear();
                self.secret_target = None;
                self.info(format!("{name}: {}", self.tr(Key::SecretInKeychain)));
            }
            Err(_) => {
                self.secret_input.clear();
                self.notice = Some(Notice {
                    text: self.tr(Key::SecretNoVault).to_owned(),
                    error: true,
                });
            }
        }
    }

    pub fn variable(&self, index: usize) -> Option<&Variable> {
        self.ws.environment().and_then(|e| e.variables.get(index))
    }

    pub fn variables_mut(&mut self) -> Option<&mut Vec<Variable>> {
        self.ws.environments.first_mut().map(|e| &mut e.variables)
    }

    pub fn export_test(&mut self) {
        let Some(response) = self.response.clone() else {
            return;
        };
        let cassette = testexport::build(&self.draft, &response);
        let result = testexport::to_text(&cassette)
            .and_then(|text| self.write_export("test.cassette.json", &text));
        match result {
            Ok(path) => self.info(fill(self.tr(Key::TestSaved), &[("path", &path)])),
            Err(error) => self.fail(&error),
        }
    }

    pub fn write_export(&self, file_name: &str, text: &str) -> probe_core::Result<String> {
        std::fs::create_dir_all(&self.export_dir)?;
        let path = self.export_dir.join(file_name);
        std::fs::write(&path, text)?;
        Ok(path.display().to_string())
    }

    /// Saves the workspace; failure is reported, never ignored.
    pub fn persist(&mut self) {
        self.ws.lang = self.lang.code().to_owned();
        self.ws.dark = self.dark;
        if let Some(path) = self.ws_path.clone()
            && let Err(error) = store::save(&path, &self.ws)
        {
            self.fail(&error);
        }
    }
}

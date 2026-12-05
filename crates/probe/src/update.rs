//! The update loop: routes each message to the state change it stands for.

use crate::state::{App, Message};
use iced::Task;
use iced::widget::text_editor;
use probe_core::i18n::{Key, fill};
use probe_core::model::{Header, Variable};
use probe_core::{http, pretty};
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(30);

impl App {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        let task = self.route(message);
        self.sync_draft();
        self.persist();
        task
    }

    fn route(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Send => return self.send(),
            Message::Sent(result) => self.finish_send(result),
            Message::CopyCurl => return self.copy_curl(),
            Message::Tick => self.ping_phase = (self.ping_phase + 0.04) % 1.0,
            Message::Navigate(screen) => self.screen = screen,
            Message::DismissNotice => self.notice = None,
            Message::EchoToggle => self.toggle_echo(),
            Message::SetLang(lang) => self.lang = lang,
            Message::ToggleTheme => self.dark = !self.dark,
            other => self.edit(other),
        }
        Task::none()
    }

    fn edit(&mut self, message: Message) {
        match message {
            Message::SelectRequest(c, r) => self.select(c, r),
            Message::SelectHistory(i) => self.select_history(i),
            Message::NewRequest => self.new_request(),
            Message::AskDelete => self.confirm_delete = self.selected.is_some(),
            Message::CancelDelete => self.confirm_delete = false,
            Message::DeleteRequest => {
                self.confirm_delete = false;
                self.delete_request();
            }
            Message::MethodChanged(method) => self.draft.method = method,
            Message::UrlChanged(url) => self.draft.url = url,
            Message::EditorTab(tab) => self.tab = tab,
            Message::ResponseTab(tab) => self.response_tab = tab,
            Message::BodyAction(action) => self.body.perform(action),
            Message::ResponseAction(action) => self.read_only_action(action),
            Message::ExportTest => self.export_test(),
            Message::CurlInput(text) => self.curl_input = text,
            Message::ImportCurl => self.import_curl(),
            Message::PathInput(text) => self.path_input = text,
            Message::ImportFile(kind) => self.import_file(kind),
            Message::ExportFile(kind) => self.export_file(kind),
            other => self.edit_lists(other),
        }
    }

    fn edit_lists(&mut self, message: Message) {
        match message {
            Message::HeaderName(i, text) => {
                if let Some(h) = self.draft.headers.get_mut(i) {
                    h.name = text;
                }
            }
            Message::HeaderValue(i, text) => {
                if let Some(h) = self.draft.headers.get_mut(i) {
                    h.value = text;
                }
            }
            Message::HeaderAdd => self.draft.headers.push(Header::new("", "")),
            Message::HeaderRemove(i) if i < self.draft.headers.len() => {
                self.draft.headers.remove(i);
            }
            Message::VarName(i, text) => self.with_variable(i, |v| v.name = text),
            Message::VarValue(i, text) => self.with_variable(i, |v| v.value = text),
            Message::VarSecretToggle(i) => self.toggle_secret(i),
            Message::VarAdd => {
                if let Some(vars) = self.variables_mut() {
                    vars.push(Variable {
                        name: String::new(),
                        value: String::new(),
                        secret: false,
                    });
                }
            }
            Message::VarRemove(i) => self.remove_variable(i),
            Message::SecretInput(text) => self.secret_input = text,
            Message::SecretSet(i) => self.secret_action(i),
            _ => {}
        }
    }

    fn with_variable(&mut self, index: usize, change: impl FnOnce(&mut Variable)) {
        if let Some(variable) = self.variables_mut().and_then(|v| v.get_mut(index)) {
            change(variable);
        }
    }

    /// A secret never keeps its value in the workspace file: it moves to the vault or is cleared.
    fn toggle_secret(&mut self, index: usize) {
        self.with_variable(index, |v| {
            v.secret = !v.secret;
            v.value.clear();
        });
    }

    fn remove_variable(&mut self, index: usize) {
        if let Some(name) = self.variable(index).map(|v| v.name.clone()) {
            let _ = self.vault.delete(&name);
        }
        if let Some(vars) = self.variables_mut().filter(|v| index < v.len()) {
            vars.remove(index);
        }
    }

    fn read_only_action(&mut self, action: text_editor::Action) {
        if !action.is_edit() {
            self.response_view.perform(action);
        }
    }

    fn select_history(&mut self, index: usize) {
        if let Some(entry) = self.ws.history.get(index).cloned() {
            self.selected = None;
            self.load_draft(entry.request);
        }
    }

    fn toggle_echo(&mut self) {
        if self.echo.take().is_some() {
            return;
        }
        match probe_core::echo::EchoServer::start(probe_core::store::DEMO_PORT) {
            Ok(server) => {
                let text = fill(
                    self.tr(Key::EchoRunning),
                    &[("addr", &server.addr.to_string())],
                );
                self.echo = Some(server);
                self.info(text);
            }
            Err(error) => self.fail(&error),
        }
    }

    fn send(&mut self) -> Task<Message> {
        if self.sending || self.draft.url.trim().is_empty() {
            return Task::none();
        }
        let Some(request) = self.prepare_send() else {
            return Task::none();
        };
        self.sending = true;
        self.notice = None;
        let (sender, receiver) = iced::futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let _ = sender.send(http::send(&request, TIMEOUT).map_err(|e| e.to_string()));
        });
        Task::perform(
            async move {
                receiver
                    .await
                    .unwrap_or_else(|_| Err("worker stopped".into()))
            },
            Message::Sent,
        )
    }

    fn finish_send(&mut self, result: Result<probe_core::model::Response, String>) {
        self.sending = false;
        match result {
            Ok(response) => {
                let shown = pretty::json(&response.body).unwrap_or_else(|| response.body.clone());
                self.response_view = text_editor::Content::with_text(&shown);
                self.record_history(response.status, response.elapsed_ms);
                self.response = Some(response);
            }
            Err(detail) => {
                let text = fill(self.tr(Key::ErrTransport), &[("detail", &detail)]);
                self.notice = Some(crate::state::Notice { text, error: true });
            }
        }
    }
}

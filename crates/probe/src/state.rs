//! Application state and the message vocabulary.

use iced::widget::text_editor;
use probe_core::echo::EchoServer;
use probe_core::i18n::Lang;
use probe_core::model::{Method, Request, Response};
use probe_core::store::{self, Workspace};
use probe_core::vault::SecretVault;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Workbench,
    Transfer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorTab {
    Headers,
    Body,
    Variables,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseTab {
    Body,
    Headers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportKind {
    Postman,
    OpenApi,
    Probe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportKind {
    Probe,
    OpenApi,
}

/// A one-line message under the toolbar; errors use the "bad" color.
#[derive(Debug, Clone)]
pub struct Notice {
    pub text: String,
    pub error: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Screen),
    SelectRequest(usize, usize),
    SelectHistory(usize),
    NewRequest,
    AskDelete,
    CancelDelete,
    DeleteRequest,
    MethodChanged(Method),
    UrlChanged(String),
    HeaderName(usize, String),
    HeaderValue(usize, String),
    HeaderAdd,
    HeaderRemove(usize),
    BodyAction(text_editor::Action),
    EditorTab(EditorTab),
    Send,
    Sent(Result<Response, String>),
    Tick,
    ResponseTab(ResponseTab),
    ResponseAction(text_editor::Action),
    VarName(usize, String),
    VarValue(usize, String),
    VarSecretToggle(usize),
    VarAdd,
    VarRemove(usize),
    SecretInput(String),
    SecretSet(usize),
    CurlInput(String),
    ImportCurl,
    PathInput(String),
    ImportFile(ImportKind),
    ExportFile(ExportKind),
    CopyCurl,
    ExportTest,
    SetLang(Lang),
    ToggleTheme,
    EchoToggle,
    DismissNotice,
}

pub struct App {
    pub ws: Workspace,
    pub ws_path: Option<PathBuf>,
    pub vault: Box<dyn SecretVault>,
    pub lang: Lang,
    pub dark: bool,
    pub screen: Screen,
    pub selected: Option<(usize, usize)>,
    pub draft: Request,
    pub body: text_editor::Content,
    pub tab: EditorTab,
    pub response: Option<Response>,
    pub response_view: text_editor::Content,
    pub response_tab: ResponseTab,
    pub sending: bool,
    pub ping_phase: f32,
    pub echo: Option<EchoServer>,
    pub notice: Option<Notice>,
    pub curl_input: String,
    pub path_input: String,
    pub secret_input: String,
    pub secret_target: Option<usize>,
    pub confirm_delete: bool,
    pub export_dir: PathBuf,
}

impl App {
    pub fn new(
        ws: Workspace,
        ws_path: Option<PathBuf>,
        vault: Box<dyn SecretVault>,
        export_dir: PathBuf,
    ) -> App {
        let lang = if ws.lang.is_empty() {
            Lang::En
        } else {
            Lang::from_code(&ws.lang)
        };
        let dark = ws.dark;
        let mut app = App {
            ws,
            ws_path,
            vault,
            lang,
            dark,
            screen: Screen::Workbench,
            selected: None,
            draft: Request::new("", Method::Get, ""),
            body: text_editor::Content::new(),
            tab: EditorTab::Headers,
            response: None,
            response_view: text_editor::Content::new(),
            response_tab: ResponseTab::Body,
            sending: false,
            ping_phase: 0.0,
            echo: None,
            notice: None,
            curl_input: String::new(),
            path_input: String::new(),
            secret_input: String::new(),
            secret_target: None,
            confirm_delete: false,
            export_dir,
        };
        if !app.ws.collections.iter().all(|c| c.requests.is_empty()) {
            app.select(0, 0);
        }
        app
    }

    /// Loads the first workspace from disk (or the demo) and the OS keychain.
    pub fn boot() -> (App, iced::Task<Message>) {
        let path = store::default_dir().join("state.json");
        let ws = store::load(&path)
            .or_else(|_| store::demo())
            .unwrap_or_else(|_| empty_workspace());
        let vault = Box::new(probe_core::vault::KeyringVault::new("probe"));
        (
            App::new(ws, Some(path), vault, store::default_dir().join("exports")),
            iced::Task::none(),
        )
    }
}

pub fn empty_workspace() -> Workspace {
    Workspace {
        collections: vec![probe_core::model::Collection::new("Collection")],
        environments: vec![probe_core::model::Environment {
            name: "demo".into(),
            variables: vec![],
        }],
        history: vec![],
        lang: String::new(),
        dark: true,
    }
}

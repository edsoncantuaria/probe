//! Workspace persistence: collections, environments, history and preferences in one JSON file.
//! Secret values are never part of it; they live in the vault.

use crate::collection_file;
use crate::error::Result;
use crate::model::{Collection, Environment, Request, Variable};
use crate::openapi;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const HISTORY_LIMIT: usize = 50;
pub const DEMO_PORT: u16 = 8787;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub request: Request,
    pub status: u16,
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Workspace {
    pub collections: Vec<Collection>,
    pub environments: Vec<Environment>,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
    #[serde(default)]
    pub lang: String,
    #[serde(default = "yes")]
    pub dark: bool,
}

fn yes() -> bool {
    true
}

impl Workspace {
    pub fn record(&mut self, entry: HistoryEntry) {
        self.history.insert(0, entry);
        self.history.truncate(HISTORY_LIMIT);
    }

    pub fn environment(&self) -> Option<&Environment> {
        self.environments.first()
    }

    /// Adds variables that do not exist yet to the active environment (used after imports).
    pub fn ensure_variables(&mut self, wanted: &[Variable]) {
        let Some(environment) = self.environments.first_mut() else {
            return;
        };
        for variable in wanted {
            if !environment
                .variables
                .iter()
                .any(|v| v.name == variable.name)
            {
                environment.variables.push(variable.clone());
            }
        }
    }
}

/// `~/.config/probe` on Linux, `%APPDATA%\probe` on Windows.
pub fn default_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("probe")
}

pub fn load(path: &Path) -> Result<Workspace> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(serde_json::from_str(&text)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => demo(),
        Err(e) => Err(e.into()),
    }
}

/// Writes through a temporary file so a crash never leaves a half-written workspace.
pub fn save(path: &Path, workspace: &Workspace) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(workspace)?)?;
    std::fs::rename(tmp, path)?;
    Ok(())
}

/// First-run workspace: a demo store, the portfolio contracts and a local-only environment.
pub fn demo() -> Result<Workspace> {
    let mut store = crate::postman::import(include_str!(
        "../../../fixtures/postman/demo.postman_collection.json"
    ))?;
    store.name = "Demo store".into();
    let dispatch = openapi::import(include_str!(
        "../../../fixtures/contracts/58/rota-horizonte.openapi.json"
    ))?;
    let mut dispatch_collection = dispatch.collection;
    dispatch_collection.name = "Dispatch API (#58)".into();
    let mut webhooks = collection_file::import(include_str!(
        "../../../fixtures/contracts/59/webhooks.probe.json"
    ))?;
    webhooks.name = "Webhooks receiver (#59)".into();
    let local = format!("http://127.0.0.1:{DEMO_PORT}");
    let mut variables = vec![
        Variable {
            name: "baseUrl".into(),
            value: local.clone(),
            secret: false,
        },
        Variable {
            name: "receiverUrl".into(),
            value: local,
            secret: false,
        },
        Variable {
            name: "demoToken".into(),
            value: String::new(),
            secret: true,
        },
    ];
    for extra in dispatch
        .variables
        .into_iter()
        .filter(|v| v.name != "baseUrl")
    {
        variables.push(extra);
    }
    Ok(Workspace {
        collections: vec![store, dispatch_collection, webhooks],
        environments: vec![Environment {
            name: "demo".into(),
            variables,
        }],
        history: Vec::new(),
        lang: String::new(),
        dark: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Method;

    #[test]
    fn first_run_gives_the_demo_workspace_pointing_only_at_localhost() {
        let ws = demo().expect("demo");
        assert_eq!(ws.collections.len(), 3);
        let env = ws.environment().expect("env");
        for name in ["baseUrl", "receiverUrl"] {
            let value = &env
                .variables
                .iter()
                .find(|v| v.name == name)
                .expect(name)
                .value;
            assert!(value.starts_with("http://127.0.0.1:"), "{name} → {value}");
        }
        assert!(
            env.variables
                .iter()
                .find(|v| v.name == "demoToken")
                .expect("token")
                .secret
        );
        assert!(
            env.variables
                .iter()
                .filter(|v| v.secret)
                .all(|v| v.value.is_empty())
        );
    }

    #[test]
    fn save_then_load_round_trips_and_history_is_capped() {
        let dir = tempfile::tempdir().expect("dir");
        let path = dir.path().join("state.json");
        let mut ws = demo().expect("demo");
        for i in 0..(HISTORY_LIMIT + 5) {
            ws.record(HistoryEntry {
                request: Request::new(format!("r{i}"), Method::Get, "http://127.0.0.1/"),
                status: 200,
                elapsed_ms: 1,
            });
        }
        assert_eq!(ws.history.len(), HISTORY_LIMIT);
        assert_eq!(
            ws.history[0].request.name,
            format!("r{}", HISTORY_LIMIT + 4)
        );
        save(&path, &ws).expect("save");
        assert_eq!(load(&path).expect("load"), ws);
    }

    #[test]
    fn ensure_variables_adds_only_missing_ones() {
        let mut ws = demo().expect("demo");
        let before = ws.environment().expect("env").variables.len();
        ws.ensure_variables(&[
            Variable {
                name: "baseUrl".into(),
                value: "other".into(),
                secret: false,
            },
            Variable {
                name: "newOne".into(),
                value: "1".into(),
                secret: false,
            },
        ]);
        assert_eq!(ws.environment().expect("env").variables.len(), before + 1);
    }
}

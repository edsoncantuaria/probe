//! Secret storage. Secret variable values live in the operating-system keychain
//! (Secret Service on Linux, Credential Manager on Windows) and never touch disk in clear.

use crate::error::{Error, Result};
use std::cell::RefCell;
use std::collections::HashMap;

pub trait SecretVault {
    fn get(&self, name: &str) -> Result<Option<String>>;
    fn set(&self, name: &str, value: &str) -> Result<()>;
    fn delete(&self, name: &str) -> Result<()>;
}

/// OS keychain. When it is unavailable every call returns `Error::Vault`; callers must
/// refuse to persist the secret instead of falling back to a file.
pub struct KeyringVault {
    service: String,
}

impl KeyringVault {
    pub fn new(service: impl Into<String>) -> Self {
        KeyringVault {
            service: service.into(),
        }
    }

    fn entry(&self, name: &str) -> Result<keyring::Entry> {
        keyring::Entry::new(&self.service, name).map_err(|e| Error::Vault(e.to_string()))
    }
}

impl SecretVault for KeyringVault {
    fn get(&self, name: &str) -> Result<Option<String>> {
        match self.entry(name)?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(Error::Vault(e.to_string())),
        }
    }

    fn set(&self, name: &str, value: &str) -> Result<()> {
        self.entry(name)?
            .set_password(value)
            .map_err(|e| Error::Vault(e.to_string()))
    }

    fn delete(&self, name: &str) -> Result<()> {
        match self.entry(name)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(Error::Vault(e.to_string())),
        }
    }
}

/// In-memory vault used by tests and by the demo when no keychain is reachable.
#[derive(Default)]
pub struct MemoryVault {
    values: RefCell<HashMap<String, String>>,
}

impl SecretVault for MemoryVault {
    fn get(&self, name: &str) -> Result<Option<String>> {
        Ok(self.values.borrow().get(name).cloned())
    }

    fn set(&self, name: &str, value: &str) -> Result<()> {
        self.values
            .borrow_mut()
            .insert(name.to_owned(), value.to_owned());
        Ok(())
    }

    fn delete(&self, name: &str) -> Result<()> {
        self.values.borrow_mut().remove(name);
        Ok(())
    }
}

/// Fixed-width mask: never reveals the length or any character of the secret.
pub fn mask(_secret: &str) -> String {
    "••••••••".to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_vault_round_trip() {
        let vault = MemoryVault::default();
        assert_eq!(vault.get("token").unwrap_or(None), None);
        vault.set("token", "abc").expect("set");
        assert_eq!(vault.get("token").expect("get"), Some("abc".into()));
        vault.delete("token").expect("delete");
        assert_eq!(vault.get("token").expect("get"), None);
    }

    #[test]
    fn mask_hides_content_and_length() {
        assert_eq!(mask("a"), mask("a-very-long-secret-value"));
        assert!(!mask("secret").contains("secret"));
    }
}

// Bismillah
//
// sites.rs — Ozden FTP v0.2
// Persist connection metadata separately from optional system credentials.
//
// Started Date: December 2026
// Webpage: https://bug7a.github.io/
//
// Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
// Licensed under the Apache License, Version 2.0
// SPDX-License-Identifier: Apache-2.0

use crate::files::Result;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};
use tempfile::NamedTempFile;
use uuid::Uuid;

const STORAGE: &str = "Cannot read or save the site list.";
const VAULT: &str = "The system keyring is unavailable. Check access or enter a password.";
const MISSING: &str = "Site not found.";
const DUPLICATE: &str = "Choose a unique name.";
// WHY the old name: the passwords kept by the first release are found by it (the identifier of tauri.conf.json too).
const SERVICE: &str = "io.github.bug7a.ozden-transfer";

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Ftp,
    Ftps,
    Sftp,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct Target {
    pub protocol: Protocol,
    pub host: String,
    pub port: u16,
    pub user: String,
    #[serde(default)]
    pub key: String,
}

impl Target {
    pub fn validate(&self) -> Result<()> {
        if self.host.is_empty()
            || self.host.contains(['/', '@'])
            || self
                .host
                .chars()
                .any(|c| c.is_whitespace() || c.is_control())
            || self.port == 0
            || self.user.trim().is_empty()
            || self.user.chars().any(char::is_control)
            || (!self.key.is_empty() && self.protocol != Protocol::Sftp)
        {
            return Err("Check the host, port and username.");
        }
        Ok(())
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Pair {
    pub local: String,
    pub remote: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Profile {
    id: String,
    name: String,
    target: Target,
    kept: bool,
    last: Option<Pair>,
    bookmarks: BTreeMap<String, Pair>,
}

#[derive(Default, Serialize, Deserialize, Clone)]
struct Catalog {
    sites: Vec<Profile>,
    hosts: BTreeMap<String, String>,
    // The type of each key in `hosts` ("ssh-ed25519"). An older list has none.
    #[serde(default)]
    kinds: BTreeMap<String, String>,
}

// A server key: the one the person trusted, or the one a server shows now.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct HostKey {
    pub fingerprint: String,
    pub kind: String,
}

fn identity(target: &Target) -> String {
    format!("[{}]:{}", target.host.to_lowercase(), target.port)
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum Action {
    List,
    Save {
        id: Option<String>,
        name: String,
        target: Target,
        keep: bool,
        password: String,
    },
    Delete {
        id: String,
    },
    Remember {
        id: String,
        pair: Pair,
    },
    Bookmark {
        id: String,
        name: String,
        pair: Option<Pair>,
    },
}

pub struct Store {
    path: PathBuf,
}

fn keyring(id: &str) -> Result<keyring::Entry> {
    keyring::Entry::new(SERVICE, id).map_err(|_| VAULT)
}

fn forget(id: &str) -> Result<()> {
    match keyring(id)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err(VAULT),
    }
}

fn clean(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 100 || name.chars().any(char::is_control) {
        return Err(DUPLICATE);
    }
    Ok(name.to_owned())
}

impl Store {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path: path.join("sites.json"),
        }
    }

    fn read(&self) -> Result<Catalog> {
        match fs::read(&self.path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| STORAGE),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Catalog::default()),
            Err(_) => Err(STORAGE),
        }
    }

    fn write(&self, data: &Catalog) -> Result<()> {
        let parent = self.path.parent().ok_or(STORAGE)?;
        fs::create_dir_all(parent).map_err(|_| STORAGE)?;
        let mut file = NamedTempFile::new_in(parent).map_err(|_| STORAGE)?;
        serde_json::to_writer_pretty(&mut file, data).map_err(|_| STORAGE)?;
        file.as_file().sync_all().map_err(|_| STORAGE)?;
        file.persist(&self.path).map_err(|_| STORAGE)?;
        Ok(())
    }

    // The key trusted for this host and port. Its `kind` is empty when an older version saved it.
    pub fn known(&self, target: &Target) -> Result<Option<HostKey>> {
        let data = self.read()?;
        let identity = identity(target);
        Ok(data.hosts.get(&identity).map(|fingerprint| HostKey {
            fingerprint: fingerprint.clone(),
            kind: data.kinds.get(&identity).cloned().unwrap_or_default(),
        }))
    }

    // The error is the question for the person, and only the very words of that question are its approval:
    // a yes to a new server never replaces a key that is already trusted.
    pub fn verify(
        &self,
        target: &Target,
        key: &HostKey,
        approval: Option<&str>,
    ) -> std::result::Result<(), String> {
        let known = self.known(target)?;
        if known.as_ref() == Some(key) {
            return Ok(());
        }
        let mut data = self.read()?;
        let identity = identity(target);
        data.kinds.insert(identity.clone(), key.kind.clone());
        let question = match known {
            Some(known) if known.fingerprint == key.fingerprint => {
                // The key is trusted, only its type is new here. A login does not need this note.
                let _ = self.write(&data);
                return Ok(());
            }
            Some(known) => format!("CHANGED {} {}", known.fingerprint, key.fingerprint),
            None => format!("VERIFY {}", key.fingerprint),
        };
        if approval != Some(question.as_str()) {
            return Err(question);
        }
        data.hosts.insert(identity, key.fingerprint.clone());
        Ok(self.write(&data)?)
    }

    pub fn password(&self, id: Option<&str>, target: &Target, supplied: String) -> Result<String> {
        let Some(id) = id else { return Ok(supplied) };
        let sites = self.read()?.sites;
        let site = sites
            .iter()
            .find(|site| site.id == id && site.target == *target)
            .ok_or(MISSING)?;
        if !supplied.is_empty() || !site.kept || !target.key.is_empty() {
            return Ok(supplied);
        }
        keyring(id)?.get_password().map_err(|_| VAULT)
    }

    pub fn change(&self, action: Action) -> Result<Vec<Profile>> {
        let mut data = self.read()?;
        let sites = &mut data.sites;
        match action {
            Action::List => return Ok(data.sites),
            Action::Save {
                id,
                name,
                target,
                keep,
                password,
            } => {
                target.validate()?;
                let name = clean(&name)?;
                if sites.iter().any(|p| {
                    p.name.to_lowercase() == name.to_lowercase() && Some(&p.id) != id.as_ref()
                }) {
                    return Err(DUPLICATE);
                }
                let old = match id {
                    Some(id) => Some(
                        sites
                            .iter()
                            .find(|site| site.id == id)
                            .ok_or(MISSING)?
                            .clone(),
                    ),
                    None => None,
                };
                let same = old.as_ref().filter(|site| site.target == target);
                let reuse = keep && password.is_empty() && same.is_some_and(|p| p.kept);
                if keep && (!target.key.is_empty() || (password.is_empty() && !reuse)) {
                    return Err("Enter a password to save it.");
                }
                // Stage a new keyring entry before replacing the metadata. A failed disk write
                // must never associate a new secret with the old server.
                let replace_secret = keep && !reuse;
                let id = old
                    .as_ref()
                    .filter(|_| !replace_secret)
                    .map(|site| site.id.clone())
                    .unwrap_or_else(|| Uuid::new_v4().to_string());
                let site = Profile {
                    name,
                    target,
                    id: id.clone(),
                    kept: keep,
                    last: same.and_then(|site| site.last.clone()),
                    bookmarks: same.map(|site| site.bookmarks.clone()).unwrap_or_default(),
                };
                if let Some(old) = &old {
                    sites.retain(|site| site.id != old.id);
                }
                sites.push(site);
                sites.sort_by_key(|site| site.name.to_lowercase());
                if replace_secret {
                    keyring(&id)?.set_password(&password).map_err(|_| VAULT)?;
                }
                if let Err(error) = self.write(&data) {
                    if replace_secret {
                        let _ = forget(&id);
                    }
                    return Err(error);
                }
                if let Some(old) = old.filter(|p| p.kept && !reuse) {
                    forget(&old.id).map_err(|_| {
                        "Site saved, but the old keyring entry could not be removed."
                    })?;
                }
                return Ok(data.sites);
            }
            Action::Delete { id } => {
                let site = sites.iter().find(|site| site.id == id).ok_or(MISSING)?;
                if site.kept {
                    forget(&id)?;
                }
                sites.retain(|site| site.id != id);
            }
            Action::Remember { id, pair } => {
                let site = sites.iter_mut().find(|site| site.id == id).ok_or(MISSING)?;
                if site.last.as_ref() == Some(&pair) {
                    return Ok(data.sites);
                }
                site.last = Some(pair);
            }
            Action::Bookmark { id, name, pair } => {
                let site = sites.iter_mut().find(|site| site.id == id).ok_or(MISSING)?;
                let name = clean(&name)?;
                if let Some(pair) = pair {
                    if site.bookmarks.contains_key(&name) {
                        return Err(DUPLICATE);
                    }
                    site.bookmarks.insert(name, pair);
                } else {
                    site.bookmarks.remove(&name);
                }
            }
        }
        self.write(&data)?;
        Ok(data.sites)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_round_trip() {
        let root = tempfile::tempdir().unwrap();
        let store = Store::new(root.path().to_owned());
        let target = Target {
            host: "example.test".into(),
            port: 22,
            protocol: Protocol::Sftp,
            user: "demo".into(),
            key: String::new(),
        };
        let list = store
            .change(Action::Save {
                id: None,
                name: "Site".into(),
                target: target.clone(),
                keep: false,
                password: "not-stored".into(),
            })
            .unwrap();
        let id = list[0].id.clone();
        let pair = Pair {
            local: "/tmp".into(),
            remote: "/www".into(),
        };
        store
            .change(Action::Remember {
                id: id.clone(),
                pair: pair.clone(),
            })
            .unwrap();
        store
            .change(Action::Bookmark {
                id: id.clone(),
                name: "Work".into(),
                pair: Some(pair),
            })
            .unwrap();
        let saved = store.change(Action::List).unwrap();
        assert!(saved[0].last.as_ref() == saved[0].bookmarks.get("Work"));
        assert!(!fs::read_to_string(&store.path)
            .unwrap()
            .contains("not-stored"));
        let verify = |fingerprint: &str, kind: &str, approval: Option<&str>| {
            let key = HostKey {
                fingerprint: fingerprint.into(),
                kind: kind.into(),
            };
            store.verify(&target, &key, approval)
        };
        assert_eq!(verify("a", "rsa", None), Err("VERIFY a".into()));
        verify("a", "rsa", Some("VERIFY a")).unwrap();
        verify("a", "rsa", None).unwrap();
        let changed = Err("CHANGED a b".to_string());
        assert_eq!(verify("b", "rsa", None), changed);
        assert_eq!(verify("b", "rsa", Some("VERIFY b")), changed);
        verify("b", "ed25519", Some("CHANGED a b")).unwrap();
        assert!(store.known(&target).unwrap().unwrap().kind == "ed25519");
        assert_eq!(verify("a", "rsa", None), Err("CHANGED b a".into()));
        // The list of an older version has no types: the key is still trusted, and its type is noted.
        let text = fs::read_to_string(&store.path).unwrap();
        let mut list: serde_json::Value = serde_json::from_str(&text).unwrap();
        list.as_object_mut().unwrap().remove("kinds");
        fs::write(&store.path, list.to_string()).unwrap();
        assert!(store.known(&target).unwrap().unwrap().kind.is_empty());
        verify("b", "ed25519", None).unwrap();
        assert!(store.known(&target).unwrap().unwrap().kind == "ed25519");
        assert!(store.change(Action::Delete { id }).unwrap().is_empty());
    }
}

#[test]
#[ignore = "writes and removes a single randomly named test entry in the system keyring"]
fn keyring_round_trip() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::new(root.path().to_owned());
    let target = Target {
        host: "example.invalid".into(),
        port: 22,
        protocol: Protocol::Sftp,
        user: "demo".into(),
        key: String::new(),
    };
    let test_value = Uuid::new_v4().to_string();
    let list = store
        .change(Action::Save {
            id: None,
            name: "Temporary test".into(),
            target: target.clone(),
            keep: true,
            password: test_value.clone(),
        })
        .unwrap();
    let id = list[0].id.clone();
    let read = store.password(Some(&id), &target, String::new());
    let mut changed = target;
    changed.port += 1;
    let rejected = store.password(Some(&id), &changed, String::new()).is_err();
    let on_disk = fs::read_to_string(&store.path)
        .unwrap()
        .contains(&test_value);
    store.change(Action::Delete { id: id.clone() }).unwrap();
    assert!(matches!(
        keyring(&id).unwrap().get_password(),
        Err(keyring::Error::NoEntry)
    ));
    assert!(rejected && !on_disk && read.unwrap() == test_value);
}

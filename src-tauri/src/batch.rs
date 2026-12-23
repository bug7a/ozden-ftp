// Bismillah
//
// batch.rs — Ozden FTP v0.3.4
// Expand one folder or copy one file without moving the visible panes.
//
// Started Date: December 2026
// Webpage: https://bug7a.github.io/
//
// Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
// Licensed under the Apache License, Version 2.0
// SPDX-License-Identifier: Apache-2.0

use super::*;
use crate::Remote;
use icu_normalizer::ComposingNormalizerBorrowed;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Mutex,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: u64,
    pub parents: Vec<String>,
    pub name: String,
    pub save_as: Option<String>,
    pub upload: bool,
    pub directory: bool,
    pub policy: Policy,
    pub external: Option<PathBuf>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Policy {
    Ask,
    Replace,
    Newer,
    Skip,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum Outcome {
    Done {
        bytes: u64,
    },
    Folder {
        children: Vec<Entry>,
        skipped: usize,
    },
    Conflict {
        source: u64,
        destination: u64,
    },
    Skipped,
}

pub const CANCELED: &str = "Canceled";

// What another thread does to the running copy: it cancels it, or deletes its unfinished file when the app closes.
#[derive(Default)]
pub struct Stop {
    canceled: AtomicU64,
    unfinished: Mutex<Option<PathBuf>>,
}

impl Stop {
    pub fn cancel(&self, id: u64) {
        self.canceled.store(id, Ordering::Release);
    }
    pub fn check(&self, id: u64) -> Result<()> {
        if self.canceled.load(Ordering::Acquire) == id {
            Err(CANCELED)
        } else {
            Ok(())
        }
    }
    pub(super) fn watch(&self, temporary: &Path) {
        if let Ok(mut path) = self.unfinished.lock() {
            *path = Some(temporary.to_owned());
        }
    }
    // WHY: Tauri ends the process at once, so the NamedTempFile of a running or a kept download never deletes
    // itself. A finished download has its own name by then: there is nothing at this path any more.
    pub fn discard(&self) {
        if let Some(path) = self.unfinished.lock().ok().and_then(|mut path| path.take()) {
            let _ = fs::remove_file(path);
        }
    }
}

pub struct Flow<'a> {
    pub job: &'a Job,
    pub stop: &'a Stop,
    pub progress: &'a mut dyn FnMut(u64, u64),
    pub saved: &'a mut Option<Partial>,
    pub server: &'a str,
}

impl Flow<'_> {
    pub fn check(&self) -> Result<()> {
        self.stop.check(self.job.id)
    }

    pub fn copy(
        &mut self,
        mut source: impl Read,
        mut destination: impl Write,
        offset: u64,
        mut digest: Option<&mut Sha256>,
    ) -> Result<u64> {
        let upload = self.job.upload;
        let mut buffer = vec![0; 128 * 1024];
        let mut sent = offset;
        let mut last = Instant::now();
        if offset > 0 {
            (self.progress)(offset, offset);
        }
        loop {
            self.check()?;
            let count = source
                .read(&mut buffer)
                .map_err(|_| if upload { LOCAL } else { NETWORK })?;
            if count == 0 {
                break;
            }
            destination.write_all(&buffer[..count]).map_err(|_| {
                if upload {
                    NETWORK
                } else {
                    LOCAL
                }
            })?;
            if let Some(hash) = &mut digest {
                hash.update(&buffer[..count]);
            }
            sent += count as u64;
            if last.elapsed() >= Duration::from_millis(120) {
                (self.progress)(sent, offset);
                last = Instant::now();
            }
        }
        destination
            .flush()
            .map_err(|_| if upload { NETWORK } else { LOCAL })?;
        (self.progress)(sent, offset);
        self.check()?;
        Ok(sent)
    }
}

fn directory(parent: &Path, name: &str) -> Result<PathBuf> {
    let child = parent.join(leaf(name)?);
    if !child.symlink_metadata().map_err(|_| LOCAL)?.is_dir() {
        return Err(LOCAL);
    }
    Ok(child)
}

// One entry for each path. None: a link or a name that is not supported, skipped as in the lists.
pub fn dropped(paths: &[PathBuf]) -> Vec<Option<Entry>> {
    let entry = |path: &PathBuf| {
        let name = leaf(path.file_name()?.to_str()?).ok()?;
        let meta = path.symlink_metadata().ok()?;
        if !path.is_absolute() || !(meta.is_file() || meta.is_dir()) {
            return None;
        }
        Some(Entry {
            name: name.into(),
            directory: meta.is_dir(),
            size: meta.len(),
            modified: meta.modified().map(seconds).unwrap_or_default(),
            mode: None,
        })
    };
    paths.iter().map(entry).collect()
}

fn find<'a>(listing: &'a Listing, name: &str) -> Option<&'a Entry> {
    listing.entries.iter().find(|e| e.name == name)
}

// An app of the Mac saves "ü" as two letters ("u" and its mark). It looks the same, but for the disk of a server it
// is another name: the file there is not replaced, and a link typed on a page does not find the new one.
pub(super) fn composed(name: &str) -> String {
    const NFC: ComposingNormalizerBorrowed = ComposingNormalizerBorrowed::new_nfc();
    NFC.normalize(name).into_owned()
}

// The name an upload takes: the composed one, or the spelling the server already has for it.
pub(super) fn server_name(here: &Listing, name: &str) -> String {
    let usual = composed(name);
    if usual.is_ascii() || find(here, &usual).is_some() {
        return usual;
    }
    here.entries
        .iter()
        .find(|entry| composed(&entry.name) == usual)
        .map_or(usual, |entry| entry.name.clone())
}

impl Remote {
    // The folder of a file deep in the tree is entered at once, with one listing. WHY: every folder on the way costs a
    // few answers of the server, and that for each file (SFTP, five folders down, 62 ms away: 2.6 s for a file, now
    // 0.75 s).
    fn enter(&mut self, root: &str, parents: &[String]) -> Result<Listing> {
        let mut path = root.trim_end_matches('/').to_owned();
        for part in parents {
            path.push('/');
            path.push_str(leaf(part)?);
        }
        match self {
            Remote::Ftp(client) => {
                client.cwd(&path).map_err(server_error)?;
                super::entries(client)
            }
            Remote::Sftp(client) => client.enter(&path),
        }
    }

    fn folder(&mut self) -> Result<String> {
        match self {
            Remote::Ftp(client) => client.pwd().map_err(server_error),
            Remote::Sftp(client) => client.folder(),
        }
    }

    fn restore(&mut self, root: &str) -> Result<()> {
        let client = match self {
            Remote::Ftp(client) => client,
            Remote::Sftp(client) => {
                client.return_to(root);
                return Ok(());
            }
        };
        client.cwd(root).map_err(|_| NETWORK)?;
        if client.pwd().map_err(|_| NETWORK)? != root {
            return Err(NETWORK);
        }
        Ok(())
    }
}

impl Job {
    // Down the folders of the job, one listing for each: the names of the server are compared, not only tried.
    fn walk(&self, remote: &mut Remote, mut here: Listing, flow: &mut Flow<'_>) -> Result<Listing> {
        for part in &self.parents {
            flow.check()?;
            let part = self.remote_part(&here, leaf(part)?);
            if !find(&here, &part).is_some_and(|e| e.directory) {
                return Err(REMOTE);
            }
            here = remote.browse(&part)?;
        }
        Ok(here)
    }

    // A download reads the exact name of the server.
    fn remote_part(&self, here: &Listing, name: &str) -> String {
        if self.upload {
            server_name(here, name)
        } else {
            name.to_owned()
        }
    }

    fn folder(&self, local: &Path, remote: &mut Remote, here: Listing) -> Result<Outcome> {
        let name = leaf(&self.name)?;
        let nested = if self.upload {
            let children = super::local(&directory(local, name)?)?;
            let name = server_name(&here, name);
            match find(&here, &name) {
                Some(item) if !item.directory => return Err(EXISTS),
                Some(_) => (),
                None => match remote {
                    Remote::Ftp(client) => make_folder(client, &here, name)?,
                    Remote::Sftp(client) => client.make_folder(name)?,
                },
            }
            children
        } else {
            if !find(&here, name).is_some_and(|e| e.directory) {
                return Err(REMOTE);
            }
            let children = remote.browse(name)?;
            let target = local.join(name);
            match fs::create_dir(&target) {
                Ok(()) => (),
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {
                    directory(local, name)?;
                }
                Err(_) => return Err(LOCAL),
            }
            children
        };
        Ok(Outcome::Folder {
            children: nested.entries,
            skipped: nested.skipped,
        })
    }

    fn local_parent(&self, current: &Path) -> Result<PathBuf> {
        let mut local = current.to_owned();
        if let Some(path) = &self.external {
            let root = self.parents.first().unwrap_or(&self.name);
            if !self.upload
                || !path.is_absolute()
                || path.file_name().and_then(|n| n.to_str()) != Some(root)
            {
                return Err(INVALID);
            }
            local = path
                .parent()
                .ok_or(LOCAL)?
                .canonicalize()
                .map_err(|_| LOCAL)?;
        }
        for part in &self.parents {
            local = directory(&local, part)?;
        }
        Ok(local)
    }

    // `here` is the listing of `root`; None: the deepest folder is entered at once.
    fn perform(
        &self,
        local: &Path,
        remote: &mut Remote,
        root: &str,
        here: Option<Listing>,
        flow: &mut Flow<'_>,
    ) -> Result<Outcome> {
        flow.check()?;
        let mut here = match here {
            Some(here) => here,
            None if self.upload && !self.parents.iter().all(|part| part.is_ascii()) => {
                let usual: Vec<_> = self.parents.iter().map(|part| composed(part)).collect();
                match remote.enter(root, &usual) {
                    // The server may hold a folder under the other spelling: look for it in the listings.
                    Err(REMOTE) => {
                        let here = remote.browse(root)?;
                        self.walk(remote, here, flow)?
                    }
                    result => result?,
                }
            }
            None => remote.enter(root, &self.parents)?,
        };
        flow.check()?;
        if self.directory {
            return self.folder(local, remote, here);
        }

        let name = leaf(&self.name)?;
        let target = leaf(self.save_as.as_deref().unwrap_or(name))?;
        let remote_name = &self.remote_part(&here, if self.upload { target } else { name });
        let local_name = if self.upload { name } else { target };
        let local_file = local.join(local_name);
        let metadata = match local_file.symlink_metadata() {
            Ok(meta) if meta.is_file() => Some(meta),
            Ok(_) => return Err(EXISTS),
            Err(err) if err.kind() == io::ErrorKind::NotFound => None,
            Err(_) => return Err(LOCAL),
        };
        if self.upload {
            here.entries.extend(match &mut *remote {
                Remote::Ftp(client) => unlisted(client, &here, remote_name)?,
                Remote::Sftp(client) => client.unlisted(&here, remote_name)?,
            });
        }
        let server_file = find(&here, remote_name);
        if server_file.is_some_and(|entry| entry.directory) {
            return Err(EXISTS);
        }
        let local_time = metadata.map(|meta| meta.modified().map(seconds).unwrap_or_default());
        // A LIST timestamp can be rounded down to the minute or even the day.
        // Unknown precision must disable automatic replacement in either direction.
        let remote_time = match (&mut *remote, server_file) {
            (Remote::Ftp(client), Some(_))
                if local_time.is_some() && matches!(self.policy, Policy::Ask | Policy::Newer) =>
            {
                Some(match client.mdtm(remote_name) {
                    Ok(date) => jiff::tz::Offset::UTC
                        .to_timestamp(date)
                        .ok()
                        .and_then(|stamp| u64::try_from(stamp.as_second()).ok())
                        .unwrap_or(0),
                    Err(FtpError::BadResponse) => 0,
                    Err(err) => match server_error(err) {
                        REMOTE => 0,
                        other => return Err(other),
                    },
                })
            }
            (_, entry) => entry.map(|entry| entry.modified),
        };
        let (source, destination) = if self.upload {
            (local_time.ok_or(LOCAL)?, remote_time)
        } else {
            (remote_time.ok_or(REMOTE)?, local_time)
        };
        if let Some(destination) = destination {
            match self.policy {
                Policy::Skip => return Ok(Outcome::Skipped),
                Policy::Ask => {
                    return Ok(Outcome::Conflict {
                        source,
                        destination,
                    })
                }
                Policy::Newer if destination == 0 || source == 0 => {
                    return Err("Cannot compare modification dates.")
                }
                Policy::Newer if source <= destination => return Ok(Outcome::Skipped),
                _ => (),
            }
        }
        let replace = destination.is_some();
        let bytes = match remote {
            Remote::Ftp(client) => {
                transfer(client, &local_file, remote_name, replace, &here, flow)?
            }
            Remote::Sftp(client) => client.transfer(&local_file, remote_name, replace, flow)?,
        };
        Ok(Outcome::Done { bytes })
    }

    pub fn run(&self, current: &Path, remote: &mut Remote, flow: &mut Flow<'_>) -> Result<Outcome> {
        flow.check()?;
        if self.parents.len() > 128 {
            return Err("Folder tree is too deep.");
        }
        let local = self.local_parent(current)?;
        let (root, here) = if self.parents.is_empty() {
            let here = remote.browse("")?;
            (here.path.clone(), Some(here))
        } else {
            (remote.folder()?, None)
        };
        let moves = !self.parents.is_empty() || (self.directory && !self.upload);
        if moves && (!root.starts_with('/') || !valid(&root)) {
            return Err(REMOTE);
        }
        let result = self.perform(&local, remote, &root, here, flow);
        // An error inside a subtree must not redirect the next action to that subtree.
        if moves && !matches!(result, Err(NETWORK)) {
            remote.restore(&root)?;
        }
        result
    }
}

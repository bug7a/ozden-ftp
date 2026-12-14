// Bismillah
//
// batch.rs — Ozden Transfer v0.3.1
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
use std::sync::atomic::{AtomicU64, Ordering};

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

#[derive(Default)]
pub struct Stop(AtomicU64);

impl Stop {
    pub fn cancel(&self, id: u64) {
        self.0.store(id, Ordering::Release);
    }
    pub fn check(&self, id: u64) -> Result<()> {
        if self.0.load(Ordering::Acquire) == id {
            Err(CANCELED)
        } else {
            Ok(())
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

pub fn dropped(paths: Vec<PathBuf>) -> Result<Vec<Entry>> {
    paths
        .into_iter()
        .map(|path| {
            if !path.is_absolute() {
                return Err(INVALID);
            }
            let name = leaf(path.file_name().and_then(|n| n.to_str()).ok_or(INVALID)?)?;
            let meta = path.symlink_metadata().map_err(|_| LOCAL)?;
            if !meta.is_file() && !meta.is_dir() {
                return Err(INVALID);
            }
            Ok(Entry {
                name: name.into(),
                directory: meta.is_dir(),
                size: meta.len(),
                modified: meta.modified().map(seconds).unwrap_or_default(),
                mode: None,
            })
        })
        .collect()
}

fn find<'a>(listing: &'a Listing, name: &str) -> Option<&'a Entry> {
    listing.entries.iter().find(|e| e.name == name)
}

impl Remote {
    // A file deep in a folder on FTP: one CWD and one listing, not a listing of every
    // folder on the way (each one is a data connection and a few commands).
    fn enter(&mut self, root: &str, parents: &[String]) -> Result<Listing> {
        let Remote::Ftp(client) = self else {
            return Err(REMOTE);
        };
        let mut path = root.trim_end_matches('/').to_owned();
        for part in parents {
            path.push('/');
            path.push_str(leaf(part)?);
        }
        client.cwd(&path).map_err(server_error)?;
        super::entries(client)
    }

    fn restore(&mut self, root: &str) -> Result<()> {
        let path = match self {
            Remote::Ftp(client) => {
                client.cwd(root).map_err(|_| NETWORK)?;
                client.pwd().map_err(|_| NETWORK)?
            }
            Remote::Sftp(_) => self.browse(root).map_err(|_| NETWORK)?.path,
        };
        if path != root {
            return Err(NETWORK);
        }
        Ok(())
    }
}

impl Job {
    fn folder(&self, local: &Path, remote: &mut Remote, here: Listing) -> Result<Outcome> {
        let name = leaf(&self.name)?;
        let nested = if self.upload {
            let children = super::local(&directory(local, name)?)?;
            match find(&here, name) {
                Some(item) if !item.directory => return Err(EXISTS),
                Some(_) => (),
                None => {
                    let create = Edit::Create { name: name.into() };
                    match remote {
                        Remote::Ftp(client) => edit_remote(client, create)?,
                        Remote::Sftp(client) => client.edit(create)?,
                    }
                }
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

    // `here` is the listing of `root`; None: FTP enters the deepest folder at once.
    fn perform(
        &self,
        local: &Path,
        remote: &mut Remote,
        root: &str,
        here: Option<Listing>,
        flow: &mut Flow<'_>,
    ) -> Result<Outcome> {
        flow.check()?;
        let here = match here {
            Some(mut here) => {
                for part in &self.parents {
                    flow.check()?;
                    if !find(&here, leaf(part)?).is_some_and(|e| e.directory) {
                        return Err(REMOTE);
                    }
                    here = remote.browse(part)?;
                }
                here
            }
            None => remote.enter(root, &self.parents)?,
        };
        flow.check()?;
        if self.directory {
            return self.folder(local, remote, here);
        }

        let name = leaf(&self.name)?;
        let target = leaf(self.save_as.as_deref().unwrap_or(name))?;
        let (local_name, remote_name) = if self.upload {
            (name, target)
        } else {
            (target, name)
        };
        let local_file = local.join(local_name);
        let metadata = match local_file.symlink_metadata() {
            Ok(meta) if meta.is_file() => Some(meta),
            Ok(_) => return Err(EXISTS),
            Err(err) if err.kind() == io::ErrorKind::NotFound => None,
            Err(_) => return Err(LOCAL),
        };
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
        let (root, here) = match remote {
            Remote::Ftp(client) if !self.parents.is_empty() => {
                (client.pwd().map_err(server_error)?, None)
            }
            _ => {
                let here = remote.browse("")?;
                (here.path.clone(), Some(here))
            }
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

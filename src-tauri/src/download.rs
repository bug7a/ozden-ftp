// Bismillah
//
// download.rs — Ozden FTP v0.3.4
// Validate an interrupted download before asking for the remaining bytes.
//
// Started Date: December 2026
// Webpage: https://bug7a.github.io/
//
// Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
// Licensed under the Apache License, Version 2.0
// SPDX-License-Identifier: Apache-2.0

use super::*;
use std::io::Seek;

const MIN_PARTIAL: u64 = 64 * 1024;
pub(super) const CHANGED: &str = "Source changed. Retry from the beginning.";

#[derive(PartialEq, Eq)]
struct Identity {
    server: String,
    source: String,
    target: PathBuf,
    size: Option<u64>,
    modified: Option<String>,
}

pub struct Partial {
    identity: Identity,
    file: NamedTempFile,
    hash: Sha256,
    position: u64,
}

// A temporary file is private (600). 666 under the umask gives the usual mode of a
// new file (644), so a local web server or another account can read the download.
fn new_file(folder: &Path) -> io::Result<NamedTempFile> {
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o666));
    builder.tempfile_in(folder)
}

impl Partial {
    pub(super) fn open(
        flow: &mut Flow<'_>,
        path: &Path,
        source: String,
        size: Option<u64>,
        modified: Option<String>,
    ) -> Result<Self> {
        let identity = Identity {
            server: flow.server.into(),
            source,
            target: path.to_owned(),
            size,
            modified,
        };
        if let Some(mut saved) = flow.saved.take() {
            if saved.identity == identity && saved.verify(flow)? {
                return Ok(saved);
            }
        }
        let file = new_file(path.parent().ok_or(LOCAL)?).map_err(|_| LOCAL)?;
        flow.stop.watch(file.path());
        Ok(Self {
            identity,
            file,
            hash: Sha256::new(),
            position: 0,
        })
    }

    fn verify(&mut self, flow: &Flow<'_>) -> Result<bool> {
        if self.position <= MIN_PARTIAL
            || !self.identity.size.is_some_and(|size| size > self.position)
            || self.identity.modified.is_none()
        {
            return Ok(false);
        }
        self.file.rewind().map_err(|_| LOCAL)?;
        let mut hash = Sha256::new();
        let mut buffer = [0; 32768];
        loop {
            flow.check()?;
            let count = self.file.read(&mut buffer).map_err(|_| LOCAL)?;
            if count == 0 {
                break;
            }
            hash.update(&buffer[..count]);
        }
        Ok(hash.finalize() == self.hash.clone().finalize())
    }

    // File size and mtime can both survive a remote edit. Compare the entire
    // prefix on the same stream which will supply the rest of the file.
    pub(super) fn receive(mut self, mut data: impl Read, flow: &mut Flow<'_>) -> Result<Self> {
        if self.position > 0 {
            self.file.rewind().map_err(|_| LOCAL)?;
            let mut remaining = self.position;
            let mut last = Instant::now();
            let mut local = vec![0; 65536];
            let mut remote = vec![0; local.len()];
            while remaining > 0 {
                flow.check()?;
                let n = remaining.min(local.len() as u64) as usize;
                self.file.read_exact(&mut local[..n]).map_err(|_| LOCAL)?;
                data.read_exact(&mut remote[..n]).map_err(|_| NETWORK)?;
                if remote[..n] != local[..n] {
                    return Err(CHANGED);
                }
                remaining -= n as u64;
                if last.elapsed() >= Duration::from_millis(120) {
                    (flow.progress)(self.position - remaining, 0);
                    last = Instant::now();
                }
            }
        }
        let result = flow.copy(data, &mut self.file, self.position, Some(&mut self.hash));
        self.position = self.file.stream_position().map_err(|_| LOCAL)?;
        if (result.is_ok() || matches!(result, Err(NETWORK)))
            && self.identity.modified.is_some()
            && self
                .identity
                .size
                .is_some_and(|size| self.position > MIN_PARTIAL && self.position < size)
        {
            *flow.saved = Some(self);
            return Err(NETWORK);
        }
        result?;
        Ok(self)
    }

    pub(super) fn size(&self) -> u64 {
        self.position
    }

    pub(super) fn finish(self, replace: bool, flow: &Flow<'_>) -> Result<u64> {
        flow.check()?;
        finish_download(
            self.file,
            &self.identity.target,
            replace,
            self.position,
            self.identity.size,
        )
    }
}

#[cfg(test)]
impl Partial {
    pub(super) fn test_path(&self) -> &Path {
        self.file.path()
    }
}

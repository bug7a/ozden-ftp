// Bismillah
//
// checks.rs — Ozden FTP v0.3.1
// Local checks and an opt-in loopback round trip.
//
// Started Date: December 2026
// Webpage: https://bug7a.github.io/
//
// Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
// Licensed under the Apache License, Version 2.0
// SPDX-License-Identifier: Apache-2.0

use super::*;

#[test]
fn local_files() {
    let root = tempfile::tempdir().unwrap();
    for bad in ["", "..", ".", "a/b", "a\\b", "x\r\n", "C:test", "/tmp"] {
        assert!(leaf(bad).is_err());
    }
    let path = root.path();
    edit_local(path, Edit::Create { name: "one".into() }).unwrap();
    edit_local(
        path,
        Edit::Rename {
            name: "one".into(),
            to: "two".into(),
        },
    )
    .unwrap();
    let child = open_local(path, "two").unwrap();
    fs::write(path.join("two/file"), b"keep").unwrap();
    assert!(edit_local(
        path,
        Edit::Delete {
            name: "two".into(),
            directory: true
        }
    )
    .is_err());
    assert_eq!(
        open_local(&local_path(&child), "..").unwrap().entries.len(),
        1
    );
}

#[test]
#[ignore = "checks/server.py supplies the ephemeral loopback server"]
fn round_trip() {
    let port = std::env::var("OZDEN_TEST_PORT").unwrap().parse().unwrap();
    let certificate = std::env::var("OZDEN_TEST_CERT").ok();
    let login = || Login {
        host: "localhost".into(),
        port,
        user: "test".into(),
        password: "loopback".into(),
        tls: certificate.is_some(),
    };
    let mut builder = TlsConnector::builder();
    if let Some(path) = &certificate {
        assert!(
            login().open().is_err(),
            "untrusted certificate was accepted"
        );
        builder.add_root_certificate(
            native_tls::Certificate::from_pem(&fs::read(path).unwrap()).unwrap(),
        );
    }
    let client = login().connect(builder).unwrap();
    let mut remote = crate::Remote::Ftp(Box::new(client));
    check_dates(&mut remote);
    exercise(&mut remote);
}

#[test]
#[ignore = "checks/sftp.py supplies the ephemeral loopback server"]
fn ssh_transfer() {
    use super::sftp::Ssh;
    use crate::sites::{Protocol, Store, Target};
    let root = tempfile::tempdir().unwrap();
    let store = Store::new(root.path().into());
    let mut target = Target {
        host: "127.0.0.1".into(),
        port: std::env::var("OZDEN_TEST_PORT").unwrap().parse().unwrap(),
        protocol: Protocol::Sftp,
        key: String::new(),
        user: "test".into(),
    };
    let hash = std::env::var("OZDEN_TEST_HASH").unwrap();
    let first = Ssh::open(&store, &target, None, "loopback".into(), None);
    assert_eq!(first.err().unwrap(), format!("VERIFY {hash}"));
    let server = Ssh::open(&store, &target, None, "loopback".into(), Some(&hash)).unwrap();
    let mut server = crate::Remote::Sftp(server);
    if let crate::Remote::Sftp(s) = &server {
        s.edit(Edit::Create {
            name: "transfer".into(),
        })
        .unwrap();
    }
    server.browse("transfer").unwrap();
    let name = "örnek.bin";
    let bytes = vec![9u8; 262_144];
    let source = root.path();
    let destination = source.join("download");
    fs::create_dir(&destination).unwrap();
    fs::write(source.join(name), &bytes).unwrap();
    let job = task(name, true);
    assert!(matches!(
        run(&mut server, source, &job),
        Ok(Outcome::Done { .. })
    ));
    assert!(matches!(
        run(&mut server, source, &job),
        Ok(Outcome::Conflict { .. })
    ));
    drop(server);
    target.key = std::env::var("OZDEN_TEST_KEY").unwrap();
    let mut server = Ssh::open(&store, &target, None, "test-phrase".into(), None).unwrap();
    assert_eq!(server.browse("/transfer").unwrap().entries[0].name, name);
    let mut connected = crate::Remote::Sftp(server);
    run(&mut connected, &destination, &task(name, false)).unwrap();
    let crate::Remote::Sftp(mut server) = connected else {
        unreachable!()
    };
    assert_eq!(fs::read(destination.join(name)).unwrap(), bytes);
    server
        .edit(Edit::Rename {
            name: name.into(),
            to: "done.bin".into(),
        })
        .unwrap();
    server
        .edit(Edit::Delete {
            name: "done.bin".into(),
            directory: false,
        })
        .unwrap();
    server.browse("..").unwrap();
    server
        .edit(Edit::Delete {
            name: "transfer".into(),
            directory: true,
        })
        .unwrap();
    exercise(&mut crate::Remote::Sftp(server));
}

use crate::Remote;
use batch::{Job, Outcome, Policy, Stop};

fn task(name: &str, upload: bool) -> Job {
    Job {
        id: 7,
        parents: vec![],
        name: name.into(),
        save_as: None,
        upload,
        directory: false,
        policy: Policy::Ask,
        external: None,
    }
}

fn run(remote: &mut Remote, local: &Path, job: &Job) -> Result<Outcome> {
    let mut count = 0;
    let result = job.run(
        local,
        remote,
        &mut Flow {
            job,
            stop: &Stop::default(),
            progress: &mut |done, _| count = done,
            saved: &mut None,
            server: "loopback",
        },
    );
    if let Ok(Outcome::Done { bytes }) = &result {
        assert_eq!(count, *bytes);
    }
    result
}

fn check_dates(remote: &mut Remote) {
    let dir = tempfile::tempdir().unwrap();
    let local = dir.path();
    let stamp: u64 = std::env::var("OZDEN_TEST_STAMP").unwrap().parse().unwrap();
    let set_time = |name: &str, seconds: u64| {
        let path = local.join(name);
        fs::write(&path, b"latest local").unwrap();
        File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(seconds))
            .unwrap();
    };
    let name = "timeline.txt";
    let mut job = task(name, true);
    set_time(name, stamp - 45);
    assert!(
        matches!(run(remote,local,&job),Ok(Outcome::Conflict{destination,..}) if destination==stamp)
    );
    job.policy = Policy::Newer;
    for t in [stamp - 45, stamp] {
        set_time(name, t);
        assert!(matches!(run(remote, local, &job), Ok(Outcome::Skipped)));
    }
    job.upload = false;
    for t in [stamp, stamp + 1] {
        set_time(name, t);
        assert!(matches!(run(remote, local, &job), Ok(Outcome::Skipped)));
    }
    set_time(name, stamp - 45);
    assert!(matches!(run(remote, local, &job), Ok(Outcome::Done { .. })));
    assert_eq!(fs::read(local.join(name)).unwrap(), b"newer remote");
    set_time(name, stamp + 1);
    job.upload = true;
    assert!(matches!(run(remote, local, &job), Ok(Outcome::Done { .. })));
    for upload in [true, false] {
        let mut missing = task("unknown.txt", upload);
        set_time(&missing.name, stamp + 1);
        assert!(matches!(
            run(remote, local, &missing),
            Ok(Outcome::Conflict { source: 0, .. } | Outcome::Conflict { destination: 0, .. })
        ));
        missing.policy = Policy::Newer;
        assert!(matches!(
            run(remote, local, &missing),
            Err("Cannot compare modification dates.")
        ));
        assert_eq!(
            fs::read(local.join(&missing.name)).unwrap(),
            b"latest local"
        );
    }
}

fn exercise(remote: &mut Remote) {
    let root = tempfile::tempdir().unwrap();
    let local = root.path();
    let name = "Örnek dosya.bin";
    let bytes: Vec<u8> = (0..=255).cycle().take(600_001).collect();
    let original = remote.browse("").unwrap().path;
    fs::create_dir_all(local.join("site/empty")).unwrap();
    fs::write(local.join("site").join(name), &bytes).unwrap();
    let mut folder = task("site", true);
    folder.directory = true;
    assert!(
        matches!(run(remote,local,&folder),Ok(Outcome::Folder{children,..}) if children.len()==2)
    );
    let mut empty = task("empty", true);
    empty.parents.push("site".into());
    empty.directory = true;
    run(remote, local, &empty).unwrap();
    let mut file = task(name, true);
    file.parents = empty.parents.clone();
    assert!(matches!(
        run(remote, local, &file),
        Ok(Outcome::Done { bytes: 600_001 })
    ));
    assert!(matches!(
        run(remote, local, &file),
        Ok(Outcome::Conflict { .. })
    ));
    file.policy = Policy::Skip;
    assert!(matches!(run(remote, local, &file), Ok(Outcome::Skipped)));
    file.policy = Policy::Replace;
    let stop = Stop::default();
    let cancel = file.run(
        local,
        remote,
        &mut Flow {
            job: &file,
            stop: &stop,
            progress: &mut |_, _| stop.cancel(file.id),
            saved: &mut None,
            server: "loopback",
        },
    );
    assert!(matches!(cancel, Err(CANCELED)));
    assert_eq!(remote.browse("").unwrap().path, original);
    let download = local.join("download");
    fs::create_dir(&download).unwrap();
    folder.upload = false;
    empty.upload = false;
    file.upload = false;
    file.policy = Policy::Ask;
    assert!(
        matches!(run(remote,&download,&folder),Ok(Outcome::Folder{children,..}) if children.len()==2)
    );
    run(remote, &download, &empty).unwrap();
    assert!(download.join("site/empty").is_dir());
    // Seed a truncated stream, then fetch the rest over the actual protocol.
    let target = download.join("site").join(name);
    let listing = remote.browse("site").unwrap();
    let stamp = match remote {
        Remote::Ftp(client) => client.mdtm(name).unwrap().to_string(),
        Remote::Sftp(_) => listing
            .entries
            .iter()
            .find(|e| e.name == name)
            .unwrap()
            .modified
            .to_string(),
    };
    remote.browse(&original).unwrap();
    // Preserve an existing destination when the prefix differs, even if
    // timestamps and the final 64 KiB of the partial copy match.
    file.policy = Policy::Replace;
    fs::write(&target, b"keep").unwrap();
    for changed in [true, false] {
        let mut saved = None;
        let mut resumed = 0;
        let mut flow = Flow {
            job: &file,
            stop: &Stop::default(),
            server: "loopback",
            saved: &mut saved,
            progress: &mut |_, offset| resumed = offset,
        };
        let partial = Partial::open(
            &mut flow,
            &target,
            format!("{}/{name}", listing.path),
            Some(bytes.len() as u64),
            Some(stamp.clone()),
        )
        .unwrap();
        let mut prefix = bytes[..200_000].to_vec();
        if changed {
            prefix[0] = 255;
        }
        assert!(matches!(
            partial.receive(&prefix[..], &mut flow),
            Err(NETWORK)
        ));
        let result = file.run(&download, remote, &mut flow);
        if changed {
            assert!(matches!(result, Err(download::CHANGED)));
            assert_eq!(fs::read(&target).unwrap(), b"keep");
        } else {
            assert!(matches!(result, Ok(Outcome::Done { bytes: 600_001 })));
            assert_eq!(resumed, 200_000);
        }
    }
    // Cancel at EOF and then immediately after validating a partial transfer.
    assert_eq!(fs::read(&target).unwrap(), bytes);
    fs::write(&target, b"keep").unwrap();
    for partial_size in [0, 200_000] {
        let stop = Stop::default();
        let mut flow = Flow {
            job: &file,
            stop: &stop,
            server: "loopback",
            saved: &mut None,
            progress: &mut |done, offset| {
                if done == bytes.len() as u64 || offset > 0 {
                    stop.cancel(file.id);
                }
            },
        };
        if partial_size > 0 {
            let partial = Partial::open(
                &mut flow,
                &target,
                format!("{}/{name}", listing.path),
                Some(bytes.len() as u64),
                Some(stamp.clone()),
            )
            .unwrap();
            assert!(matches!(
                partial.receive(&bytes[..partial_size], &mut flow),
                Err(NETWORK)
            ));
        }
        assert!(matches!(
            file.run(&download, remote, &mut flow),
            Err(CANCELED)
        ));
        assert_eq!(remote.browse("").unwrap().path, original);
        assert_eq!(fs::read(&target).unwrap(), b"keep");
    }
    run(remote, &download, &file).unwrap();
    file.policy = Policy::Ask;
    assert_eq!(fs::read(&target).unwrap(), bytes);
    assert!(matches!(
        run(remote, &download, &file),
        Ok(Outcome::Conflict { .. })
    ));
    file.save_as = Some("other.bin".into());
    run(remote, &download, &file).unwrap();
    assert_eq!(fs::read(download.join("site/other.bin")).unwrap(), bytes);
    file.save_as = None;
    fs::write(&target, b"old").unwrap();
    file.policy = Policy::Newer;
    let output = File::options().write(true).open(&target).unwrap();
    output
        .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(60))
        .unwrap();
    assert!(matches!(
        run(remote, &download, &file),
        Ok(Outcome::Done { .. })
    ));
    let output = File::options().write(true).open(&target).unwrap();
    output
        .set_modified(SystemTime::now() + Duration::from_secs(86400))
        .unwrap();
    assert!(matches!(
        run(remote, &download, &file),
        Ok(Outcome::Skipped)
    ));
    assert_eq!(fs::read(&target).unwrap(), bytes);
    let old = fs::read(&target).unwrap();
    file.name = "missing.bin".into();
    file.save_as = Some(name.into());
    file.policy = Policy::Replace;
    assert!(run(remote, &download, &file).is_err());
    assert_eq!(fs::read(&target).unwrap(), old);
    file.name = name.into();
    file.save_as = None;
    file.upload = true;
    fs::write(local.join("site").join(name), b"changed").unwrap();
    run(remote, local, &file).unwrap();
    file.upload = false;
    run(remote, &download, &file).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"changed");
    if matches!(remote, Remote::Sftp(_)) {
        let mut keep = task("keep.bin", true);
        keep.parents = file.parents.clone();
        let path = local.join("site/keep.bin");
        fs::write(&path, b"original").unwrap();
        run(remote, local, &keep).unwrap();
        fs::write(&path, b"refused").unwrap();
        keep.policy = Policy::Replace;
        assert!(matches!(
            run(remote, local, &keep),
            Err("This server could not replace the file safely. Retry with Save as.")
        ));
    }
    file.parents = vec!["..".into()];
    assert!(run(remote, &download, &file).is_err());
    assert_eq!(remote.browse("").unwrap().path, original);
}

#[test]
fn interrupted_download() {
    let root = tempfile::tempdir().unwrap();
    let job = task("test", false);
    let path = root.path().join("test");
    let stop = Stop::default();
    let mut saved = None;
    let mut flow = Flow {
        job: &job,
        stop: &stop,
        progress: &mut |_, _| {},
        saved: &mut saved,
        server: "loopback",
    };
    let bytes = vec![57u8; 400_000];
    for mode in ["changed", "boundary", "corrupt", "resume"] {
        let _ = flow.saved.take();
        let open = |flow: &mut Flow<'_>| {
            Partial::open(
                flow,
                &path,
                "/source".into(),
                Some(400_000),
                Some("date".into()),
            )
            .unwrap()
        };
        let partial = open(&mut flow);
        assert!(matches!(
            partial.receive(&bytes[..200_000], &mut flow),
            Err(NETWORK)
        ));
        assert!(flow.saved.is_some());
        if mode == "corrupt" {
            fs::write(flow.saved.as_ref().unwrap().test_path(), b"bad").unwrap();
            assert_eq!(open(&mut flow).test_path().metadata().unwrap().len(), 0);
            continue;
        }
        let resumed = open(&mut flow);
        let mut stream = bytes.clone();
        if mode == "changed" || mode == "boundary" {
            stream[if mode == "changed" { 0 } else { 199_999 }] = 0;
            assert!(matches!(
                resumed.receive(&stream[..], &mut flow),
                Err(download::CHANGED)
            ));
            assert!(!path.exists());
        } else {
            let received = resumed.receive(&stream[..], &mut flow).unwrap();
            received.finish(false, &flow).unwrap();
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
    }
}

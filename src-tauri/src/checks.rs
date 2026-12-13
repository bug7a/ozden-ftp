// Bismillah
//
// checks.rs — Ozden FTP v0.1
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
    let mut client = login().connect(builder).unwrap();
    let root = tempfile::tempdir().unwrap();
    let path = root.path();
    let name = "Örnek dosya.bin";
    edit_remote(
        &mut client,
        Edit::Create {
            name: "upload".into(),
        },
    )
    .unwrap();
    assert!(remote(&mut client, "upload").unwrap().entries.is_empty());
    let bytes: Vec<u8> = (0..=255).cycle().take(600_001).collect();
    fs::write(path.join(name), &bytes).unwrap();
    let mut done = 0;
    transfer(&mut client, path, name, true, false, |value| done = value).unwrap();
    assert_eq!(done, bytes.len() as u64);
    assert_eq!(remote(&mut client, "").unwrap().entries[0].name, name);
    assert_eq!(
        transfer(&mut client, path, name, true, false, |_| {}),
        Err(CONFLICT)
    );
    assert_eq!(
        transfer(&mut client, path, name, false, false, |_| {}),
        Err(CONFLICT)
    );
    fs::write(path.join(name), b"old").unwrap();
    transfer(&mut client, path, name, false, true, |_| {}).unwrap();
    assert_eq!(fs::read(path.join(name)).unwrap(), bytes);
    fs::write(path.join(name), b"changed").unwrap();
    transfer(&mut client, path, name, true, true, |_| {}).unwrap();
    edit_remote(
        &mut client,
        Edit::Rename {
            name: name.into(),
            to: "new.bin".into(),
        },
    )
    .unwrap();
    transfer(&mut client, path, "new.bin", false, false, |_| {}).unwrap();
    assert_eq!(fs::read(path.join("new.bin")).unwrap(), b"changed");
    edit_remote(
        &mut client,
        Edit::Delete {
            name: "new.bin".into(),
            directory: false,
        },
    )
    .unwrap();
    assert!(transfer(&mut client, path, "new.bin", false, true, |_| {}).is_err());
    assert_eq!(fs::read(path.join("new.bin")).unwrap(), b"changed");
    assert_eq!(local(path).unwrap().entries.len(), 2);
    remote(&mut client, "..").unwrap();
    edit_remote(
        &mut client,
        Edit::Delete {
            name: "upload".into(),
            directory: true,
        },
    )
    .unwrap();
    assert!(remote(&mut client, "").unwrap().entries.is_empty());
    client.quit().unwrap();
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
    let mut server = Ssh::open(&store, &target, None, "loopback".into(), Some(&hash)).unwrap();
    server
        .edit(Edit::Create {
            name: "transfer".into(),
        })
        .unwrap();
    server.browse("transfer").unwrap();
    let name = "örnek.bin";
    let bytes = vec![9u8; 262_144];
    let source = root.path();
    let destination = source.join("download");
    fs::create_dir(&destination).unwrap();
    fs::write(source.join(name), &bytes).unwrap();
    server.transfer(source, name, true, false, |_| {}).unwrap();
    assert_eq!(
        server.transfer(source, name, true, false, |_| {}),
        Err(CONFLICT)
    );
    drop(server);
    target.key = std::env::var("OZDEN_TEST_KEY").unwrap();
    let mut server = Ssh::open(&store, &target, None, "test-phrase".into(), None).unwrap();
    assert_eq!(server.browse("/transfer").unwrap().entries[0].name, name);
    server
        .transfer(&destination, name, false, false, |_| {})
        .unwrap();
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
}

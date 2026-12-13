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

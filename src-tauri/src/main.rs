// Bismillah
//
// Ozden FTP v0.1 — Desktop window and IPC commands.
//
// Started Date: December 2026
// Webpage: https://bug7a.github.io/
//
// Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
// Licensed under the Apache License, Version 2.0
// SPDX-License-Identifier: Apache-2.0

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod files;

use files::{Edit, Listing, Login, Result};
use serde::Deserialize;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};
use suppaftp::NativeTlsFtpStream;
use tauri::{ipc::Channel, Manager, State};

struct Session {
    local: PathBuf,
    remote: Option<NativeTlsFtpStream>,
}

type Shared = Arc<Mutex<Session>>;

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Request {
    Connect {
        login: Login,
    },
    Disconnect,
    Browse {
        remote: bool,
        target: String,
    },
    Choose {
        path: PathBuf,
    },
    Change {
        remote: bool,
        edit: Edit,
    },
    Transfer {
        name: String,
        upload: bool,
        replace: bool,
    },
}

impl Session {
    fn client(&mut self) -> Result<&mut NativeTlsFtpStream> {
        self.remote.as_mut().ok_or(files::NETWORK)
    }

    fn show_local(&mut self, listing: Listing) -> Result<Option<Listing>> {
        self.local = files::local_path(&listing);
        Ok(Some(listing))
    }

    fn run(&mut self, request: Request, progress: Channel<u64>) -> Result<Option<Listing>> {
        match request {
            Request::Connect { login } => {
                let mut client = login.open()?;
                let listing = files::remote(&mut client, "")?;
                self.remote = Some(client);
                return Ok(Some(listing));
            }
            Request::Disconnect => {
                if let Some(mut client) = self.remote.take() {
                    let _ = client.quit();
                }
            }
            Request::Choose { path } => return self.show_local(files::local(&path)?),
            Request::Browse { remote, target } => {
                if remote {
                    return files::remote(self.client()?, &target).map(Some);
                }
                return self.show_local(files::open_local(&self.local, &target)?);
            }
            Request::Change { remote, edit } => {
                if remote {
                    files::edit_remote(self.client()?, edit)?;
                } else {
                    files::edit_local(&self.local, edit)?;
                }
            }
            Request::Transfer {
                name,
                upload,
                replace,
            } => {
                let local = self.local.clone();
                files::transfer(self.client()?, &local, &name, upload, replace, |done| {
                    let _ = progress.send(done);
                })?;
            }
        }
        Ok(None)
    }
}

#[tauri::command]
async fn execute(
    state: State<'_, Shared>,
    request: Request,
    progress: Channel<u64>,
) -> Result<Option<Listing>> {
    let state = Arc::clone(state.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let mut session = state
            .try_lock()
            .map_err(|_| "Another operation is running.")?;
        let result = session.run(request, progress);
        if matches!(result, Err(files::NETWORK)) {
            session.remote = None;
        }
        result
    })
    .await
    .map_err(|_| "Operation failed.")?
}

fn main() {
    let builder = tauri::Builder::default();
    #[cfg(feature = "window-check")]
    let builder = builder.on_page_load(|view, payload| {
        if payload.event() == tauri::webview::PageLoadEvent::Finished {
            let port: u16 = std::env::var("OZDEN_TEST_PORT").unwrap().parse().unwrap();
            let js = include_str!("../../checks/window.js");
            view.eval(format!("window.testPort = {port};\n{js}"))
                .unwrap();
        }
    });
    builder
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            #[cfg(not(feature = "window-check"))]
            let local = app.path().home_dir()?;
            #[cfg(feature = "window-check")]
            let local = {
                use tauri::Listener;
                let handle = app.handle().clone();
                app.once("check-done", move |event| {
                    println!("Desktop test: {}", event.payload());
                    handle.exit(if event.payload() == r#""pass""# { 0 } else { 1 });
                });
                PathBuf::from(std::env::var("OZDEN_TEST_FOLDER")?)
            };
            app.manage(Arc::new(Mutex::new(Session {
                local,
                remote: None,
            })));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![execute])
        .run(tauri::generate_context!())
        .expect("Could not start Ozden FTP");
}

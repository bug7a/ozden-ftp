// Bismillah
//
// Ozden FTP v0.3.4 — Desktop window and IPC commands.
//
// Started Date: December 2026
// Webpage: https://bug7a.github.io/
//
// Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
// Licensed under the Apache License, Version 2.0
// SPDX-License-Identifier: Apache-2.0

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod files;
mod sites;

use files::batch::{self, Flow, Job, Stop};
use files::sftp::Ssh;
use files::{Edit, Listing, Login, Result};
use serde::{Deserialize, Serialize};
use sites::{Pair, Protocol, Store, Target};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::{ipc::Channel, window::Color, Manager, RunEvent, State, Theme};

struct Session {
    local: PathBuf,
    remote: Option<Remote>,
    sites: Store,
    server: String,
    saved: Option<files::Partial>,
    stop: Arc<Stop>,
}

enum Remote {
    Ftp(Box<files::Client>),
    Sftp(Ssh),
}

impl Remote {
    fn browse(&mut self, target: &str) -> Result<Listing> {
        match self {
            Self::Ftp(client) => files::remote(client, target),
            Self::Sftp(client) => client.browse(target),
        }
    }
}

type Shared = Arc<Mutex<Session>>;

#[derive(Serialize)]
#[serde(untagged)]
enum Reply {
    Folder(Listing),
    Pair { local: Listing, remote: Listing },
    Sites(Vec<sites::Profile>),
    Outcome(batch::Outcome),
    Entries(Vec<Option<files::Entry>>),
    Done,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Request {
    Sites {
        op: sites::Action,
    },
    Visit {
        pair: Pair,
    },
    Connect {
        target: Target,
        password: String,
        site: Option<String>,
        approval: Option<String>,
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
        job: Job,
    },
    Dropped {
        paths: Vec<PathBuf>,
    },
    ClearPartial,
}

impl Session {
    fn client(&mut self) -> Result<&mut Remote> {
        self.remote.as_mut().ok_or(files::NETWORK)
    }

    fn show_local(&mut self, listing: Listing) -> Reply {
        self.local = files::local_path(&listing);
        Reply::Folder(listing)
    }

    fn run(
        &mut self,
        request: Request,
        progress: Channel<(u64, u64)>,
    ) -> std::result::Result<Reply, String> {
        match request {
            Request::Sites { op } => return Ok(Reply::Sites(self.sites.change(op)?)),
            Request::Visit { pair } => {
                if !pair.remote.starts_with('/') || !std::path::Path::new(&pair.local).is_absolute()
                {
                    return Err("Cannot open the saved folders.".into());
                }
                let local = files::local(std::path::Path::new(&pair.local))?;
                let remote = self.client()?.browse(&pair.remote)?;
                self.local = files::local_path(&local);
                return Ok(Reply::Pair { local, remote });
            }
            Request::Connect {
                target,
                password,
                site,
                approval,
            } => {
                target.validate()?;
                let server = serde_json::to_string(&target).map_err(|_| "Operation failed.")?;
                let mut client = if target.protocol == Protocol::Sftp {
                    Remote::Sftp(Ssh::open(
                        &self.sites,
                        &target,
                        site.as_deref(),
                        password,
                        approval.as_deref(),
                    )?)
                } else {
                    let password = self.sites.password(site.as_deref(), &target, password)?;
                    Remote::Ftp(Box::new(Login::from_target(target, password).open()?))
                };
                let listing = client.browse("")?;
                if self.server != server {
                    self.saved = None;
                }
                self.server = server;
                self.remote = Some(client);
                return Ok(Reply::Folder(listing));
            }
            Request::Disconnect => {
                if let Some(Remote::Ftp(mut client)) = self.remote.take() {
                    let _ = client.quit();
                }
            }
            Request::Choose { path } => return Ok(self.show_local(files::local(&path)?)),
            Request::Browse { remote, target } => {
                if remote {
                    return Ok(Reply::Folder(self.client()?.browse(&target)?));
                }
                return Ok(self.show_local(files::open_local(&self.local, &target)?));
            }
            Request::Change { remote, edit } => {
                if remote {
                    match self.client()? {
                        Remote::Ftp(client) => files::edit_remote(client, edit)?,
                        Remote::Sftp(client) => client.edit(edit)?,
                    }
                } else {
                    files::edit_local(&self.local, edit)?;
                }
            }
            Request::Dropped { paths } => return Ok(Reply::Entries(batch::dropped(&paths))),
            Request::ClearPartial => self.saved = None,
            Request::Transfer { job } => {
                let mut notify = |done, offset| {
                    let _ = progress.send((done, offset));
                };
                let mut flow = Flow {
                    job: &job,
                    stop: &self.stop,
                    progress: &mut notify,
                    saved: &mut self.saved,
                    server: &self.server,
                };
                let remote = self.remote.as_mut().ok_or(files::NETWORK)?;
                return Ok(Reply::Outcome(job.run(&self.local, remote, &mut flow)?));
            }
        }
        Ok(Reply::Done)
    }
}

// The running copy owns the session mutex. Cancel must never wait for that mutex.
#[tauri::command]
fn cancel_transfer(stop: State<'_, Arc<Stop>>, id: u64) {
    stop.cancel(id);
}

#[tauri::command]
async fn execute(
    state: State<'_, Shared>,
    request: Request,
    progress: Channel<(u64, u64)>,
) -> std::result::Result<Reply, String> {
    let state = Arc::clone(state.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let mut session = state
            .try_lock()
            .map_err(|_| "Another operation is running.")?;
        let result = session.run(request, progress);
        if matches!(&result, Err(err) if err == files::NETWORK) {
            session.remote = None;
        }
        result
    })
    .await
    .map_err(|_| "Operation failed.")?
}

// The license viewer works offline and never needs a server session.
#[tauri::command]
async fn third_party_notices(app: tauri::AppHandle) -> Result<String> {
    let path = app
        .path()
        .resolve(
            "THIRD-PARTY-NOTICES.txt",
            tauri::path::BaseDirectory::Resource,
        )
        .map_err(|_| "Could not load licenses.")?;
    std::fs::read_to_string(path).map_err(|_| "Could not load licenses.")
}

// WHY: the web view is white until its page is drawn, for a second or two, in a dark system too. The window is made
// hidden ("visible": false in tauri.conf.json), as only a window that is made knows the look of the system, and is
// shown at once in the ground of its page (paper in ui/view.js).
fn show_window(app: &tauri::App) -> tauri::Result<()> {
    let window = app
        .get_webview_window("main")
        .ok_or(tauri::Error::WindowNotFound)?;
    let ground = match window.theme() {
        Ok(Theme::Dark) => Color(0x1A, 0x1A, 0x19, 0xFF),
        _ => Color(0xFF, 0xFF, 0xFF, 0xFF),
    };
    // (a window in the wrong color is better than none)
    let _ = window.set_background_color(Some(ground));
    window.show()?;
    window.set_focus()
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
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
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
            #[cfg(not(feature = "window-check"))]
            let sites = Store::new(app.path().app_config_dir()?);
            #[cfg(feature = "window-check")]
            let sites = Store::new(local.join("../settings"));
            let stop = Arc::new(Stop::default());
            app.manage(stop.clone());
            app.manage(Arc::new(Mutex::new(Session {
                stop,
                saved: None,
                server: String::new(),
                sites,
                local,
                remote: None,
            })));
            show_window(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            execute,
            cancel_transfer,
            third_party_notices
        ])
        .build(tauri::generate_context!())
        .expect("Could not start Ozden FTP")
        .run(|app, event| {
            if matches!(event, RunEvent::Exit) {
                app.state::<Arc<Stop>>().discard();
            }
        });
}

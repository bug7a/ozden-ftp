/* Bismillah */

/*
app.js — Ozden FTP v0.1
Connection lifecycle, navigation, confirmations and single-file transfers.

Started Date: December 2026
Webpage: https://bug7a.github.io/

Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
Licensed under the Apache License, Version 2.0
SPDX-License-Identifier: Apache-2.0
*/

"use strict";

const app = {
    local: { remote: false, path: "", skipped: 0 },
    remote: { remote: true, path: "", skipped: 0 },
    connected: false, busy: false,
};

function execute(request, onProgress = () => {}) {
    if (!window.__TAURI__) throw new Error(tx("Open the desktop app to manage files."));
    const progress = new window.__TAURI__.core.Channel();
    progress.onmessage = onProgress;
    return window.__TAURI__.core.invoke("execute", { request, progress });
}

function note(text, failed = false) {
    app.status.plainText = text;
    app.status.title = text;
    app.status.textColor = failed ? colors.red : colors.text;
}

function paintPane(pane) {
    const active = !pane.remote || app.connected;
    const ready = !app.busy && active && Boolean(pane.path);
    const selected = pane.table.getSelectedData();
    if (pane.remote) {
        pane.offline.visible = active ? 0 : 1;
        for (const object of [pane.tools, pane.table, pane.filter, pane.send, pane.count]) {
            object.visible = active ? 1 : 0;
        }
    }
    if (pane.choose) pane.choose.setEnabled(Number(!app.busy));
    pane.up.setEnabled(Number(ready));
    pane.refresh.setEnabled(Number(active && !app.busy));
    pane.add.setEnabled(Number(ready));
    pane.more.setEnabled(Number(ready && !!selected));
    const canSend = ready && app.connected && app.local.path && selected && !selected.directory;
    pane.send.setEnabled(canSend ? 1 : 0);
    let count = pane.table.shownRows.length + " " + tx("items");
    if (pane.skipped) count += " · " + pane.skipped + " " + tx("skipped");
    if (selected) count += "     ·     " + selected.name;
    pane.summary.plainText = count;
}

function paint() {
    if (!app.status) return;
    const locked = app.busy || app.connected;
    for (const field of [app.host, app.port, app.username, app.password]) {
        field.input.inputElement.readOnly = locked;
    }
    app.protocol.setEnabled(locked ? 0 : 1);
    app.connect.setLabelText(tx(app.connected ? "Disconnect" : "Connect"));
    app.connect.setEnabled(app.busy ? 0 : 1);
    app.dot.color = app.connected ? colors.green : colors.muted;
    app.state.plainText = tx(app.connected ? "Connected" : "Not connected");
    const tls = app.protocol.value === "ftps";
    app.security.plainText = tls ? "FTPS · " + tx("Explicit TLS") : tx("Plain FTP");
    app.security.textColor = tls ? colors.muted : colors.red;
    paintPane(app.local);
    paintPane(app.remote);
}

function showFolder(pane, listing) {
    pane.path = listing.path;
    pane.skipped = listing.skipped;
    pane.location.plainText = listing.path;
    pane.location.title = listing.path;
    pane.filter.setValue("", 1);
    pane.table.search("", "name");
    const entries = listing.entries.sort((a, b) => {
        if (a.directory !== b.directory) return a.directory ? -1 : 1;
        return a.name.localeCompare(b.name, locale, { numeric: true });
    });
    pane.table.setRows(entries.map(entry => ({
        ...entry, bytes: entry.directory ? "" : fileSize(entry.size),
        date: entry.modified ? dateFormat.format(entry.modified * 1000) : "",
    })));
}

function forgetServer() {
    app.connected = false;
    showFolder(app.remote, { path: "", skipped: 0, entries: [] });
}

async function work(action, waiting = "Working…") {
    if (app.busy) return;
    app.busy = true;
    paint();
    note(tx(waiting));
    try {
        const result = await action();
        note(result || tx("Ready"));
    } catch (error) {
        const message = String(error.message || error);
        if (message === "Connection lost. Reconnect to the server.") forgetServer();
        note(tx(message), true);
    } finally {
        app.busy = false;
        app.progress.width = "0%";
        paint();
    }
}

async function confirmAction(title, detail, button) {
    return Dialog.confirm({ styleName, titleText: tx(title), messageText: detail,
        cancelText: tx("Cancel"), confirmText: tx(button), danger: 1 });
}

function toggleConnection() {
    if (app.connected) {
        return work(async () => {
            await execute({ kind: "disconnect" });
            forgetServer();
        }, "Disconnecting…");
    }
    return work(async () => {
        const host = app.host.getValue().trim();
        const port = Number(app.port.getValue());
        const user = app.username.getValue().trim();
        const tls = app.protocol.value === "ftps";
        if (!host || /[\s/@]/.test(host) || !user || !Number.isInteger(port) || port < 1 || port > 65535) {
            throw new Error("Check the host, port and username.");
        }
        if (!tls && !(await confirmAction("Use plain FTP?",
            tx("FTP sends your password and files without encryption."), "Connect"))) return tx("Canceled");
        const login = { host, port, user, tls, password: app.password.getValue() };
        app.password.setShowPassword(0);
        app.password.setValue("");
        const listing = await execute({ kind: "connect", login });
        app.connected = true;
        showFolder(app.remote, listing);
        return user + "@" + host;
    }, "Connecting…");
}

async function readPane(pane, target = "") {
    const listing = await execute({ kind: "browse", remote: pane.remote, target });
    showFolder(pane, listing);
}

function browse(pane, target = "") {
    if (pane.remote && !app.connected) return;
    return work(() => readPane(pane, target));
}

function chooseFolder() {
    return work(async () => {
        if (!window.__TAURI__) throw new Error("Open the desktop app to manage files.");
        const path = await window.__TAURI__.dialog.open({ directory: true, multiple: false });
        if (path) showFolder(app.local, await execute({ kind: "choose", path }));
    });
}

function showMenu(pane, x, y) {
    if (app.busy || !pane.table.getSelectedData()) return;
    pane.menu.setItems([
        { text: tx("Rename"), onClick: () => edit(pane, "rename") },
        { text: tx("Delete"), onClick: () => edit(pane, "delete") },
    ]);
    if (x === undefined) pane.menu.openBelow(pane.more);
    else pane.menu.openAt(x, y);
}

// A completed write must not be reported as failed just because the subsequent listing failed.
async function refreshAfterWrite(pane, message) {
    try {
        await readPane(pane);
        return message;
    } catch (error) {
        if (String(error) === "Connection lost. Reconnect to the server.") forgetServer();
        return tx("Done. Refresh the folder.");
    }
}

function edit(pane, action) {
    const item = pane.table.getSelectedData();
    if (action !== "create" && !item) return;
    return work(async () => {
        const request = { kind: "change", remote: pane.remote, edit: { action } };
        if (action === "delete") {
            const details = tx(pane.remote ? "Server" : "Computer") + " · " + pane.path + "\n" + item.name;
            if (!(await confirmAction("Delete permanently?", details, "Delete"))) return tx("Canceled");
            Object.assign(request.edit, { name: item.name, directory: item.directory });
        } else {
            const rename = action === "rename";
            const name = await Dialog.prompt({
                styleName, titleText: tx(rename ? "Rename" : "New folder"), value: rename ? item.name : "",
                cancelText: tx("Cancel"), confirmText: tx("Save"),
                validate: value => value.trim() && !/[\x00-\x1f\\/:]/.test(value) && ![".", ".."].includes(value)
                    ? "" : tx("Choose a valid file name."),
            });
            if (!name || (rename && name === item.name)) return tx("Canceled");
            request.edit.name = rename ? item.name : name;
            if (rename) request.edit.to = name;
        }
        await execute(request);
        return refreshAfterWrite(pane, tx("Done"));
    });
}

function transfer(pane) {
    const item = pane.table.getSelectedData();
    if (!app.connected || !item || item.directory || !app.local.path) return;
    const upload = !pane.remote;
    const destination = upload ? app.remote : app.local;
    return work(async () => {
        const request = { kind: "transfer", upload, name: item.name, replace: false };
        const update = done => {
            const percent = item.size ? Math.min(100, Math.floor(100 * done / item.size)) : 0;
            app.progress.width = percent + "%";
            note(tx(upload ? "Upload" : "Download") + " · " + item.name + " · " + fileSize(done) + " / " + fileSize(item.size));
        };
        update(0);
        try {
            await execute(request, update);
        } catch (error) {
            if (error !== "File exists") throw error;
            const details = tx(upload ? "Server" : "Computer") + " · " + destination.path + "\n" + item.name;
            if (!(await confirmAction("Replace file?", details, "Replace"))) return tx("Canceled");
            await execute({ ...request, replace: true }, update);
        }
        return refreshAfterWrite(destination, tx(upload ? "Uploaded" : "Downloaded") + " · " + item.name);
    });
}

function start() {
    createWindow();
    paint();
    browse(app.local);
}

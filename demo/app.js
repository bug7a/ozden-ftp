/* Bismillah */

/*
app.js — Ozden FTP v0.3.1
Connection lifecycle, navigation, confirmations and file operations.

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
    const selected = selection(pane);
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
    pane.more.setEnabled(Number(ready && selected.length === 1));
    const canSend = ready && app.connected && app.local.path && selected.length;
    pane.send.setEnabled(canSend ? 1 : 0);
    let count = pane.table.shownRows.length + " " + tx("items");
    if (pane.skipped) count += " · " + pane.skipped + " " + tx("skipped");
    if (selected.length === 1) count += "     ·     " + selected[0].name;
    if (selected.length > 1) count += " · " + selected.length + " " + tx("selected");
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
    const tls = app.protocol.value !== "ftp";
    app.security.plainText = tls ? "FTPS · " + tx("Explicit TLS") : tx("Plain FTP");
    app.security.textColor = tls ? colors.muted : colors.red;
    if (app.protocol.value === "sftp") app.security.plainText = "SFTP · SSH";
    updateSites();
    paintPane(app.local);
    paintPane(app.remote);
    paintQueue();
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
    sites.active = null;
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
    return work(connectSite, "Connecting…");
}

async function readPane(pane, target = "") {
    const listing = await execute({ kind: "browse", remote: pane.remote, target });
    showFolder(pane, listing);
}

function browse(pane, target = "") {
    if (pane.remote && !app.connected) return;
    return work(async () => {
        await readPane(pane, target);
        await rememberFolders();
    });
}

function chooseFolder() {
    return work(async () => {
        if (!window.__TAURI__) throw new Error("Open the desktop app to manage files.");
        const path = await window.__TAURI__.dialog.open({ directory: true, multiple: false });
        if (!path) return;
        showFolder(app.local, await execute({ kind: "choose", path }));
        await rememberFolders();
    });
}

function showMenu(pane, x, y) {
    if (app.busy || selection(pane).length !== 1) return;
    pane.menu.setItems([
        { text: tx("Rename"), onClick: () => edit(pane, "rename") },
        { text: tx("Delete"), onClick: () => edit(pane, "delete") },
    ]);
    if (x === undefined) pane.menu.openBelow(pane.more);
    else pane.menu.openAt(x, y);
}

// A completed write must not be reported as failed just because the subsequent listing failed.
async function refreshAfterWrite(pane) {
    try {
        await readPane(pane);
        return "";
    } catch (error) {
        if (String(error.message || error) === disconnected) {
            forgetServer();
            return tx(disconnected);
        }
        return tx("Could not refresh the folder.");
    }
}

function validName(value) {
    return value.trim() && !/[\x00-\x1f\\/:]/.test(value) && ![".", ".."].includes(value);
}

function edit(pane, action) {
    const [item] = selection(pane);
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
                validate: value => validName(value)
                    ? "" : tx("Choose a valid file name."),
            });
            if (!name || (rename && name === item.name)) return tx("Canceled");
            request.edit.name = rename ? item.name : name;
            if (rename) request.edit.to = name;
        }
        await execute(request);
        const warning = await refreshAfterWrite(pane);
        return [tx("Done"), warning].filter(Boolean).join(" · ");
    });
}

// WHY: on an empty place the menu of the web view has only Reload, and a reload loses the connection and the queue.
// The fields keep their menu (Ex: Paste). The keys of a reload are off in tauri.conf.json.
function blockReloadMenu() {
    page.on("contextmenu", (self, event) => {
        if (!event.target.closest("input, textarea")) event.preventDefault();
    });
}

function start() {
    createWindow();
    enableDrops();
    blockReloadMenu();
    paint();
    work(async () => {
        await readPane(app.local);
        await siteAction({ action: "list" });
    });
}

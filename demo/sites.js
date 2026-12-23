/* Bismillah */

/*
sites.js — Ozden FTP v0.2
Saved profiles, trusted hosts and pairs of frequently used folders.

Started Date: December 2026
Webpage: https://bug7a.github.io/

Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
Licensed under the Apache License, Version 2.0
SPDX-License-Identifier: Apache-2.0
*/

"use strict";

// The longest name of a site or a bookmark that is saved (clean() of src-tauri/src/sites.rs)
const MAX_NAME_LENGTH = 100;

const sites = { list: [], selected: null, active: null, key: "" };

function siteBar() {
    HGroup({ height: 42, padding: [14, 0], gap: 8, align: "left center", shrink: 0,
        color: colors.strip, clipContent: 0, css: { borderBottom: rule } });
        sites.selector = SelectBox({
            styleName, width: 200, ariaLabel: tx("Sites"), searchable: 0,
            options: [{ value: "new", label: tx("Quick connect") }], value: "new",
            onChange: self => selectSite(self.value),
        });
        sites.save = SmartButton({ styleName, labelText: tx("Save site"), onClick: saveSite });
        sites.remove = tool("trash", "Delete site", deleteSite);
        sites.keyButton = SmartButton({ styleName, iconFile: lineIcon("key"),
            labelText: tx("Private key"), onClick: pickKey });
        sites.keyLabel = stretchLabel("");
        sites.clear = tool("clear", "Remove key", () => setKey(""));
        sites.marks = SmartButton({ styleName, iconFile: lineIcon("star"),
            labelText: tx("Bookmarks"), onClick: openBookmarks });
        app.about = tool("info", "About Ozden FTP", AboutDialog.open);
        sites.menu = ContextMenu({ styleName, items: [] });
    endGroup();
}

function selectedSite(id = sites.selected) {
    return sites.list.find(site => site.id === id);
}

function endpoint() {
    return {
        protocol: app.protocol.value, host: app.host.getValue().trim(),
        port: Number(app.port.getValue()), user: app.username.getValue().trim(), key: sites.key,
    };
}

function checkedTarget() {
    const target = endpoint();
    if (!target.host || /[\s/@]/.test(target.host) || !target.user ||
        !Number.isInteger(target.port) || target.port < 1 || target.port > 65535) {
        throw new Error("Check the host, port and username.");
    }
    return target;
}

function matchingSite() {
    const site = selectedSite();
    if (!site) return null;
    const target = endpoint();
    return Object.keys(target).every(key => target[key] === site.target[key]) ? site : null;
}

function updateSites() {
    if (!app.status) return;
    const locked = app.busy || app.connected;
    const site = selectedSite();
    sites.selector.setEnabled(locked ? 0 : 1);
    sites.save.setEnabled(!app.busy && (!app.connected || !sites.active) ? 1 : 0);
    sites.save.setLabelText(tx(site && !app.connected ? "Update site" : "Save site"));
    sites.remove.visible = site && !app.connected ? 1 : 0;
    sites.remove.setEnabled(app.busy ? 0 : 1);
    sites.keyButton.visible = app.protocol.value === "sftp" ? 1 : 0;
    sites.keyButton.setEnabled(locked ? 0 : 1);
    sites.keyLabel.plainText = sites.key.split(/[\\/]/).pop();
    sites.keyLabel.title = sites.key;
    sites.clear.visible = sites.key && !locked ? 1 : 0;
    sites.marks.setEnabled(sites.active && !app.busy ? 1 : 0);
    const kept = matchingSite()?.kept && !app.connected;
    app.password.setPlaceholder(kept ? tx("Saved in keyring") : "");
}

function setKey(path) {
    if (path !== sites.key) app.password.setValue("");
    sites.key = path;
    app.password.setTitleText(tx(path ? "Passphrase" : "Password"));
    updateSites();
}

function pickKey() {
    return work(async () => {
        const path = await window.__TAURI__.dialog.open({ directory: false, multiple: false });
        if (path) setKey(path);
    });
}

function protocolChanged(self) {
    const port = app.port.getValue();
    if (["", "21", "22"].includes(port)) app.port.setValue(self.value === "sftp" ? "22" : "21");
    if (self.value !== "sftp") setKey("");
    paint();
}

function selectSite(id) {
    const site = selectedSite(id);
    sites.selected = site?.id || null;
    const target = site?.target;
    app.protocol.setValue(target?.protocol || "ftps", 1);
    app.host.setValue(target?.host || "");
    app.port.setValue(String(target?.port || 21));
    app.username.setValue(target?.user || "");
    app.password.setShowPassword(0);
    app.password.setValue("");
    setKey(target?.key || "");
    paint();
    note(tx("Ready"));
}

async function siteAction(op) {
    sites.list = await execute({ kind: "sites", op });
    if (op.action === "save") {
        sites.selected = sites.list.find(site => site.name === op.name.trim()).id;
        if (app.connected) sites.active = sites.selected;
    }
    if (op.action === "delete") sites.selected = null;
    if (["save", "delete", "list"].includes(op.action)) {
        sites.selector.setOptions([{ value: "new", label: tx("Quick connect") },
            ...sites.list.map(site => ({ value: site.id, label: site.name }))]);
        sites.selector.setValue(sites.selected || "new", 1);
    }
}

function profileDialog(site, target) {
    return new Promise(resolve => {
        let answer = null;
        let remember;
        const same = matchingSite();
        const canKeep = !target.key && !app.connected;
        const reset = site && !same;
        Dialog({
            styleName, titleText: tx(site ? "Update site" : "Save site"),
            messageText: reset ? tx("Changing this connection clears its bookmarks and saved password.") :
                target.protocol.toUpperCase() + " · " + target.user + "@" + target.host + " · " + target.port,
            fields: [{ key: "name", titleText: tx("Site name"), value: site?.name || target.host,
                maxLength: MAX_NAME_LENGTH, validate: name => name.trim() ? "" : tx("Choose a unique name.") }],
            content: function () {
                if (canKeep) {
                    remember = CheckBox({ styleName, labelText: tx("Store password in the system keyring"),
                        checked: same?.kept ? 1 : 0 });
                }
            },
            buttons: [
                { key: "cancel", type: "secondary", text: tx("Cancel") },
                { key: "save", type: "primary", text: tx("Save"), onClick: dialog => {
                    const keep = Boolean(remember?.checked);
                    if (keep && !app.password.getValue() && !same?.kept) {
                        dialog.setStatus(tx("Enter a password to save it."), "error");
                        return false;
                    }
                    answer = { name: dialog.getValues().name.trim(), keep };
                } },
            ],
            onClose: () => resolve(answer),
        });
    });
}

function saveSite() {
    return work(async () => {
        const target = checkedTarget();
        const site = app.connected ? null : selectedSite();
        const answer = await profileDialog(site, target);
        if (!answer) return tx("Canceled");
        const password = answer.keep ? app.password.getValue() : "";
        await siteAction({ action: "save", id: site?.id || null, target, password, ...answer });
        if (answer.keep) app.password.setValue("");
        await rememberFolders();
        return tx("Site saved");
    });
}

function deleteSite() {
    return work(async () => {
        const site = selectedSite();
        if (!site || !(await confirmAction("Delete site?", site.name, "Delete"))) return tx("Canceled");
        await siteAction({ action: "delete", id: site.id });
        selectSite("new");
        return tx("Done");
    });
}

function currentFolders() {
    return { local: app.local.path, remote: app.remote.path };
}

async function rememberFolders() {
    if (!sites.active || !app.remote.path || !app.local.path) return;
    await siteAction({ action: "remember", id: sites.active, pair: currentFolders() });
}

async function visit(pair) {
    const folders = await execute({ kind: "visit", pair });
    showFolder(app.local, folders.local);
    showFolder(app.remote, folders.remote);
}

function addBookmark() {
    return work(async () => {
        const name = await Dialog.prompt({ styleName, titleText: tx("Bookmark both folders"),
            messageText: app.local.path + "\n" + app.remote.path, fieldText: tx("Name"), maxLength: MAX_NAME_LENGTH,
            confirmText: tx("Save"), cancelText: tx("Cancel") });
        if (!name) return tx("Canceled");
        await siteAction({ action: "bookmark", id: sites.active, name, pair: currentFolders() });
        return tx("Done");
    });
}

function removeBookmark(name) {
    return work(async () => {
        if (!(await confirmAction("Delete bookmark?", name, "Delete"))) return tx("Canceled");
        await siteAction({ action: "bookmark", id: sites.active, name, pair: null });
        return tx("Done");
    });
}

function openBookmarks() {
    const site = selectedSite(sites.active);
    if (!site) return;
    const items = [{ text: tx("Bookmark both folders"), onClick: addBookmark }];
    const bookmarks = Object.entries(site.bookmarks);
    if (bookmarks.length) {
        items.push("-");
        for (const [name, pair] of bookmarks) {
            items.push({ text: name, onClick: () => work(async () => {
                await visit(pair);
                await rememberFolders();
            }) });
        }
        items.push("-", { text: tx("Delete bookmark"), items: bookmarks.map(([name]) => ({
            text: name, onClick: () => removeBookmark(name),
        })) });
    }
    sites.menu.setItems(items);
    sites.menu.openBelow(sites.marks);
}

// The question of the app about a new or a changed server key, before anything is sent to that server.
async function trustServerKey(target, question) {
    const [kind, ...keys] = question.split(" ");
    const place = target.host + " · " + target.port;
    if (kind === "VERIFY") {
        return Dialog.confirm({
            styleName, titleText: tx("Verify server key"), confirmText: tx("Trust and connect"),
            cancelText: tx("Cancel"),
            messageText: place + "\n" + keys[0] + "\n" +
                tx("Compare this fingerprint with the one supplied by the server administrator."),
        });
    }
    const [known, shown] = keys;
    return Dialog.confirm({
        styleName, titleText: tx("The server key changed"), confirmText: tx("Trust the new key"),
        cancelText: tx("Cancel"), danger: 1,
        messageText: [place, tx("Known key"), known, tx("New key"), shown, "",
            tx("The server was set up again, or someone stands between you and it. Ask its administrator before you trust the new key."),
        ].join("\n"),
    });
}

async function connectSite() {
    const target = checkedTarget();
    const site = matchingSite();
    if (target.protocol === "ftp" && !(await confirmAction("Use plain FTP?",
        tx("FTP sends your password and files without encryption."), "Connect"))) return tx("Canceled");
    const request = { kind: "connect", target, site: site?.id || null, password: app.password.getValue() };
    app.password.setShowPassword(0);
    let listing;
    try {
        listing = await execute(request);
    } catch (error) {
        if (typeof error !== "string" || !/^(VERIFY|CHANGED) SHA256:/.test(error)) throw error;
        if (!(await trustServerKey(target, error))) {
            if (error.startsWith("CHANGED")) throw "The server key changed. Connection blocked.";
            return tx("Canceled");
        }
        listing = await execute({ ...request, approval: error });
    }
    // WHY only now: a failed connection keeps the password, so the person fixes the host and tries again.
    app.password.setValue("");
    app.connected = true;
    sites.active = site?.id || null;
    showFolder(app.remote, listing);
    if (site?.last) {
        try {
            await visit(site.last);
        } catch (error) {
            if (String(error) === "Connection lost. Reconnect to the server.") throw error;
            return tx("Connected. Previous folders could not be restored.");
        }
    } else {
        await rememberFolders();
    }
    return target.user + "@" + target.host;
}

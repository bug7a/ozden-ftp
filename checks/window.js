/* Bismillah */

/*
window.js — Ozden FTP v0.3.4
Exercise sites and queued transfers through the desktop bridge.

Started Date: December 2026
Webpage: https://bug7a.github.io/

Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
Licensed under the Apache License, Version 2.0
SPDX-License-Identifier: Apache-2.0
*/

"use strict";

(async function () {
    const wait = () => new Promise(resolve => setTimeout(resolve, 60));
    const expect = function (ok, step) {
        if (!ok) throw new Error(step + " / " + app.status.elem.textContent);
    };
    try {
        while (!app.status || app.busy) await wait();
        app.about.elem.click();
        for (let i = 0; i < 50 && !Dialog.getTop(); i++) await wait();
        const about = Dialog.getTop();
        const version = await window.__TAURI__.app.getVersion();
        expect(about?.card.elem.textContent.includes("Ozden FTP"), "About dialog");
        expect(about.card.elem.textContent.includes(version), "app version");
        const links = [...about.card.elem.querySelectorAll('[role="link"]')];
        expect(links.length === 9 && window.__TAURI__.opener?.openUrl, "project links");
        for (const [name, description, url] of AboutDialog.credits.slice(0, 3)) {
            expect(links.some(link => link.title === url && link.textContent.includes(name)
                && link.textContent.includes(tx(description))), "credit for " + name);
        }
        const licenses = [...about.card.elem.querySelectorAll('[role="button"]')]
            .find(button => button.textContent.startsWith(tx("Licenses")));
        expect(licenses, "license button");
        licenses.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
        for (let i = 0; i < 80 && Dialog.getTop() === about; i++) await wait();
        const viewer = Dialog.getTop();
        const text = viewer.card.elem.querySelector("textarea");
        expect(text?.readOnly && text.value.includes("THIRD-PARTY NOTICES OF OZDEN FTP")
            && text.value.includes("suppaftp") && text.value.includes("THE TEXTS OF THE LICENSES"),
            "read-only bundled notices");
        viewer.close();
        expect(Dialog.getTop() === about, "return to About");
        about.close();
        // Reload is the only item of the web view's own menu: it must not open, but a field keeps its Paste.
        const opensMenu = object => object.elem.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true }));
        expect(!opensMenu(app.remote.panel) && !opensMenu(app.status), "no reload menu");
        expect(app.host.elem.querySelector("input").dispatchEvent(
            new MouseEvent("contextmenu", { bubbles: true, cancelable: true })), "menu of a field");
        const accept = async function (pending, label) {
            await wait();
            const confirm = [...document.querySelectorAll('[role="dialog"] [role="button"]')]
                .find(button => button.textContent.trim() === tx(label));
            expect(confirm, "confirmation for " + label);
            confirm.click();
            await pending;
        };
        // A button that comes under a mouse that stands still gets a mouseover and no mousemove: its hint is at the mouse.
        const button = app.about.elem.getBoundingClientRect();
        const mouse = { bubbles: true, clientX: button.left + button.width / 2, clientY: button.top + button.height / 2 };
        app.about.elem.dispatchEvent(new MouseEvent("mouseover", mouse));
        const hint = window.lblHint.elem.getBoundingClientRect();
        app.about.elem.dispatchEvent(new MouseEvent("mouseout", mouse));
        expect(hint.top >= mouse.clientY && hint.top < button.bottom + 40 && hint.right > button.left, "place of a hint");
        // A name of more than 30 letters, typed as with the keyboard: a field of the kit alone stops there.
        const longName = "a folder with a name of more than thirty letters";
        const created = edit(app.local, "create");
        for (let i = 0; i < 50 && !Dialog.getTop(); i++) await wait();
        const nameField = Dialog.getTop().elem.querySelector("input");
        nameField.focus();
        document.execCommand("insertText", false, longName);
        expect(nameField.value === longName, "long name typed: " + nameField.value);
        await accept(created, "Save");
        expect(app.local.table.select(longName), "folder with a long name");
        const name = "örnek.bin";
        expect(app.local.table.select(name), "local listing");
        app.host.setValue("127.0.0.1");
        app.port.setValue(String(window.testPort));
        app.username.setValue("test");
        app.password.setValue("loopback");
        app.protocol.setValue("ftp");
        await accept(saveSite(), "Save");
        expect(selectedSite()?.name === "127.0.0.1" && !selectedSite().kept, "saved profile");
        const saved = sites.selected;
        sites.selector.setValue("new");
        expect(!app.host.getValue() && !app.password.getValue(), "cleared quick connect");
        sites.selector.setValue(saved);
        expect(app.host.getValue() === "127.0.0.1", "recalled site");
        app.password.setValue("loopback");
        await accept(toggleConnection(), "Connect");
        const startFolders = currentFolders();
        await siteAction({ action: "bookmark", id: saved, name: "Home", pair: startFolders });
        expect(app.connected && !app.password.getValue(), "login");
        await transfer(app.local);
        expect(app.remote.table.select(name), "upload");
        await accept(transfer(app.local), "Continue");
        expect(transfers.rows[0].state === "Skipped", "default conflict action");
        await accept(transfer(app.local), "Cancel queue");
        expect(transfers.rows[0].state === "Canceled", "cancel queue");
        await accept(retryQueue(), "Continue");
        expect(transfers.rows[0].state === "Skipped", "retry canceled queue");
        app.local.filter.setValue("batch-");
        app.local.table.selectAll();
        expect(selection(app.local).length === 2, "filtered selection");
        const first = app.local.table.getRow("batch-assets").elem;
        const target = app.remote.table.elem.getBoundingClientRect();
        const source = first.getBoundingClientRect();
        const pointer = (element, type, rect) => element.dispatchEvent(new PointerEvent(type, {
            bubbles: true, isPrimary: true, pointerId: 1, buttons: type === "pointerup" ? 0 : 1,
            clientX: rect.left + 20, clientY: rect.top + 12,
        }));
        pointer(first, "pointerdown", source);
        pointer(app.remote.table.elem, "pointermove", target);
        pointer(app.remote.table.elem, "pointerup", target);
        while (app.busy) await wait();
        expect(transfers.rows.length === 4 && transfers.rows.every(row => row.state === "Done"), "folder drop");
        await accept(dropFiles([startFolders.local + "/gone.bin", startFolders.local + "/drop.bin"]), "Upload");
        expect(app.remote.table.select("drop.bin"), "external path");
        // Files over the middle of the server pane, as the web view tells it: px of the page, on Windows of the screen.
        const { event, webview } = window.__TAURI__;
        const view = { kind: "Webview", label: webview.getCurrentWebview().label };
        const pane = app.remote.panel.elem.getBoundingClientRect();
        const scale = navigator.platform.startsWith("Win") ? devicePixelRatio : 1;
        const position = { x: (pane.left + pane.width / 2) * scale, y: (pane.top + pane.height / 2) * scale };
        await event.emitTo(view, "tauri://drag-enter", { paths: [], position });
        for (let i = 0; i < 20 && !app.remote.dropping; i++) await wait();
        expect(app.remote.dropping, "layer of a desktop drop");
        await event.emitTo(view, "tauri://drag-leave", {});
        for (let i = 0; i < 20 && app.remote.dropping; i++) await wait();
        expect(!app.remote.dropping, "end of a desktop drop");
        expect(app.remote.table.select(name), "download selection");
        await browse(app.local, "download");
        expect(app.local.table.shownRows.length === 0, "empty local directory");
        await transfer(app.remote);
        expect(app.local.table.select(name), "download");
        app.remote.filter.setValue("batch-");
        app.remote.table.selectAll();
        await transfer(app.remote);
        expect(transfers.rows.length === 4 && transfers.rows.every(row => row.state === "Done"), "batch download");
        expect(app.local.table.select("batch-assets"), "downloaded folder");
        await clearQueue();
        await toggleConnection();
        expect(!app.connected, "disconnect");
        await browse(app.local, "..");
        app.password.setValue("loopback");
        await accept(toggleConnection(), "Connect");
        expect(app.local.path.endsWith("download") && app.connected, "last folders");
        await visit(selectedSite().bookmarks.Home);
        expect(app.local.path === startFolders.local && app.remote.path === startFolders.remote, "bookmark");
        await accept(removeBookmark("Home"), "Delete");
        expect(!Object.keys(selectedSite().bookmarks).length, "removed bookmark");
        await toggleConnection();
        await accept(deleteSite(), "Delete");
        expect(!sites.list.length, "removed site");
        // Fail only the final listing. The queue must keep the actual transfer result.
        const desktop = execute;
        try {
            for (const states of [["Done"], ["Done", "Failed"], ["Canceled"], ["Failed"]]) {
                const lost = states.length === 1 && states[0] === "Failed";
                app.connected = true;
                transfers.rows = [];
                execute = async request => {
                    if (request.kind === "browse") throw lost ? disconnected : "Operation failed.";
                    if (request.kind === "transfer") {
                        const state = states[Number(request.job.name)];
                        if (state === "Canceled") throw "Canceled";
                        if (state === "Failed") throw "Operation failed.";
                        return { status: "done", bytes: 1 };
                    }
                };
                const rows = states.map((_, i) => ({ name: String(i), size: 1, directory: false }));
                await work(() => startQueue(rows, true));
                const message = app.status.elem.textContent;
                const count = states.filter(state => state === "Done").length;
                expect(message.includes(count + " / " + states.length), "completion count");
                expect(message.includes(tx(lost ? disconnected : "Could not refresh the folder.")), "listing error");
                expect(!states.includes("Failed") || message.includes(tx("failed")), "failure retained");
                expect(!states.includes("Canceled") || message.includes(tx("Canceled")), "cancel retained");
                expect(app.connected !== lost, "connection state");
            }
            // A changed server key: only a yes to the question sends it back, a no says that the connection is blocked.
            app.connected = false;
            const question = "CHANGED SHA256:old SHA256:new";
            const approvals = [];
            execute = async request => {
                if (request.kind !== "connect") return [];
                approvals.push(request.approval);
                if (request.approval !== question) throw question;
                return { path: "/", skipped: 0, entries: [] };
            };
            app.protocol.setValue("sftp");
            app.host.setValue("127.0.0.1");
            app.username.setValue("test");
            await accept(toggleConnection(), "Cancel");
            expect(app.status.elem.textContent === tx("The server key changed. Connection blocked.") && !app.connected, "blocked key");
            await accept(toggleConnection(), "Trust the new key");
            expect(app.connected && approvals.length === 3 && approvals[2] === question, "new key");
            // The second download loses the connection: the first file is there, so the local pane reads it.
            app.connected = true;
            transfers.rows = [];
            let shown = 0;
            execute = async request => {
                if (request.kind === "browse" && !request.remote) shown++;
                if (request.kind === "browse") return desktop(request);
                if (request.kind === "transfer" && request.job.name === "1") throw disconnected;
                return { status: "done", bytes: 1 };
            };
            await work(() => startQueue(["0", "1", "2"].map(name => ({ name, size: 1, directory: false })), false));
            expect(shown === 1, "local files after a lost connection");
            expect(app.status.elem.textContent.includes(tx(disconnected)) && !app.connected, "lost connection");
            expect(transfers.rows.map(row => row.state).join() === "Done,Failed,Waiting", "states after a lost connection");
        } finally {
            execute = desktop;
        }
        await window.__TAURI__.event.emit("check-done", "pass");
    } catch (error) {
        await window.__TAURI__.event.emit("check-done", String(error));
    }
})();

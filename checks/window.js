/* Bismillah */

/*
window.js — Ozden FTP v0.2
Run one upload and one download through the real desktop bridge.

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
        const name = "örnek.bin";
        expect(app.local.table.select(name), "local listing");
        app.host.setValue("127.0.0.1");
        app.port.setValue(String(window.testPort));
        app.username.setValue("test");
        app.password.setValue("loopback");
        app.protocol.setValue("ftp");
        const accept = async function (pending, label) {
            await wait();
            const confirm = [...document.querySelectorAll('[role="dialog"] [role="button"]')]
                .find(button => button.textContent.trim() === tx(label));
            expect(confirm, "confirmation for " + label);
            confirm.click();
            await pending;
        };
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
        await browse(app.local, "download");
        expect(app.local.table.shownRows.length === 0, "empty local directory");
        await transfer(app.remote);
        expect(app.local.table.select(name), "download");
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
        await window.__TAURI__.event.emit("check-done", "pass");
    } catch (error) {
        await window.__TAURI__.event.emit("check-done", String(error));
    }
})();

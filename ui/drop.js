/* Bismillah */

/*
drop.js — Ozden Transfer v0.3
Panel drag gestures and desktop file drops onto the server pane.

Started Date: December 2026
Webpage: https://bug7a.github.io/

Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
Licensed under the Apache License, Version 2.0
SPDX-License-Identifier: Apache-2.0
*/

"use strict";

function insidePane(pane, x, y) {
    const rect = pane.panel.elem.getBoundingClientRect();
    return x >= rect.left && x < rect.right && y >= rect.top && y < rect.bottom;
}

function markDrop(pane, active) {
    pane.panel.boxShadow = active ? "inset 0 0 0 2px " + colors.blue : "none";
    pane.tools.color = active ? Alpha(colors.blue, 0.14) : "transparent";
}

function attachDrag(pane, destination) {
    const table = pane.table;
    let drag = null;

    function clear() {
        if (!drag) return;
        drag = null;
        markDrop(destination, false);
        paintPane(pane);
    }

    table.listenTo(table.elem, "pointerdown", (self, event) => {
        if (!app.connected || app.busy || event.button !== 0 || !event.isPrimary) return;
        const hit = table.getCellOfEvent(event);
        if (!hit) return;
        drag = { x: event.clientX, y: event.clientY, id: hit.row.id, moving: false };
    }, true);

    table.listenTo(window, "pointermove", (self, event) => {
        if (!drag || !event.isPrimary) return;
        if (!(event.buttons & 1) || app.busy) return clear();
        if (!drag.moving && Math.hypot(event.clientX - drag.x, event.clientY - drag.y) < 6) return;
        if (!drag.moving) {
            if (!table.getSelectedIds().includes(drag.id)) table.select(drag.id);
            drag.moving = true;
            pane.summary.plainText = selection(pane).length + " " + tx("selected") + " · " + tx("Drop on the other pane");
        }
        markDrop(destination, insidePane(destination, event.clientX, event.clientY));
    });
    table.listenTo(window, "pointerup", (self, event) => {
        if (!drag || !event.isPrimary) return;
        const send = drag.moving && insidePane(destination, event.clientX, event.clientY);
        clear();
        if (send) transfer(pane);
    }, true);
    table.listenTo(window, "pointercancel", clear);
    table.listenTo(window, "blur", clear);
    table.listenTo(window, "keydown", (self, event) => {
        if (event.key === "Escape") clear();
    });
}

function dropFiles(paths) {
    if (!paths.length || !app.connected || app.busy) return;
    return work(async () => {
        const entries = await execute({ kind: "dropped", paths });
        const accepted = await Dialog.confirm({ styleName, titleText: tx("Upload dropped items?"),
            messageText: entries.length + " " + tx("items") + " → " + app.host.getValue() + " · " + app.remote.path,
            confirmText: tx("Upload"), cancelText: tx("Cancel") });
        if (!accepted) return tx("Canceled");
        return startQueue(entries, true, paths);
    });
}

function enableDrops() {
    attachDrag(app.local, app.remote);
    attachDrag(app.remote, app.local);
    if (!window.__TAURI__?.webview) return;
    window.__TAURI__.webview.getCurrentWebview().onDragDropEvent(({ payload }) => {
        const position = payload.position;
        const over = app.connected && !app.busy && position &&
            insidePane(app.remote, position.x / devicePixelRatio, position.y / devicePixelRatio);
        markDrop(app.remote, over && payload.type !== "drop");
        if (over && payload.type === "drop") dropFiles(payload.paths);
    }).catch(() => note(tx("Desktop drop is unavailable."), true));
}

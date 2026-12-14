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

// The chip sits beside the pointer, not under it, so the rows below stay readable.
const GHOST_OFFSET = { x: 14, y: 10 };
const GHOST_MOTION = { duration: 180, easing: "cubic-bezier(0.2, 0.8, 0.2, 1)" };
const GHOST_NAME_WIDTH = 220;
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");

// A chip that follows the pointer: the dragged file, or the count with a second card behind it.
function createGhost(entries, x, y) {
    const first = entries[0];
    const many = entries.length > 1;
    const stack = "4px 4px 0 -1px " + colors.paper + ", 4px 4px 0 0 " + colors.line;
    const lift = "0 6px 18px " + Black(dark ? .5 : .16);
    let ghost = null;
    createIn(page, () => {
        ghost = HGroup({
            hug: 1, padding: [10, 6], gap: 8, align: "left center", color: colors.paper,
            border: 1, borderColor: colors.line, round: 6,
            css: { boxShadow: many ? stack + ", " + lift : lift, transformOrigin: "0 0" },
        });
            entryMark(first.name, first.directory);
            const text = many ? entries.length + " " + tx("items") : first.name;
            caption(text, { fontSize: 13, textColor: colors.text, ellipsis: 1, css: { maxWidth: GHOST_NAME_WIDTH + "px" } });
        endGroup();
    });
    ghost.zIndex = basic.zIndexAbove(page, 1000);
    moveGhost(ghost, x, y);
    if (!reducedMotion.matches) {
        ghost.elem.animate([{ opacity: 0, transform: "scale(0.85)" }, { opacity: 1, transform: "scale(1)" }], GHOST_MOTION);
    }
    return ghost;
}

function moveGhost(ghost, x, y) {
    ghost.left = x + GHOST_OFFSET.x;
    ghost.top = y + GHOST_OFFSET.y;
}

// Dropped on the other pane: it shrinks into the pointer. Let go anywhere else: it only fades.
function hideGhost(ghost, dropped) {
    if (reducedMotion.matches) return ghost.remove();
    const end = { opacity: 0, transform: dropped ? "scale(0.5)" : "scale(1)" };
    ghost.elem.animate([{ opacity: 1, transform: "scale(1)" }, end], { ...GHOST_MOTION, fill: "forwards" })
        .finished.then(() => ghost.remove(), () => ghost.remove());
}

function attachDrag(pane, destination) {
    const table = pane.table;
    let drag = null;

    function clear(dropped = false) {
        if (!drag) return;
        if (drag.ghost) hideGhost(drag.ghost, dropped);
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
            drag.ghost = createGhost(selection(pane), event.clientX, event.clientY);
        }
        const over = insidePane(destination, event.clientX, event.clientY);
        markDrop(destination, over);
        moveGhost(drag.ghost, event.clientX, event.clientY);
        drag.ghost.borderColor = over ? colors.blue : colors.line;
    });
    table.listenTo(window, "pointerup", (self, event) => {
        if (!drag || !event.isPrimary) return;
        const send = drag.moving && insidePane(destination, event.clientX, event.clientY);
        clear(send);
        if (send) transfer(pane);
    }, true);
    table.listenTo(window, "pointercancel", () => clear());
    table.listenTo(window, "blur", () => clear());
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

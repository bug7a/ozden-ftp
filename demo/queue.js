/* Bismillah */

/*
queue.js — Ozden FTP v0.3.4
Serial transfer queue and conflict handling for both panes.

Started Date: December 2026
Webpage: https://bug7a.github.io/

Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
Licensed under the Apache License, Version 2.0
SPDX-License-Identifier: Apache-2.0
*/

"use strict";

const transfers = {
    // WHY not 1: the app remembers the last canceled number. After a reload of the window, a new queue that counts
    // from 1 again would reach it, and that file would end as canceled before it starts.
    rows: [], current: null, running: false, canceled: false, nextId: Date.now(),
    upload: false, expanded: true, ignored: 0, policy: "ask",
};
const disconnected = "Connection lost. Reconnect to the server.";

function selection(pane) {
    const ids = new Set(pane.table.getSelectedIds());
    return pane.table.shownRows.filter(row => ids.has(row.id)).map(row => row.data);
}

function createQueue() {
    const view = transfers;
    view.bar = HGroup({ height: 40, shrink: 0, padding: [10, 0], gap: 8,
        align: "left center", css: { borderTop: rule }, color: colors.strip });
        view.expand = tool("down", "Show or hide transfers", () => {
            view.expanded = !view.expanded;
            paintQueue();
        });
        caption(tx("Transfers"), { bold: 1, textColor: colors.text });
        view.summary = caption("");
        view.speed = stretchLabel("", { textAlign: "right", textColor: colors.text });
        view.retry = SmartButton({ styleName, iconFile: lineIcon("refresh"),
            labelText: tx("Retry"), onClick: retryQueue });
        view.stop = SmartButton({ styleName, labelText: tx("Cancel"), onClick: stopQueue });
        view.clear = tool("clear", "Clear transfers", clearQueue);
    endGroup();
    view.table = DataTable({
        styleName, width: "100%", height: 118, shrink: 0, rowHeight: 28,
        style: { box: { border: 0, round: 0 }, titleRow: { height: 26 } },
        columns: [
            { key: "direction", title: tx("Direction"), width: 102 },
            { key: "path", title: tx("Name"), minWidth: 140 },
            { key: "amount", title: tx("Size"), align: "right", width: 190 },
            { key: "state", title: tx("Status"), width: 265 },
        ],
        paintCell: function (cell, value, row) {
            if (cell.column.key === "state") {
                cell.label.textColor = row.data.tint;
                cell.label.title = value;
            }
            if (cell.column.key === "path") cell.label.title = value;
        },
        onRowClick: (self, row) => note(row.data.path + " · " + row.data.state, row.data.failed),
    });
    view.bar.visible = 0;
    view.table.visible = 0;
}

function queueRow(item) {
    const job = item.job;
    let path = [...job.parents, job.name].join("/");
    if (job.directory) path += "/";
    if (job.saveAs) path += " → " + job.saveAs;
    let amount = job.directory ? "" : fileSize(item.size);
    let state = tx(item.state);
    let tint = colors.muted;
    if (item.state === "Done") tint = colors.green;
    if (item.state === "Transferring") {
        tint = colors.blue;
        if (!job.directory) {
            amount = fileSize(item.done) + " / " + fileSize(item.size);
            state += " · " + percentage(item) + "%";
        }
    }
    if (item.error) {
        state = tx(item.error);
        tint = colors.red;
    }
    return { id: job.id, direction: tx(job.upload ? "Upload" : "Download"), path,
        amount, state, tint, failed: Boolean(item.error) };
}

function percentage(item) {
    return item.size > 0 ? Math.min(100, Math.floor(100 * item.done / item.size)) : 0;
}

function canRetry(item) {
    return ["Failed", "Canceled", "Waiting"].includes(item.state);
}

function paintQueue() {
    const view = transfers;
    if (!view.bar) return;
    const count = view.rows.length;
    view.bar.visible = count ? 1 : 0;
    view.table.visible = count && view.expanded ? 1 : 0;
    if (!count) return;
    view.expand.setIcon(lineIcon(view.expanded ? "down" : "right"));
    const failed = view.rows.filter(row => row.state === "Failed").length;
    const skipped = view.rows.filter(row => row.state === "Skipped").length + view.ignored;
    const completed = view.rows.filter(row => row.state === "Done").length;
    let summary = completed + " / " + count;
    if (skipped) summary += " · " + skipped + " " + tx("skipped");
    if (failed) summary += " · " + failed + " " + tx("failed");
    view.summary.plainText = summary;
    view.retry.visible = !view.running && view.rows.some(canRetry) ? 1 : 0;
    view.retry.setEnabled(app.connected && !app.busy ? 1 : 0);
    view.stop.visible = view.running ? 1 : 0;
    view.stop.setEnabled(view.canceled ? 0 : 1);
    view.clear.visible = view.running ? 0 : 1;
    view.clear.setEnabled(app.busy ? 0 : 1);
    if (!view.running) view.speed.plainText = "";
}

function reportBytes(item, done, offset = 0) {
    if (item !== transfers.current || transfers.canceled) return;
    item.done = done;
    if (offset > 0 && done === offset) item.start = performance.now();
    const elapsed = (performance.now() - item.start) / 1000;
    if (elapsed > 0.2 && done > offset) {
        const rate = (done - offset) / elapsed;
        const remaining = Math.ceil(Math.max(0, item.size - done) / rate);
        const time = Math.floor(remaining / 60) + ":" + String(remaining % 60).padStart(2, "0");
        transfers.speed.plainText = fileSize(rate) + tx("/s") + " · " + tx("Remaining") + " " + time;
    }
    app.progress.width = percentage(item) + "%";
    transfers.table.updateRow(queueRow(item));
}

function chooseConflict(item, result) {
    const stamp = value => value ? dateFormat.format(value * 1000) : "—";
    return new Promise(resolve => {
        let choice;
        let apply;
        let answer;
        Dialog({
            styleName, titleText: tx("File exists"), width: 460,
            messageText: queueRow(item).path + "\n" + tx("Source") + " · " + stamp(result.source) +
                "\n" + tx("Destination") + " · " + stamp(result.destination),
            content: function () {
                choice = SelectBox({ styleName, width: "100%", value: "skip", searchable: 0,
                    ariaLabel: tx("Action"), options: [
                        { value: "skip", label: tx("Skip") },
                        { value: "rename", label: tx("Save as") },
                        { value: "newer", label: tx("Only if newer"), disabled: !result.source || !result.destination ? 1 : 0 },
                        { value: "replace", label: tx("Replace") },
                    ],
                    onChange: self => apply.setEnabled(self.value === "rename" ? 0 : 1),
                });
                apply = CheckBox({ styleName, labelText: tx("Apply to remaining conflicts") });
            },
            buttons: [
                { key: "cancel", text: tx("Cancel queue"), type: "secondary" },
                { key: "ok", text: tx("Continue"), type: "primary", onClick: () => {
                    answer = choice.value;
                    if (apply.checked && answer !== "rename") transfers.policy = answer;
                } },
            ],
            onClose: () => resolve(answer),
        });
    });
}

function makeItem(entry, parents = [], external = null) {
    const job = {
        id: transfers.nextId++, name: entry.name, upload: transfers.upload, directory: entry.directory,
        saveAs: null, parents, external, policy: "ask",
    };
    return { job, size: entry.directory ? 0 : entry.size, done: 0, state: "Waiting" };
}

async function copyItem(item) {
    const job = item.job;
    job.policy = transfers.policy;
    while (!transfers.canceled) {
        item.start = performance.now();
        const result = await execute({ kind: "transfer", job }, ([done, offset]) => reportBytes(item, done, offset));
        if (result.status !== "conflict") return result;
        const choice = await chooseConflict(item, result);
        if (!choice) break;
        if (choice === "skip") return { status: "skipped" };
        if (choice === "rename") {
            const name = await Dialog.prompt({ styleName, titleText: tx("Save as"), value: job.saveAs || job.name,
                cancelText: tx("Cancel queue"), confirmText: tx("Save"),
                validate: value => validName(value) && value !== (job.saveAs || job.name) ? "" : tx("Choose a valid file name.") });
            if (!name) break;
            job.saveAs = name;
            job.policy = "ask";
        } else {
            job.policy = choice;
        }
    }
    transfers.canceled = true;
    throw "Canceled";
}

function finishItem(item, result) {
    item.state = result.status === "skipped" ? "Skipped" : "Done";
    if (result.status === "done") item.size = result.bytes;
    if (result.status !== "folder") return;
    transfers.ignored += result.skipped;
    const folder = [...item.job.parents, item.job.name];
    for (const entry of result.children) {
        transfers.rows.push(makeItem(entry, folder, item.job.external));
    }
    transfers.table.updateRows(transfers.rows.map(queueRow));
}

async function runQueue() {
    const view = transfers;
    view.running = true;
    view.canceled = false;
    view.policy = "ask";
    view.table.setRows(view.rows.map(queueRow));
    paintQueue();
    let warning = "";
    try {
        for (const item of view.rows) {
            if (!canRetry(item)) continue;
            if (view.canceled) {
                item.state = "Canceled";
                continue;
            }
            view.current = item;
            Object.assign(item, { state: "Transferring", done: 0, error: "" });
            view.speed.plainText = "";
            app.progress.width = "0%";
            view.table.updateRow(queueRow(item));
            view.table.scrollToRow(item.job.id);
            note(queueRow(item).path);
            try {
                finishItem(item, await copyItem(item));
            } catch (error) {
                const message = String(error.message || error);
                item.state = message === "Canceled" ? "Canceled" : "Failed";
                if (message === "Canceled") view.canceled = true;
                else item.error = message;
                if (message === disconnected) throw error;
            } finally {
                view.table.updateRow(queueRow(item));
                view.current = null;
                paintQueue();
            }
        }
        const destination = view.upload ? app.remote : app.local;
        warning = await refreshAfterWrite(destination);
    } catch (error) {
        // The connection is lost: the files that came before it are on this computer, so they are shown.
        if (!view.upload) await refreshAfterWrite(app.local);
        throw error;
    } finally {
        view.running = false;
        view.table.updateRows(view.rows.map(queueRow));
        paintQueue();
    }
    // A failed refresh adds context, it cannot change any transfer outcome.
    const failure = view.rows.find(row => row.error);
    const details = [tx("Transfers"), view.summary.elem.textContent];
    if (view.canceled) details.push(tx("Canceled"));
    if (warning) details.push(warning);
    else if (failure) details.push(failure.job.name, tx(failure.error));
    const message = details.join(" · ");
    if (failure || warning) throw new Error(message);
    return message;
}

async function startQueue(entries, upload, externalPaths = []) {
    if (!entries.length || !app.connected || !app.local.path) return;
    if (transfers.rows.some(canRetry) && !(await confirmAction("Discard unfinished transfers?",
        tx("The new queue replaces the old one."), "Continue"))) return tx("Canceled");
    await execute({ kind: "clearPartial" });
    Object.assign(transfers, {
        upload, pair: currentFolders(), server: JSON.stringify(endpoint()), expanded: true, ignored: 0,
    });
    transfers.rows = entries.map((entry, index) => makeItem(entry, [], externalPaths[index]));
    return runQueue();
}

function transfer(pane) {
    if (app.busy || !app.connected) return;
    const entries = selection(pane);
    if (entries.length) return work(() => startQueue(entries, !pane.remote));
}

function stopQueue() {
    if (!transfers.running || transfers.canceled) return;
    transfers.canceled = true;
    paintQueue();
    if (transfers.current) {
        window.__TAURI__.core.invoke("cancel_transfer", { id: transfers.current.job.id })
            .catch(() => note(tx("Cancel after this file"), true));
    }
}

function retryQueue() {
    return work(async () => {
        if (!app.connected || JSON.stringify(endpoint()) !== transfers.server) {
            throw new Error("Reconnect to the same server to retry.");
        }
        if (app.local.path !== transfers.pair.local || app.remote.path !== transfers.pair.remote) {
            const pair = transfers.pair;
            if (!(await Dialog.confirm({ styleName, titleText: tx("Return to the original folders?"),
                messageText: pair.local + "\n" + pair.remote, confirmText: tx("Continue"), cancelText: tx("Cancel") }))) {
                return tx("Canceled");
            }
            await visit(pair);
        }
        for (const item of transfers.rows.filter(canRetry)) {
            item.job.id = transfers.nextId++;
            item.state = "Waiting";
            item.error = "";
        }
        return runQueue();
    });
}

function clearQueue() {
    return work(async () => {
        if (transfers.rows.some(canRetry) && !(await confirmAction("Discard unfinished transfers?",
            tx("Partial downloads will be removed."), "Continue"))) return tx("Canceled");
        await execute({ kind: "clearPartial" });
        transfers.rows = [];
        transfers.table.clearRows();
        paintQueue();
    });
}

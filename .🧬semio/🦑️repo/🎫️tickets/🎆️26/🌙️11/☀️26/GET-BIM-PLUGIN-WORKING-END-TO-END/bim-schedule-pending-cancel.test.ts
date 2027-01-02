import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { schedulePendingCancelV1, type PendingCancelPorts } from "./bim-schedule-pending-cancel.ts";

const vectors = await Bun.file(import.meta.dir + "/bim-schedule-pending-cancel.vectors.json").json();

test("pending cancellation and retry agree with the SQLite temporal oracle", async () => {
    using db = new Database(":memory:");
    const oracle = db.query("SELECT ?1 AND NOT ?2 AND NOT ?3 AND ?4 AND ?5 = 1 AND ?6 AS accepted");
    for (const row of vectors.cases) {
        const before = { schedules: { doors: {} }, sheets: { paper: {} }, viewports: {} };
        const viewport = { sheet: "paper", view: "doors", position: { x: 90, y: 120 }, table: { width: 180, height: 0, columns: 1 } };
        const placed = { ...before, viewports: Object.fromEntries(Array.from({ length: row.commitWrites }, (_, i) => ["vp" + i, viewport])) };
        let arm = 0, cancelled = false, released = false, committed = false, reopened = false, clock = 0;
        const ports: PendingCancelPorts = {
            read: async () => reopened ? (row.reopenPreserves ? placed : before) : committed ? placed :
                cancelled && row.cancelWrites ? placed : before,
            arm: async () => { arm++; },
            move: async () => {},
            inspect: async () => arm === 1 && !cancelled ? (row.pending ? "pending" : "ready") :
                cancelled && released && arm === 1 ? (row.latePreview ? "ready" : "idle") :
                arm === 2 ? (row.retryReady ? "ready" : "pending") : "idle",
            cancel: async () => { cancelled = true; },
            releaseCancelled: async () => { released = true; },
            commit: async () => { committed = true; },
            reopen: async () => { reopened = true; },
            pause: async () => { clock += 10; },
            now: () => clock,
        };
        const oracleResult = oracle.get(...[row.pending, row.cancelWrites, row.latePreview, row.retryReady, row.commitWrites, row.reopenPreserves].map(Number)) as { accepted: number };
        expect(Boolean(oracleResult.accepted), row.name).toBe(row.expected);
        let accepted = true;
        try { await schedulePendingCancelV1(ports, vectors.scope, 30); } catch { accepted = false; }
        expect(accepted, row.name).toBe(row.expected);
    }
});

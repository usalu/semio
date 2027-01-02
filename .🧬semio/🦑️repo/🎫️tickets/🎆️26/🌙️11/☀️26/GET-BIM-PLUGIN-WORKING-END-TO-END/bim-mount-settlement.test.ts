import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, type BrowserActorActionResultV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { OperationCompletionRegistry } from "./🗑️generated/worker-mount-settlement/operation-completions.ts";
import { MountIngress } from "./bim-mount-ingress";
import { MountReceiver } from "./bim-mount-receiver";
import vectors from "./bim-mount-settlement.vectors.json";

const owner = {
    scope: { spaceId: "space", documentId: "document" },
    verifiedSurfaceId: "surface", appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,
    activationGeneration: "4", instanceId: 0, surfaceRevision: 7, actionSequence: 11,
} as const;
const started = { operationId: "29", generation: "3" };
const token = { receiver: 0, operation: 29n, generation: 3n, sequence: 2, attempt: 1 };
const reply: BrowserActorActionResultV1 = {
    ...owner, kind: "browser-actor-action-result", outcome: "guest-applied",
    started, mutationCount: 0, commit: null, hostEffects: [], historyPatches: [],
};
const signal = () => new AbortController().signal;
const flush = () => new Promise(resolve => setImmediate(resolve));

test("the tested Worker module is the reviewed staged object", () => {
    const root = join(import.meta.dirname, "🗑️generated", "worker-mount-settlement");
    const review = JSON.parse(readFileSync(join(root, "review.json"), "utf8"));
    expect(review.changes).toHaveLength(1);
    const [{ path, after }] = review.changes;
    expect(path.endsWith("/📤️turn-effects/operation-completions.ts")).toBe(true);
    expect(Bun.SHA256.hash(readFileSync(join(root, "operation-completions.ts")), "hex")).toBe(after);
    expect(readFileSync(join(root, "operation-completions.ts"))).toEqual(readFileSync(join(root, after)));
});

for (const row of vectors) test(row.name, async () => {
    using db = new Database(":memory:");
    const oracle = db.query(`
        SELECT MAX(value = 'reply') OVER frames AND MAX(value = 'ack') OVER frames AS ready
        FROM json_each(?1)
        WINDOW frames AS (ORDER BY CAST(key AS INTEGER) ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW)
    `).all(JSON.stringify(row.order)) as { ready: number }[];
    expect(oracle.map(step => Boolean(step.ready))).toEqual(row.ready);
    const registry = new OperationCompletionRegistry();
    const child = {}, ack = {};
    registry.started(child, owner, started);
    let ready = false;
    const settled = registry.waitForSettlement(child, owner, started, signal()).then(() => { ready = true; });
    for (const [index, command] of row.order.entries()) {
        switch (command) {
            case "reply": registry.markPosted(child, reply); break;
            case "wrong-reply": registry.markPosted(child, { ...reply, actionSequence: 12 }); break;
            case "terminal": registry.observe(child, token, ack); break;
            case "fault": registry.observe(child, token, ack, "outline action rejected"); break;
            case "ack": registry.confirm(child, ack); break;
            case "wrong-ack": registry.confirm(child, {}); break;
        }
        await flush();
        expect(ready).toBe(row.ready[index]!);
    }
    await settled;
    await expect(registry.waitForSettlement(child, owner, started, signal())).resolves.toBeUndefined();
});

test("unknown, replaced and cancelled owners cannot certify settlement", async () => {
    const registry = new OperationCompletionRegistry(), child = {}, ack = {};
    await expect(registry.waitForSettlement(child, owner, started, signal())).rejects.toThrow("unavailable");
    registry.started(child, owner, started);
    await expect(registry.waitForSettlement({}, owner, started, signal())).rejects.toThrow("unavailable");
    await expect(registry.waitForSettlement(child, { ...owner, actionSequence: 12 }, started, signal())).rejects.toThrow("unavailable");
    await expect(registry.waitForSettlement(child, owner, { ...started, generation: "4" }, signal())).rejects.toThrow("unavailable");
    const abort = new AbortController();
    const pending = registry.waitForSettlement(child, owner, started, abort.signal);
    await expect(registry.waitForSettlement(child, owner, started, signal())).rejects.toThrow("already waiting");
    abort.abort(Error("pane operation wait cancelled"));
    await expect(pending).rejects.toThrow("pane operation wait cancelled");
    const retried = registry.waitForSettlement(child, owner, started, signal());
    registry.observe(child, token, ack);
    registry.markPosted(child, reply);
    registry.confirm(child, ack);
    await expect(retried).resolves.toBeUndefined();
});

for (const outcome of ["retirement", "rejected-reply"]) test(outcome + " does not settle a pane operation", async () => {
    const registry = new OperationCompletionRegistry(), child = {};
    registry.started(child, owner, started);
    const pending = registry.waitForSettlement(child, owner, started, signal());
    if (outcome === "retirement") registry.close();
    else registry.markPosted(child, { ...reply, outcome: "rejected", started: undefined });
    await expect(pending).rejects.toThrow("retired");
    await expect(registry.waitForSettlement(child, owner, started, signal())).rejects.toThrow("unavailable");
});

test("same-ID reopening waits for the real completion registry before accepting new paint", async () => {
    const registry = new OperationCompletionRegistry(), child = {}, ack = {};
    const receiver = new MountReceiver("session", async mount => {
        expect(mount).toEqual(initial);
        await registry.waitForSettlement(child, owner, started, signal());
    });
    const tokens = ["first", "independent", "second"];
    const sender = new MountIngress("session", () => tokens.shift()!,
        async event => structuredClone(await receiver.receive(structuredClone(event))));
    const initial = await sender.mount("plan", "canvas");
    const other = await sender.mount("section", "canvas");
    expect(receiver.paint(initial, 7)).toBe(true);
    expect(receiver.paint(other, 7)).toBe(true);
    registry.started(child, owner, started);
    let closed = false;
    const close = sender.close("plan", async () => true).then(value => { closed = value; });
    await flush();
    expect(receiver.admits(initial, 7)).toBe(false);
    expect(receiver.admits(other, 7)).toBe(true);
    await expect(sender.mount("plan", "canvas")).rejects.toThrow("unavailable");
    registry.observe(child, token, ack);
    registry.markPosted(child, reply);
    await flush();
    expect(closed).toBe(false);
    registry.confirm(child, ack);
    await close;
    expect(closed).toBe(true);
    const reopened = await sender.mount("plan", "canvas");
    expect(reopened.sequence).toBe(3);
    expect(receiver.paint(initial, 7)).toBe(false);
    expect(receiver.admits(reopened, 7)).toBe(false);
    expect(receiver.paint(reopened, 7)).toBe(true);
    expect(receiver.admits(reopened, 7)).toBe(true);
    expect(receiver.admits(other, 7)).toBe(true);
});

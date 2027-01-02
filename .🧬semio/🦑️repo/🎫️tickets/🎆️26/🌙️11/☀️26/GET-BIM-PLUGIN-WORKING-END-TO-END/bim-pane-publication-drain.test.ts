import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";

const generated = new URL("./🗑️generated/", import.meta.url);
function frozen(layer: string, pin: string, suffix: string): string {
    const dir = new URL(layer + "/", generated);
    const bytes = readFileSync(new URL("review.json", dir));
    expect(Bun.SHA256.hash(bytes, "hex")).toBe(pin);
    const row = JSON.parse(bytes.toString()).changes.find((entry: { path: string }) => entry.path.endsWith(suffix));
    const source = readFileSync(new URL(row.after, dir));
    expect(Bun.SHA256.hash(source, "hex")).toBe(row.after);
    return source.toString();
}
const compile = (source: string) => "data:text/javascript;base64," +
    Buffer.from(new Bun.Transpiler({ loader: "ts" }).transformSync(source)).toString("base64");
const review = "fe75c6d497fadeaa34f73620fcc31ab4c97479f4ba3460f4138a21d42cfde0d6";
const sourceLayer = "bim-pane-publication-drain-stage";
const composedLayer = "schedule-outline-disabled-pane-lifecycle";
const composedReview = "3fa552feb103b461d9f9c27e28a212f4bcaab9c8c3637bd81e1b8c6aee39dd69";
const event = { session: "session", windowId: "plan", kind: "plan", incarnation: "old", type: "mount", sequence: 1 };
const closing = { ...event, type: "close", sequence: 2 };
const flush = () => new Promise(resolve => setTimeout(resolve, 0));

async function setup() {
    const mount = frozen(composedLayer, composedReview, "worker-wire/🪟️mount/🟦️.ts");
    const mountModule = compile(mount.replace(/^import [^\n]+/, 'const parseBrowserActorUiPatchResultV1 = () => { throw Error("not used"); };'));
    const staged = frozen(composedLayer, composedReview, "🗃️state/mount-action-reservations.ts");
    const { ActionReservations } = await import(compile(staged.replace(/from "[^"]+"/, "from " + JSON.stringify(mountModule))));
    const actor = {};
    let settled = 0;
    let finishOperation!: () => void;
    const job = new Promise<void>(resolve => { finishOperation = resolve; });
    const reservations = new ActionReservations(event.session, actor, async () => { settled++; }, () => job);
    await reservations.receiver.receive(event);
    expect(reservations.receiver.paint(event, 1)).toBe(true);
    const owner = {};
    const action = reservations.reserve(actor, owner, { mount: event, revision: 1 });
    expect(action).not.toBeNull();
    return { actor, reservations, action, owner, finishOperation, settled: () => settled };
}

test("exact mount close waits for both operation and renderer receipt", async () => {
    const s = await setup();
    expect(() => s.action.holdPublication({})).toThrow("Mount publication mismatch");
    const receipt = s.action.holdPublication(s.owner);
    expect(() => s.action.holdPublication(s.owner)).toThrow("Mount publication mismatch");
    const operation = s.action.started(s.owner, {});
    const close = s.reservations.receiver.receive(closing);
    expect(s.reservations.reserve(s.actor, {}, { mount: event, revision: 1 })).toBeNull();
    s.finishOperation();
    await operation;
    await flush();
    expect(s.settled()).toBe(0);
    receipt(true);
    receipt(false);
    await expect(close).resolves.toEqual(closing);
    expect(s.settled()).toBe(1);
});

test("receipt can resolve first while close still waits on the operation", async () => {
    const s = await setup();
    const receipt = s.action.holdPublication(s.owner);
    const operation = s.action.started(s.owner, {});
    const close = s.reservations.receiver.receive(closing);
    receipt(true);
    await flush();
    expect(s.settled()).toBe(0);
    s.finishOperation();
    await operation;
    await expect(close).resolves.toEqual(closing);
});

test("unconfirmed earlier receipt poisons only its exact mount", async () => {
    const s = await setup();
    const receipt = s.action.holdPublication(s.owner);
    s.action.noJob(s.owner);
    receipt(false);
    expect(s.reservations.reserve(s.actor, {}, { mount: event, revision: 1 })).toBeNull();
    const other = { ...event, windowId: "other" };
    await s.reservations.receiver.receive(other);
    await expect(s.reservations.receiver.receive({ ...other, sequence: 2, type: "close" })).resolves.toMatchObject({ windowId: "other" });
    await expect(s.reservations.receiver.receive(closing)).rejects.toThrow("Mount publication unconfirmed");
    await expect(s.reservations.receiver.receive(closing)).rejects.toThrow("Mount publication unconfirmed");
    expect(s.settled()).toBe(1);
});

test("dispatch takes the exact hold before await and transfers completion through receipt authority", () => {
    const dispatch = frozen(sourceLayer, review, "🎯️action-dispatch/🟦️.ts");
    const hold = dispatch.indexOf("mountPublication = reservation.holdPublication(request)");
    expect(hold).toBeGreaterThan(0);
    expect(hold).toBeLessThan(dispatch.indexOf("await this.dispatchAdmitted(request, hold, tracked)"));
    expect(dispatch).toContain("publicationReceipts.begin(child, raw, clientInstanceId, receiptHold)");
    expect(dispatch).toContain("finally { finishMount(confirmed); }");
    expect(dispatch).toContain("if (!publicationTransferred) mountPublication?.(safelyRejected);");
    expect(dispatch).toContain("mountAuthorityEnabled = false");
    expect(() => compile(dispatch)).not.toThrow();
});

test("SQLite independently models both-order completion and explicit failure", () => {
    using db = new Database(":memory:");
    db.exec("CREATE TABLE state (operation INTEGER CHECK(operation IN (0, 1)), receipt INTEGER CHECK(receipt IN (0, 1))); INSERT INTO state VALUES (0, NULL)");
    const state = db.query("SELECT CASE WHEN receipt = 0 THEN 'refused' WHEN operation = 1 AND receipt = 1 THEN 'settled' ELSE 'waiting' END AS status FROM state");
    for (const [first, second, result] of [["operation", "ack", "settled"], ["ack", "operation", "settled"], ["operation", "failure", "refused"]]) {
        db.exec("UPDATE state SET operation = 0, receipt = NULL");
        const signals = { operation: "operation = 1", ack: "receipt = 1", failure: "receipt = 0" };
        db.exec("UPDATE state SET " + signals[first as keyof typeof signals]);
        expect(state.get()).toEqual({ status: "waiting" });
        db.exec("UPDATE state SET " + signals[second as keyof typeof signals]);
        expect(state.get()).toEqual({ status: result });
    }
});

async function publicationAuthority() {
    const sourceReceipt = new URL("./🗑️generated/bim-candidate-source-1625.json", import.meta.url);
    const review = readFileSync(sourceReceipt);
    expect(Bun.SHA256.hash(review, "hex")).toBe("94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
    const path = JSON.parse(review.toString()).root + "/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/publication-receipts.ts";
    const source = readFileSync(path, "utf8");
    expect(Bun.SHA256.hash(source, "hex")).toBe("e42585841098d9f9391ac1d9e573c4ec56095d6c63aa937a670e7f610d87b7f9");
    const protocol = frozen(composedLayer, composedReview, "🎯️action-handoff/🟦️.ts");
    const matcher = protocol.match(/function browserActorActionOwnerMatchesV1\([\s\S]+?\n\}/)?.[0];
    expect(matcher).toBeDefined();
    return import(compile(source.replace(/^import [^\n]+/, () => matcher!)));
}

test("actual publication receipt checks exact client, pane action, posting, and timeout", async () => {
    const { ActorPublicationReceiptsV1, ACTOR_PUBLICATION_RECEIPT_TIMEOUT_MS_V1 } = await publicationAuthority();
    const scope = { spaceId: "s", documentId: "d" };
    const owner = { scope, verifiedSurfaceId: "plan", appChannelVersion: 29, activationGeneration: "4", instanceId: 3, surfaceRevision: 2, actionSequence: 6 };
    const child = {};
    let now = 0;
    let timer: (() => void) | undefined;
    const tracker = new ActorPublicationReceiptsV1(4, { now: () => now, after: (callback: () => void) => {
        timer = callback;
        return () => { if (timer === callback) timer = undefined; };
    } });
    const first = await setup();
    const finish = first.action.holdPublication(first.owner);
    first.action.noJob(first.owner);
    const close = first.reservations.receiver.receive(closing);
    tracker.begin(child, owner, "c", { finish });
    const ack = { ...owner, status: "applied", clientInstanceId: "c" };
    expect(tracker.receive(child, ack)).toBe(false);
    tracker.posted(child, { ...owner, outcome: "applied" }, "c");
    expect(tracker.receive({}, ack)).toBe(false);
    expect(tracker.receive(child, { ...ack, clientInstanceId: "other" })).toBe(false);
    expect(tracker.receive(child, { ...ack, verifiedSurfaceId: "other" })).toBe(false);
    await flush();
    expect(first.settled()).toBe(0);
    expect(tracker.receive(child, ack)).toBe(true);
    expect(tracker.receive(child, ack)).toBe(false);
    await expect(close).resolves.toEqual(closing);

    const second = await setup();
    const expire = second.action.holdPublication(second.owner);
    second.action.noJob(second.owner);
    const closeAfterExpiry = second.reservations.receiver.receive(closing);
    tracker.begin(child, owner, "c", { finish: expire });
    tracker.posted(child, { ...owner, outcome: "applied" }, "c");
    now += ACTOR_PUBLICATION_RECEIPT_TIMEOUT_MS_V1;
    timer?.();
    await expect(closeAfterExpiry).rejects.toThrow("Mount publication unconfirmed");
    expect(second.settled()).toBe(0);
    expect(tracker.receive(child, ack)).toBe(false);
});

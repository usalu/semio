import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import { VIEWS } from "@teaching/staffage";
import schema from "../../🔨️modules/💾️persistence/🧬️schema/🔣️.json";
import { ArchiveStore, BASE_KEY, EVENT_PREFIX, STORAGE_KEY, memoryStorage, type StorageArea } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { JOURNAL_LIMIT, type ArchiveJournal, type JournalHead } from "../../🔨️modules/💾️persistence/🗄️journal/🟦️.ts";

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

describe("transactional bounded archive events", () => {
  it("keeps independent events across interleaved snapshot writes and reopening", () => {
    const shared = memoryStorage(); let interleave: (() => void) | undefined;
    const one: StorageArea = { journal: shared.journal, get length() { return shared.length; }, key: (index) => shared.key(index), getItem: (key) => shared.getItem(key), removeItem: (key) => shared.removeItem(key), setItem: (key, value) => { if (key === STORAGE_KEY && interleave) { const call = interleave; interleave = undefined; call(); } shared.setItem(key, value); } };
    const first = new ArchiveStore(one, VIEWS), second = new ArchiveStore(shared, VIEWS);
    interleave = () => second.dispatch({ type: "favorite-added", asset: "cyclist" });
    first.dispatch({ type: "favorite-added", asset: "walking-commuter" });
    first.reload(); second.reload();
    for (const store of [first, second, new ArchiveStore(shared, VIEWS)]) expect(new Set(store.getSnapshot().favorites)).toEqual(new Set(["walking-commuter", "cyclist"]));
    const ajv = new Ajv(); ajv.addSchema(schema);
    const validate = ajv.getSchema("semio.staffage.archive-event/v1")!;
    const checkpoint = ajv.getSchema("semio.staffage.archive-event/v1#/$defs/Checkpoint")!;
    expect(shared.journal.history).toHaveLength(2);
    for (const record of shared.journal.history) expect(validate(record)).toBe(true);
    expect(checkpoint(shared.journal.read(first.getSnapshot()))).toBe(true);
  });
  it("retries volatile local events without discarding remote edits", () => {
    const shared = memoryStorage(); let blocked = true;
    const journal: ArchiveJournal = { read: (seed) => shared.journal.read(seed), commit: (seed, event) => { if (blocked) throw new Error("quota"); return shared.journal.commit(seed, event); } };
    const flaky: StorageArea = { journal, getItem: (key) => shared.getItem(key), removeItem: (key) => shared.removeItem(key), setItem: (key, value) => shared.setItem(key, value) };
    const first = new ArchiveStore(flaky, VIEWS), second = new ArchiveStore(shared, VIEWS);
    first.dispatch({ type: "favorite-added", asset: "walking-commuter" });
    expect(first.mode).toBe("volatile");
    second.dispatch({ type: "favorite-added", asset: "cyclist" });
    blocked = false; first.reload(); second.reload();
    expect(first.mode).toBe("durable");
    for (const store of [first, second, new ArchiveStore(shared, VIEWS)]) expect(new Set(store.getSnapshot().favorites)).toEqual(new Set(["walking-commuter", "cyclist"]));
  });
  it("keeps independent placement edits in commit order", () => {
    const shared = memoryStorage(), first = new ArchiveStore(shared, VIEWS), second = new ArchiveStore(shared, VIEWS);
    const placement = { id: "p1", asset: "park-bench", xM: 1, zM: 0, yawDeg: 0, pick: null, offsetS: 0, mirrored: false, startS: 0, durationS: null, speed: 1, loop: true, holdS: null };
    first.dispatch({ type: "placement-added", placement });
    second.dispatch({ type: "placement-changed", id: "p1", patch: { xM: 3 } });
    first.dispatch({ type: "placement-changed", id: "p1", patch: { yawDeg: 45 } });
    first.reload(); second.reload();
    for (const store of [first, second, new ArchiveStore(shared, VIEWS)]) expect(store.getSnapshot().playground.placements[0]).toMatchObject({ xM: 3, yawDeg: 45 });
  });
  it("bounds retained events and preserves the checkpoint across reopening", () => {
    const shared = memoryStorage(), first = new ArchiveStore(shared, VIEWS);
    for (let i = 0; i < JOURNAL_LIMIT + 25; i++) first.dispatch({ type: "favorite-added", asset: `asset-${i}` });
    expect(shared.journal.history).toHaveLength(JOURNAL_LIMIT);
    expect(shared.journal.history[0]!.revision).toBe(26);
    expect(new ArchiveStore(shared, VIEWS).getSnapshot().favorites).toHaveLength(JOURNAL_LIMIT + 25);
  });
  it("waits for async hydration and does not apply an in-flight edit twice", async () => {
    const shared = memoryStorage(); let complete: (() => void) | undefined;
    const journal: ArchiveJournal = { read: async (seed) => shared.journal.read(seed), commit: (seed, event) => new Promise<JournalHead>((resolve) => { const result = shared.journal.commit(seed, event); complete = () => resolve(result); }) };
    const wrapped: StorageArea = { journal, getItem: (key) => shared.getItem(key), setItem: (key, value) => shared.setItem(key, value), removeItem: (key) => shared.removeItem(key) };
    const first = new ArchiveStore(wrapped, VIEWS);
    expect(first.ready).toBe(false);
    first.dispatch({ type: "placement-added", placement: { id: "p1", asset: "park-bench", xM: 1, zM: 0, yawDeg: 0, pick: null, offsetS: 0, mirrored: false, startS: 0, durationS: null, speed: 1, loop: true, holdS: null } });
    expect(first.mode).toBe("volatile"); await tick();
    expect(first.ready).toBe(true);
    first.reload(); complete!(); await tick(); await tick();
    expect(first.getSnapshot().playground.placements.map((entry) => entry.id)).toEqual(["p1"]);
    expect(first.mode).toBe("durable");
  });
  it("retires old event keys only after the checkpoint initializes", async () => {
    const shared = memoryStorage();
    shared.setItem(STORAGE_KEY, JSON.stringify({ version: 1, state: { preferences: { language: "de" }, favorites: ["cyclist"] } }));
    shared.setItem(BASE_KEY, "old-base"); shared.setItem(`${EVENT_PREFIX}old`, "old-event");
    const refusing: StorageArea = { journal: { read: () => { throw new Error("blocked"); }, commit: () => { throw new Error("blocked"); } }, getItem: (key) => shared.getItem(key), setItem: (key, value) => shared.setItem(key, value), removeItem: (key) => shared.removeItem(key), get length() { return shared.length; }, key: (index) => shared.key(index) };
    const blocked = new ArchiveStore(refusing, VIEWS); expect(blocked.ready).toBe(false); await tick();
    expect(shared.getItem(`${EVENT_PREFIX}old`)).toBe("old-event");
    const ready = new ArchiveStore(shared, VIEWS); await tick();
    expect(ready.ready).toBe(true); expect(shared.getItem(BASE_KEY)).toBeNull(); expect(shared.getItem(`${EVENT_PREFIX}old`)).toBeNull();
    expect(ready.getSnapshot().favorites).toEqual(["cyclist"]);
  });

});

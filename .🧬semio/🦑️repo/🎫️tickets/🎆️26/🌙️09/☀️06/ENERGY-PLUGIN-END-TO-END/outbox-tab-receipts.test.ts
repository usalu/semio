import { expect, test } from "bun:test";
import { resolve } from "node:path";
import fixture from "./outbox-tab-recovery.fixture.json";
import { recoveryIndexedDbV1 } from "./recovery-idb-fixture.ts";
import { durableOutbox, OUTBOX_DATABASE_NAME, OUTBOX_STORE } from "./🗑️generated/outbox-tab-receipts/owner.ts";
const { IndexedDbDouble } = await import(resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts"));

const edit = (id: string) => ({ id, dependencies: [], payload: id });
const lockSet = () => {
  const held = new Set<string>();
  return {
    async request(name: string, run: () => Promise<void>) { held.add(name); try { await run(); } finally { held.delete(name); } },
    async query() { return { held: [...held].map(name => ({ name })) }; },
  };
};

test("exact inserts preserve adopted and duplicate foreign drafts", async () => {
  const db = new IndexedDbDouble(), box = durableOutbox({ factory: db.factory, locks: lockSet() as never });
  const abandoned = box.writer(fixture.scope);
  abandoned.append([edit(fixture.abandoned)]); await abandoned.settled(); await abandoned.close();
  const other = box.writer(fixture.scope);
  other.append([edit(fixture.other)]); await other.settled();
  const current = box.writer(fixture.scope);
  expect((await current.adopt()).map(row => row.id)).toEqual([fixture.abandoned]);
  current.append([edit(fixture.other), edit(fixture.current)]); await current.settled();
  await current.discardOwn();
  expect(db.rows(OUTBOX_DATABASE_NAME, OUTBOX_STORE).map(row => row.id)).toEqual(fixture.expectedRetained);
  expect(() => current.append([edit("after-freeze")])).toThrow("outbox.writer-frozen");
  await current.close(); await other.close();
});

test("freeze rejects later work and joins an already queued append", async () => {
  const db = new IndexedDbDouble(), entered = Promise.withResolvers<void>(), grant = Promise.withResolvers<void>();
  const locks = { async request(_name: string, run: () => Promise<void>) { entered.resolve(); await grant.promise; await run(); }, async query() { return { held: [] }; } };
  const writer = durableOutbox({ factory: db.factory, locks: locks as never }).writer(fixture.scope);
  writer.append([edit(fixture.current)]); await entered.promise;
  const cut = writer.discardOwn();
  const closing = writer.close();
  expect(() => writer.append([edit("after-freeze")])).toThrow("outbox.writer-frozen");
  let done = false; void cut.then(() => { done = true; }); await Promise.resolve();
  expect(done).toBe(false);
  grant.resolve(); await cut; await closing;
  expect(db.rows(OUTBOX_DATABASE_NAME, OUTBOX_STORE)).toHaveLength(0);
});

test("pinned records fail closed with the row intact", async () => {
  const db = new IndexedDbDouble(), blobs = { pin: async () => {}, acknowledge: async () => ({ released: 1, retained: 0 }) };
  const writer = durableOutbox({ factory: db.factory, locks: lockSet() as never, blobs: blobs as never }).writer(fixture.scope);
  writer.append([{ ...edit(fixture.current), blobs: [{ hash: "blob", mediaType: "application/octet-stream", bytes: new Uint8Array([1]) }] }]);
  await writer.settled();
  await expect(writer.discardOwn()).rejects.toThrow("outbox.pinned-unsupported");
  expect(db.rows(OUTBOX_DATABASE_NAME, OUTBOX_STORE).map(row => row.id)).toEqual([fixture.current]);
  await writer.close();
});

test("failed pending append cannot become a successful cut", async () => {
  const db = new IndexedDbDouble(), blobs = { pin: async () => { throw new Error("offline"); } };
  const writer = durableOutbox({ factory: db.factory, locks: lockSet() as never, blobs: blobs as never }).writer(fixture.scope);
  writer.append([{ ...edit(fixture.current), blobs: [{ hash: "blob", mediaType: "application/octet-stream", bytes: new Uint8Array([1]) }] }]);
  await writer.settled();
  await expect(writer.discardOwn()).rejects.toThrow("outbox.writer-unsettled");
  expect(() => writer.append([edit("after-freeze")])).toThrow("outbox.writer-frozen");
  await writer.close();
});

test("a writer without a lease cannot cut", async () => {
  const db = new IndexedDbDouble(), writer = durableOutbox({ factory: db.factory }).writer(fixture.scope);
  writer.append([edit(fixture.current)]); await writer.settled();
  await expect(writer.discardOwn()).rejects.toThrow("outbox.writer-lock-required");
  expect(db.rows(OUTBOX_DATABASE_NAME, OUTBOX_STORE).map(row => row.id)).toEqual([fixture.current]);
  await writer.close();
});

test("receipt overflow refuses the cut rather than forgetting entries", async () => {
  const db = new IndexedDbDouble(), writer = durableOutbox({ factory: db.factory, locks: lockSet() as never }).writer(fixture.scope);
  writer.append(Array.from({ length: 4097 }, (_, index) => edit(`row-${index}`)));
  await writer.settled();
  await expect(writer.discardOwn()).rejects.toThrow("outbox.receipt-overflow");
  expect(db.rows(OUTBOX_DATABASE_NAME, OUTBOX_STORE)).toHaveLength(4097);
  await writer.close();
});

test("v1 fake IndexedDB compares the full receipt before deletion", async () => {
  const { IDBFactory } = await recoveryIndexedDbV1(), factory = new IDBFactory();
  const writer = durableOutbox({ factory, locks: lockSet() as never }).writer(fixture.scope);
  writer.append([edit(fixture.current), edit("owner-changed")]); await writer.settled();
  const opening = factory.open(OUTBOX_DATABASE_NAME, 1);
  const db = await new Promise<IDBDatabase>((resolve, reject) => { opening.onsuccess = () => resolve(opening.result); opening.onerror = () => reject(opening.error); });
  const update = db.transaction(OUTBOX_STORE, "readwrite"), store = update.objectStore(OUTBOX_STORE), all = store.getAll();
  all.onsuccess = () => { const changed = all.result.find(row => row.id === "owner-changed"); store.put({ ...changed, writer: "other-owner" }); };
  await new Promise<void>((resolve, reject) => { update.oncomplete = () => resolve(); update.onabort = () => reject(update.error); });
  await expect(writer.discardOwn()).rejects.toThrow("outbox.receipt-changed");
  const read = db.transaction(OUTBOX_STORE, "readonly").objectStore(OUTBOX_STORE).getAll();
  const rows = await new Promise<any[]>((resolve, reject) => { read.onsuccess = () => resolve(read.result); read.onerror = () => reject(read.error); });
  expect(rows.map(row => row.id)).toEqual([fixture.current, "owner-changed"]);
  expect(rows[1].writer).toBe("other-owner");
  await writer.close(); db.close();
});

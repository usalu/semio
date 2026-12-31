import { expect, test } from "bun:test";
import Ajv from "ajv";
import { durableOutbox } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🗄️durable/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🗄️durable/🧬️schema/pin-journal.json";
import { browserBlobStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import blobLaw from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🧫️fixtures/🔣️.json";
import law from "./outbox-pin-journal.json";
import { recoveryIndexedDbV1 } from "./recovery-idb-fixture.ts";

const validate = new Ajv().compile(schema);
const { seed, length, hash } = blobLaw.blobs.a;
const bytes = Uint8Array.from({ length }, (_, i) => (seed * 31 + i * 7 + (i >> 8)) % 256);
const inputs = [{ hash, bytes, mediaType: "application/octet-stream" }];
const edit = { id: law.edit, dependencies: [], payload: law.edit, blobs: inputs };

function locksForTest(): Pick<LockManager, "request" | "query"> {
  const held = new Set<string>();
  return {
    async request<T>(name: string, options: LockOptions | LockGrantedCallback<T>, callback?: LockGrantedCallback<T>): Promise<T> {
      const body = typeof options === "function" ? options : callback!;
      if (held.has(name)) {
        if (typeof options !== "function" && options.ifAvailable) return body(null);
        throw new Error("unexpected lock contention");
      }
      held.add(name);
      try { return await body({ name, mode: "exclusive" }); }
      finally { held.delete(name); }
    },
    async query() { return {}; },
  };
}

async function setup() {
  const { IDBFactory } = await recoveryIndexedDbV1();
  const factory = new IDBFactory(), locks = locksForTest(), store = browserBlobStore({ factory, budget: 0 });
  const open = factory.open("semio-outbox", 1);
  open.onupgradeneeded = () => {
    const entries = open.result.createObjectStore("entries", { keyPath: "sequence", autoIncrement: true });
    entries.createIndex("entry", ["user", "document", "id"]);
    entries.createIndex("scope", ["user", "document"]);
    entries.createIndex("user", "user");
  };
  const db = await result(open);
  const rows = () => result(db.transaction("entries").objectStore("entries").getAll());
  return { db, rows, factory, locks, store };
}

function result<T>(request: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

test("restarts release an acknowledged pin whose earlier cleanup retained bytes", async () => {
  const { db, rows, factory, locks, store } = await setup();
  const failing = { ...store, async acknowledge() { return { released: 0, retained: 1 }; } };
  const box = durableOutbox({ factory, locks, blobs: failing }), writer = box.writer(law.scope);
  try {
    writer.append([edit]); await writer.settled();
    const [holder] = await store.holders();
    expect((await rows()).find(row => row.sequence === holder)).toMatchObject({ phase: law.phases.live });
    writer.remove([edit.id]); await writer.settled(); await writer.close();
    expect(await box.count(law.scope.user)).toBe(0);
    const [scheduled] = await rows();
    expect(validate(scheduled)).toBe(true);
    expect(scheduled).toEqual({ sequence: holder, phase: law.phases.release });
    await store.pin(law.unrelated, inputs);
    await durableOutbox({ factory, locks, blobs: store }).recoverPins();
    expect(await rows()).toEqual([]);
    expect(await store.holders()).toEqual([law.unrelated]);
    expect((await store.get(hash))?.bytes).toEqual(bytes);
  } finally { await writer.close(); db.close(); }
});

test("restarts reclaim an interrupted pre-publication pin after its writer lease ends", async () => {
  const { db, rows, factory, locks, store } = await setup();
  const faulty = { ...store, async pin(holder: string, blobs: Parameters<typeof store.pin>[1]) {
    await store.pin(holder, blobs);
    throw new Error("interrupted after pin commit");
  } };
  const box = durableOutbox({ factory, locks, blobs: faulty }), writer = box.writer(law.scope);
  try {
    writer.append([edit]); await writer.settled();
    expect(await box.count(law.scope.user)).toBe(0);
    const [holder] = await store.holders(), [intent] = await rows();
    expect(validate(intent)).toBe(true);
    expect(intent).toEqual({ sequence: holder, phase: law.phases.pending, producer: writer.writer });
    const recovery = durableOutbox({ factory, locks, blobs: store });
    await recovery.recoverPins();
    expect(await store.holders()).toEqual([holder]);
    await writer.close();
    await recovery.recoverPins();
    expect(await store.holders()).toEqual([]);
    expect(await store.get(hash)).toBeUndefined();
    expect(await rows()).toEqual([]);
  } finally { await writer.close(); db.close(); }
});

for (const selection of ["discard", "clear"] as const) test(`restarts finish journaled ${selection} without a blob port in the original call`, async () => {
  const { db, rows, factory, locks, store } = await setup();
  const writer = durableOutbox({ factory, locks, blobs: store }).writer(law.scope);
  try {
    writer.append([edit]); await writer.settled();
    const rowsBefore = await rows(), [holder] = await store.holders();
    const entry = rowsBefore.find(row => row.pinHolder === holder);
    expect(entry?.sequence).toBe(1);
    const deletion = durableOutbox({ factory });
    if (selection === "clear") expect(await deletion.clear(law.scope.user)).toBe(1);
    else await deletion.discard({ ...law.scope, writer: writer.writer, through: entry!.sequence });
    expect(await rows()).toEqual([{ sequence: holder, phase: law.phases.release }]);
    expect(await store.holders()).toEqual([holder]);
    await durableOutbox({ factory, locks, blobs: store }).recoverPins();
    expect(await rows()).toEqual([]);
    expect(await store.holders()).toEqual([]);
  } finally { await writer.close(); db.close(); }
});


test("retry preserves the first immutable operation and does not pin a duplicate payload", async () => {
  const { db, rows, factory, locks, store } = await setup();
  const next = blobLaw.blobs.b;
  const alternative = [{ hash: next.hash, bytes: Uint8Array.from({ length: next.length }, (_, i) => (next.seed * 31 + i * 7 + (i >> 8)) % 256), mediaType: "application/octet-stream" }];
  let first = true;
  const faulty = { ...store, async pin(holder: string, blobs: Parameters<typeof store.pin>[1]) {
    await store.pin(holder, blobs);
    if (first) { first = false; throw new Error("interrupted after pin commit"); }
  } };
  const writer = durableOutbox({ factory, locks, blobs: faulty }).writer(law.scope);
  try {
    writer.append([edit]); await writer.settled();
    writer.append([{ ...edit, payload: "duplicate", blobs: alternative }]); await writer.settled();
    const [persisted] = (await rows()).filter(row => typeof row.sequence === "number");
    expect(persisted.payload).toBe(edit.payload);
    expect(await store.get(next.hash)).toBeUndefined();
    writer.remove([edit.id]); await writer.settled();
    expect(await store.get(hash)).toBeUndefined();
    expect(await rows()).toEqual([]);
  } finally { await writer.close(); db.close(); }
});


test("journal recovery preserves custody when an older release deletes a live row without a receipt", async () => {
  const { db, rows, factory, locks, store } = await setup();
  const box = durableOutbox({ factory, locks, blobs: store }), writer = box.writer(law.scope);
  try {
    writer.append([edit]); await writer.settled(); await writer.close();
    const [holder] = await store.holders();
    const deletion = db.transaction("entries", "readwrite");
    await result(deletion.objectStore("entries").delete(1));
    expect(await box.count(law.scope.user)).toBe(0);
    await box.recoverPins();
    expect(await rows()).toEqual([{ sequence: holder, phase: law.phases.live, entry: 1 }]);
    expect((await store.get(hash))?.bytes).toEqual(bytes);
  } finally { await writer.close(); db.close(); }
});

test("recovery crosses the journal page boundary and keeps unrelated blob holders", async () => {
  const { db, rows, factory, locks, store } = await setup();
  const holders = Array.from({ length: 35 }, () => "semio-outbox-pin:" + crypto.randomUUID());
  try {
    const tx = db.transaction("entries", "readwrite"), entries = tx.objectStore("entries");
    await Promise.all(holders.map(sequence => result(entries.add({ sequence, phase: law.phases.release }))));
    for (const holder of [...holders, law.unrelated]) await store.pin(holder, inputs);
    await durableOutbox({ factory, locks, blobs: store }).recoverPins();
    expect(await rows()).toEqual([]);
    expect(await store.holders()).toEqual([law.unrelated]);
  } finally { db.close(); }
});

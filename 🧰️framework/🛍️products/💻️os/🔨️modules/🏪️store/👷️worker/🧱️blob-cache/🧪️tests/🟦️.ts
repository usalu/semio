/** 🧪️ The browser blob store against its fixture: `@noble/hashes` addresses the blobs, `node:zlib` produces the deflated
 * form, `ajv` checks the stored records against the schema and an in-repo IndexedDB double holds them. */
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import Ajv from "ajv";
import { deflateRawSync } from "node:zlib";

import { BLOB_DATABASE_NAME as DATABASE, BLOB_FAULT_TEXTS, browserBlobStore, BlobStoreFault, requestPersistentStorage, type BlobInputV1, type BlobProgressV1 } from "../🗄️store/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import { IndexedDbDouble } from "./🗄️indexeddb-double/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

type Name = keyof typeof fixture.blobs;
type Step = { pin?: string; hold?: string; acknowledge?: string; cache?: string[]; read?: string; reopen?: boolean; quota?: number; blobs?: string[]; missing?: string[]; refused?: string };

const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");
const content = (name: Name) => {
  const { seed, length } = fixture.blobs[name];
  return Uint8Array.from({ length }, (_, at) => (seed * 31 + at * 7 + (at >> 8)) & 255);
};
const blob = (name: string): BlobInputV1 => {
  const bytes = content(name as Name);
  return { hash: hex(blake3(bytes)), mediaType: "application/octet-stream", bytes };
};
const address = (name: string) => fixture.blobs[name as Name].hash;
const named = (hash: unknown) => Object.keys(fixture.blobs).find(name => address(name) === hash)!;
const world = () => {
  const double = new IndexedDbDouble();
  let clock = 0;
  const open = () => browserBlobStore({ factory: double.factory, budget: fixture.budget, now: () => ++clock });
  const pinned = () => Object.fromEntries(double.rows(DATABASE, "pinned").map(row => [named(row.hash), [...(row.holders as string[])].sort()]));
  const cached = () => double.rows(DATABASE, "cache").map(row => named(row.hash)).sort();
  return { double, open, pinned, cached };
};
const refusal = async (pending: Promise<unknown>) => {
  const error = await pending.then(() => undefined, (error: unknown) => error);
  expect(error).toBeInstanceOf(BlobStoreFault);
  return error as BlobStoreFault;
};

test("addresses agree with @noble/hashes", async () => {
  const { open } = world(), store = open();
  for (const name of Object.keys(fixture.blobs)) expect(blob(name).hash).toBe(address(name));
  await store.pin("edit-1", Object.keys(fixture.blobs).map(blob));
  for (const name of Object.keys(fixture.blobs)) expect((await store.get(address(name)))?.bytes).toEqual(content(name as Name));
});

for (const scenario of fixture.scenarios)
  test(scenario.name, async () => {
    const { double, open, pinned, cached } = world();
    let store = open();
    for (const step of scenario.steps as Step[]) {
      if (step.quota !== undefined) double.quota = step.quota;
      else if (step.reopen) store = open();
      else if (step.pin) {
        const pending = store.pin(step.pin, step.blobs!.map(blob));
        if (step.refused) expect((await refusal(pending)).code).toBe(step.refused as BlobStoreFault["code"]);
        else await pending;
      } else if (step.hold) expect(await store.hold(step.hold, step.blobs!.map(address))).toEqual(step.missing!.map(address));
      else if (step.acknowledge) await store.acknowledge(step.acknowledge);
      else if (step.cache) await store.cache(step.cache.map(blob));
      else expect((await store.get(address(step.read!)))?.bytes).toEqual(content(step.read as Name));
    }
    expect(pinned()).toEqual(scenario.pinned as unknown as Record<string, string[]>);
    expect(cached()).toEqual(scenario.cache);
    const ajv = new Ajv({ strict: false });
    ajv.addSchema(schema, "store");
    for (const [store_, kind] of [["pinned", "pinned"], ["cache", "cached"]] as const)
      for (const row of double.rows(DATABASE, store_)) expect(ajv.validate(`store#/definitions/${kind}`, row)).toBe(true);
    for (const entry of double.trace) if (entry.mode === "readwrite" && entry.stores.includes("pinned") && entry.durability !== "strict") expect(entry.durability).toBe("relaxed");
  });

test("pinned writes are strict", async () => {
  const { double, open } = world(), store = open();
  await store.pin("edit-1", [blob("a")]);
  await store.hold("edit-2", [address("a")]);
  await store.acknowledge("edit-1");
  await store.acknowledge("edit-2");
  const writes = double.trace.filter(entry => entry.mode === "readwrite");
  expect(writes.length).toBe(4);
  expect(writes.every(entry => entry.durability === "strict" && entry.outcome === "complete")).toBe(true);
});

test("two tabs writing the same blob keep both holders", async () => {
  const { open, pinned, cached } = world(), first = open(), second = open();
  await Promise.all([first.pin("tab-1", [blob("a"), blob("b")]), second.pin("tab-2", [blob("a")])]);
  expect(pinned()).toEqual({ a: ["tab-1", "tab-2"], b: ["tab-1"] });
  expect((await first.holders()).sort()).toEqual(["tab-1", "tab-2"]);
  await Promise.all([first.acknowledge("tab-1"), second.cache([blob("a")])]);
  expect(pinned()).toEqual({ a: ["tab-2"] });
  expect(cached()).toEqual(["b"]);
});

test("wrong bytes are refused and nothing of the batch is written", async () => {
  const { open, pinned, cached } = world(), store = open();
  const wrong = { ...blob("a"), bytes: content("b") };
  for (const pending of [store.pin("edit-1", [blob("c"), wrong]), store.cache([wrong])]) expect((await refusal(pending)).code).toBe("blob.hash-mismatch");
  await store.holders();
  expect([pinned(), cached()]).toEqual([{}, []]);
});

test("deflated blobs are verified against the address of their raw bytes", async () => {
  const { open } = world(), store = open();
  const raw = new Uint8Array(65_536).fill(7), hash = hex(blake3(raw)), stored = new Uint8Array(deflateRawSync(raw));
  await store.pin("edit-1", [{ hash, mediaType: "application/octet-stream", encoding: "deflate", bytes: stored }]);
  expect(await store.get(hash)).toMatchObject({ encoding: "deflate", bytes: stored, pinned: true });
  expect((await refusal(store.pin("edit-2", [{ hash: address("a"), mediaType: "", encoding: "deflate", bytes: stored }]))).code).toBe("blob.hash-mismatch");
});

test("damage is found on read: a cached blob is dropped, a pinned one is kept and reported", async () => {
  const { double, open, pinned, cached } = world(), store = open();
  await store.pin("edit-1", [blob("a")]);
  await store.cache([blob("b")]);
  double.corrupt(DATABASE, "pinned", address("a"));
  double.corrupt(DATABASE, "cache", address("b"));
  expect((await refusal(store.get(address("a")))).code).toBe("blob.hash-mismatch");
  expect(await store.get(address("b"))).toBeUndefined();
  expect([Object.keys(pinned()).length, cached()]).toEqual([1, []]);
});

test("progress is reported and cancellation writes nothing", async () => {
  const { open, pinned } = world(), store = open(), seen: BlobProgressV1[] = [];
  const blobs = ["a", "b", "c"].map(blob);
  await store.pin("edit-1", blobs, { onProgress: progress => seen.push(progress) });
  expect(seen.map(progress => `${progress.phase} ${progress.completed}/${progress.total} ${progress.completedBytes}/${progress.totalBytes}`)).toEqual(["verify 1/3 400/1200", "verify 2/3 800/1200", "verify 3/3 1200/1200", "write 1/3 400/1200", "write 2/3 800/1200", "write 3/3 1200/1200"]);
  await store.acknowledge("edit-1");
  for (const at of ["verify", "write"] as const) {
    const control = new AbortController();
    const pending = store.pin("edit-2", ["d", "e"].map(blob), { signal: control.signal, onProgress: progress => progress.phase === at && control.abort() });
    await expect(pending).rejects.toMatchObject({ name: "AbortError" });
  }
  await store.holders();
  expect(pinned()).toEqual({});
});

test("refusals carry English and German text", () => {
  expect(BLOB_FAULT_TEXTS).toEqual(fixture.faults as typeof BLOB_FAULT_TEXTS);
  expect(schema.definitions.faultCode.enum.toSorted()).toEqual(Object.keys(fixture.faults).toSorted());
});

test("a missing IndexedDB is a typed fault", async () => {
  expect((await refusal(browserBlobStore({ factory: undefined }).holders())).code).toBe("storage.failed");
});

test("persistent storage is asked for where the browser offers it", async () => {
  let asked = 0;
  expect(await requestPersistentStorage({ persisted: async () => false, persist: async () => (asked++, true) })).toBe("persisted");
  expect(await requestPersistentStorage({ persisted: async () => false, persist: async () => false })).toBe("best-effort");
  expect(await requestPersistentStorage({ persisted: async () => false })).toBe("unavailable");
  expect(await requestPersistentStorage({})).toBe("unavailable");
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory, storage: { persist: async () => (asked++, true) } });
  await store.pin("edit-1", [blob("a")]);
  await store.pin("edit-2", [blob("b")]);
  expect(asked).toBe(2);
});

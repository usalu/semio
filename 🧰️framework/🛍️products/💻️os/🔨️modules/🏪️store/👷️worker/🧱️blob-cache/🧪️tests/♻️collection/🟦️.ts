/** 🧪️ Collection of pinned blobs against its fixture: mark, grace period, deletion, and what is never touched. */
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import Ajv from "ajv";

import { BLOB_DATABASE_NAME as DATABASE, browserBlobStore, type BlobInputV1 } from "../../🗄️store/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import { IndexedDbDouble } from "../🗄️indexeddb-double/🟦️.ts";
import fixture from "../🧫️fixtures/♻️collection/🔣️.json";

type Step = { at: number; live: string[]; pin?: string; marked: string[]; deleted: string[] };
const blob = (name: string): BlobInputV1 => {
  const bytes = new TextEncoder().encode(name);
  return { hash: Buffer.from(blake3(bytes)).toString("hex"), mediaType: "application/octet-stream", bytes };
};
const names = ["kept", "dropped", "shared"];
const named = (hash: unknown) => names.find(name => blob(name).hash === hash)!;
const collectable = (holder: string) => holder.startsWith(fixture.collectableHolderPrefix);

async function world() {
  const double = new IndexedDbDouble();
  let clock = 0;
  const store = browserBlobStore({ factory: double.factory, now: () => clock });
  for (const [holder, pins] of Object.entries(fixture.pins)) await store.pin(holder, pins.map(blob));
  const marked = () => double.rows(DATABASE, "pinned").filter(row => row.unreferencedAt !== undefined).map(row => named(row.hash)).sort();
  const pinned = () => double.rows(DATABASE, "pinned").map(row => named(row.hash)).sort();
  return { double, store, marked, pinned, at: (time: number) => void (clock = time) };
}

test("an unreferenced blob is deleted only after the grace period since it was first seen unreferenced", async () => {
  const { double, store, marked, pinned, at } = await world(), ajv = new Ajv({ strict: false });
  ajv.addSchema(schema, "store");
  for (const step of fixture.steps as Step[]) {
    at(step.at);
    if (step.pin) await store.pin("guest:remodel", [blob(step.pin)]);
    if (step.pin) await store.collect(new Set(step.live.map(name => blob(name).hash)), { collectable, graceMs: fixture.graceMs });
    const { deleted } = await store.collect(new Set(step.live.map(name => blob(name).hash)), { collectable, graceMs: fixture.graceMs });
    expect({ at: step.at, marked: marked(), deleted: deleted.map(named) }).toEqual({ at: step.at, marked: step.marked, deleted: step.deleted });
    for (const row of double.rows(DATABASE, "pinned")) expect(ajv.validate("store#/definitions/pinned", row)).toBe(true);
  }
  expect(pinned()).toEqual(fixture.remaining);
});

test("holding or releasing a marked blob clears its mark", async () => {
  const { double, store, marked, at } = await world();
  await store.collect(new Set(), { collectable, graceMs: fixture.graceMs });
  expect(marked()).toEqual(["dropped", "kept"]);
  await store.hold("edit-2", [blob("dropped").hash]);
  await store.acknowledge("guest:remodel");
  expect(marked()).toEqual([]);
  expect(double.rows(DATABASE, "cache").map(row => row.unreferencedAt)).toEqual([undefined]);
  at(10_000);
  expect((await store.collect(new Set(), { collectable, graceMs: fixture.graceMs })).deleted).toEqual([]);
});

test("a cancelled collection deletes nothing further", async () => {
  const { store, pinned, at } = await world(), control = new AbortController();
  await store.collect(new Set(), { collectable, graceMs: 0 });
  at(1);
  control.abort();
  await expect(store.collect(new Set(), { collectable, graceMs: 0, signal: control.signal })).rejects.toMatchObject({ name: "AbortError" });
  expect(pinned()).toEqual(["dropped", "kept", "shared"]);
});

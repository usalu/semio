/** 🪪️ Checks that existing actor blob reads retain the exact roots authorized for their owned scope. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
import { blake3 } from "@noble/hashes/blake3.js";

const read = async name => JSON.parse(await readFile(new URL(name, import.meta.url), "utf8"));
const fixtures = await read("./🧫️blob-read-custody.json");
const validate = new Ajv().compile(await read("./🧬️blob-read-custody.schema.json"));
assert.ok(validate(fixtures), JSON.stringify(validate.errors));
const os = "🧰️framework/🛍️products/💻️os/🔨️modules";
const runtime = "📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/";
const load = name => import(pathToFileURL(resolve(os, name)));
const host = await load(runtime + "blob-page-effect.ts");
const snapshot = await load(runtime + "snapshot-blob-owner.ts");
const { writePagedBlob } = await load("🏪️store/📦️blob/📄️pages/🟦️.ts");

const store = new Map();
const pages = {
  async put(hash, bytes) {
    assert.equal(Buffer.from(blake3(bytes)).toString("hex"), hash);
    store.set(hash, bytes.slice());
  },
  async get(hash) { return store.get(hash); },
};
const signal = new AbortController().signal;
const create = byte => writePagedBlob({
  size: fixtures.payloadBytes, current: () => true,
  async read(_, length) { return new Uint8Array(length).fill(byte); },
}, pages, signal);
const original = await create(fixtures.originalByte);
const other = await create(fixtures.otherByte);
assert.notEqual(original.root, other.root);

async function authorize(id, operation, reference) {
  const { root, size, pages } = reference;
  await snapshot.acceptSnapshotBlobPlan(id, JSON.stringify({ kind: "root", operation, ordinal: 0, root, size, pages }), signal);
  await snapshot.acceptSnapshotBlobPlan(id, JSON.stringify({ kind: "complete", operation, roots: 1 }), signal);
}

async function traverse(reference, read) {
  let hash = reference.root;
  for (let index = 0; index < reference.pages; index++) {
    const bytes = await read(hash);
    assert.deepEqual(bytes, store.get(hash));
    hash = Buffer.from(bytes.subarray(24, 56)).toString("hex");
  }
  assert.equal(hash, "0".repeat(64));
}

const errors = [];
for (const row of fixtures.cases) {
  const id = "note-fixture:" + row.input;
  let releaseActor = snapshot.registerSnapshotBlobActor(id, () => true, pages);
  const roots = [{ ...original }];
  const started = Promise.withResolvers();
  const resume = Promise.withResolvers();
  const delayed = { ...pages, async get(hash) {
    started.resolve();
    await resume.promise;
    return pages.get(hash);
  } };
  const pending = row.input === "retire-pending";
  const releaseReader = host.openBlobPageReadOwner(id, roots, () => true, pending ? delayed : pages);
  try {
    if (row.input === "mutate-root") roots[0].root = other.root;
    if (row.input === "replace-entry") roots[0] = { ...other };
    const read = hash => host.routeBlobPageHostEffect(id, "blob-load", { hash }, signal);
    if (pending) {
      const settled = assert.rejects(read(original.root), { name: "AbortError" }, row.name);
      await Promise.race([started.promise, settled.then(() => { throw Error("The deferred read did not start"); })]);
      releaseReader.release();
      releaseActor();
      releaseActor = snapshot.registerSnapshotBlobActor(id, () => true, pages);
      resume.resolve();
      await settled;
    } else {
      await traverse(original, async hash => (await read(hash)).val);
      assert.equal(releaseReader.complete(), true, row.name);
      releaseReader.release();
      if (row.input === "retire") {
        releaseActor();
        releaseActor = snapshot.registerSnapshotBlobActor(id, () => true, pages);
      }
    }
    await assert.rejects(() => authorize(id, 1, other), /snapshot\.blob-plan\.unknown-root/u, row.name);
    await snapshot.acceptSnapshotBlobPlan(id, JSON.stringify({ kind: "close", operation: 1 }), signal);
    if (row.allowOriginal) {
      await authorize(id, 2, original);
      await traverse(original, hash => snapshot.readSnapshotBlobPage(id, hash, signal));
    } else await assert.rejects(() => authorize(id, 2, original), /snapshot\.blob-plan\.unknown-root/u, row.name);
  } catch (error) { errors.push(error); }
  finally { resume.resolve(); releaseReader.release(); releaseActor(); }
}
if (errors.length) throw new AggregateError(errors, "Actor root custody traces failed.");
console.log(fixtures.cases.length + " actor root custody traces passed with independently verified page digests.");

/** 📦️ Drives the shared portable archive and restores authorized attachment bytes into a different store. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
import { blake3 } from "@noble/hashes/blake3.js";

const read = async name => JSON.parse(await readFile(new URL(name, import.meta.url), "utf8"));
const fixtures = await read("./🧫️file-portable-closure.json");
const validate = new Ajv().compile(await read("./🧬️file-portable-closure.schema.json"));
assert.ok(validate(fixtures), JSON.stringify(validate.errors));
const os = "🧰️framework/🛍️products/💻️os/🔨️modules";
const load = name => import(pathToFileURL(resolve(os, name)));
const { PAGED_BLOB_BYTES, readPagedBlob, writePagedBlob } = await load("🏪️store/📦️blob/📄️pages/🟦️.ts");
const { openPortableArchive, publishPortableArchive, receivePortableArchive } = await load("📡️spr/🧵️channel/📦️archive/📦️portable/🟦️.ts");

function source(file, current = () => true) {
  return {
    size: file.size, current,
    async read(offset, length, signal) {
      signal.throwIfAborted();
      assert.ok(length <= PAGED_BLOB_BYTES);
      return new Uint8Array(await file.slice(offset, offset + length).arrayBuffer());
    },
  };
}

function store() {
  const pages = new Map();
  return {
    count: () => pages.size,
    async put(hash, data) {
      assert.equal(Buffer.from(blake3(data)).toString("hex"), hash);
      pages.set(hash, data.slice());
    },
    async get(hash) { return pages.get(hash); },
  };
}

const material = Uint8Array.from({ length: fixtures.assetBytes }, (_, i) => (Math.imul(i, 41) ^ (i >>> 9)) & 255);
const attachment = new File([material], "attachment.dat");
const canonical = Uint8Array.from({ length: fixtures.canonicalBytes }, (_, i) => (i * 13 + 19) & 255);
const canonicalFile = new File([canonical], "canonical.bin");
const original = store();
const root = await writePagedBlob(source(attachment), original, new AbortController().signal);

for (const row of fixtures.cases) {
  const controller = new AbortController();
  const chunks = [];
  const progress = [];
  let active = true;
  let closed = 0;
  let aborted = 0;
  const writeFault = new Error("test archive write failure");
  const cleanupFault = new Error("test archive cleanup failure");
  const sink = {
    async write(chunk) {
      chunks.push(chunk.slice());
      if (chunks.length !== 3) return;
      if (row.event === "cancel-write") controller.abort();
      if (row.event === "retire") active = false;
      if (row.event === "cleanup-failed") throw writeFault;
    },
    async close() { closed++; },
    async abort(reason) {
      aborted++;
      if (row.event === "cleanup-failed") {
        assert.equal(reason, writeFault, row.name);
        throw cleanupFault;
      }
      chunks.length = 0;
    },
  };
  const publish = () => publishPortableArchive(source(canonicalFile, () => active), [root], original, controller.signal,
    sink, (completed, total) => progress.push({ completed, total }));
  if (row.outcome === "dual-failure") {
    await assert.rejects(publish, error => {
      assert.ok(error instanceof AggregateError, row.name + ": " + String(error));
      assert.deepEqual(error.errors, [writeFault, cleanupFault], row.name);
      assert.equal(error.cause, writeFault, row.name);
      return true;
    });
    assert.deepEqual([closed, aborted], [0, 1], row.name);
    continue;
  }
  if (row.outcome === "aborted") {
    await assert.rejects(publish, row.event === "cancel-write" ? { name: "AbortError" } : /source changed/u, row.name);
    assert.deepEqual([closed, aborted, chunks.length], [0, 1, 0], row.name);
    continue;
  }
  await publish();
  assert.deepEqual([closed, aborted], [1, 0], row.name);
  const bytes = Buffer.concat(chunks);
  assert.deepEqual(progress.at(-1), { completed: bytes.length, total: bytes.length }, row.name);
  assert.ok(progress.every((entry, i) => i === 0 || entry.completed > progress[i - 1].completed), row.name);
  const incoming = row.event === "extra" ? Buffer.concat([bytes, Buffer.of(0)]) :
    row.event === "truncated" ? bytes.subarray(0, -1) : bytes;
  const receivedStore = store();
  let asked = 0;
  const authorize = async (archive, signal) => {
    asked++;
    const data = [];
    for (let offset = 0; offset < archive.size; offset += PAGED_BLOB_BYTES) {
      data.push(await archive.read(offset, Math.min(PAGED_BLOB_BYTES, archive.size - offset), signal));
    }
    assert.deepEqual(Buffer.concat(data), Buffer.from(canonical), row.name);
    return [row.event === "wrong-root" ? { ...root, root: "f".repeat(64) } : root];
  };
  const incomingSource = source(new File([incoming], "portable.bin"));
  const receive = async () => {
    if (row.event !== "progress-root-change") {
      return receivePortableArchive(incomingSource, receivedStore, controller.signal, authorize);
    }
    const archive = await openPortableArchive(incomingSource, controller.signal);
    await authorize(archive.canonical, controller.signal);
    const approved = [{ ...root }];
    const result = await archive.restoreAuthorizedClosure(approved, receivedStore, controller.signal, completed => {
      if (completed === 0) approved[0].root = "f".repeat(64);
    });
    assert.equal(approved[0].root, "f".repeat(64), row.name);
    return result;
  };
  if (row.outcome === "receive-refused") {
    await assert.rejects(receive, row.event === "wrong-root" ? /Unexpected blob closure root/u : /extent/iu, row.name);
    assert.equal(asked, row.event === "wrong-root" ? 1 : 0, row.name);
    assert.equal(receivedStore.count(), 0, row.name);
    continue;
  }
  const received = await receive();
  assert.equal(asked, 1, row.name);
  assert.deepEqual(received.blobRoots, [root], row.name);
  assert.equal(receivedStore.count(), root.pages, row.name);
  const restored = [];
  await readPagedBlob(received.blobRoots[0], receivedStore, controller.signal, async (_, bytes) => { restored.push(bytes); });
  assert.deepEqual(Buffer.concat(restored), Buffer.from(material), row.name);
}
console.log(fixtures.cases.length + " portable archive traces passed with independent BLAKE3 verification.");

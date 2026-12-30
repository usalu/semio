/** 📄️ Exercises bounded File inputs and the existing owner-bound page publisher with an isolated store. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
import { blake3 } from "@noble/hashes/blake3.js";

const read = async name => JSON.parse(await readFile(new URL(name, import.meta.url), "utf8"));
const fixtures = await read("./🧫️file-page-ingress.json");
const validate = new Ajv().compile(await read("./🧬️file-page-ingress.schema.json"));
assert.ok(validate(fixtures), JSON.stringify(validate.errors));
const pagePath = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/📄️pages/🟦️.ts");
const { PAGED_BLOB_BYTES, PAGED_BLOB_PAYLOAD, beginBlobPagePublication, readPagedBlob, writePagedBlob } = await import(pathToFileURL(pagePath));
assert.equal(PAGED_BLOB_PAYLOAD, fixtures.pagePayload);

async function exercise(row) {
  const expected = Uint8Array.from({ length: row.size }, (_, i) => (Math.imul(i, 17) ^ (i >>> 4)) & 255);
  const file = new File([expected], "attachment.bin");
  const owner = new AbortController();
  const offsets = [];
  let active = true;
  let reads = 0;
  let writes = 0;
  const pages = new Map();
  const independentHashes = [];
  const backend = {
    async put(hash, page) {
      if (row.event === "quota" && writes + 1 === row.index) throw new DOMException("Test quota denied", "QuotaExceededError");
      assert.ok(page.byteLength <= PAGED_BLOB_BYTES, row.name);
      independentHashes.push(Buffer.from(blake3(page)).toString("hex"));
      assert.equal(independentHashes.at(-1), hash, row.name);
      pages.set(hash, page.slice());
      writes++;
      if (row.event === "write-retire" && writes === row.index) active = false;
    },
    async get(hash) { return pages.get(hash); },
  };
  const publication = beginBlobPagePublication(file.size, backend, owner.signal, () => active);
  const source = {
    size: file.size,
    current: () => active,
    async read(offset, length, signal) {
      reads++;
      offsets.push([offset, length]);
      signal.throwIfAborted();
      assert.ok(length <= PAGED_BLOB_PAYLOAD, row.name);
      assert.equal(publication.reference(), undefined, row.name);
      const bytes = new Uint8Array(await file.slice(offset, offset + length).arrayBuffer());
      if (row.event === "read-cancel" && reads === row.index) owner.abort();
      signal.throwIfAborted();
      return bytes;
    },
  };
  if (row.event === "before") owner.abort();
  const publish = () => writePagedBlob(source, {
    put: async (hash, page, signal) => { await publication.accept(hash, page, signal); },
    get: backend.get,
  }, owner.signal);

  if (row.outcome === "no-reference") {
    const reason = { before: "AbortError", "read-cancel": "AbortError", quota: "QuotaExceededError" }[row.event];
    await assert.rejects(publish, reason ? { name: reason } : /lost its owner/u, row.name);
    assert.equal(publication.reference(), undefined, row.name);
  } else {
    const reference = await publish();
    assert.deepEqual(reference, publication.reference(), row.name);
    assert.equal(reference.root, independentHashes.at(-1), row.name);
    const delivered = [];
    if (row.outcome === "read-refused") {
      const wrongRoot = pages.get(reference.root).slice();
      wrongRoot[0] ^= 0x80;
      await assert.rejects(() => readPagedBlob(reference, { ...backend, async get(hash) {
        return hash === reference.root ? wrongRoot : backend.get(hash);
      } }, owner.signal, async (_, bytes) => { delivered.push(bytes); }), /corrupt/u, row.name);
      assert.deepEqual(delivered, [], row.name);
    }
    await readPagedBlob(reference, backend, owner.signal, async (offset, bytes) => {
      assert.equal(offset, delivered.length * PAGED_BLOB_PAYLOAD, row.name);
      delivered.push(bytes);
    });
    assert.deepEqual(Buffer.concat(delivered), Buffer.from(expected), row.name);
  }
  assert.equal(reads, row.reads, row.name);
  assert.equal(writes, row.writes, row.name);
  const total = Math.max(1, Math.ceil(row.size / fixtures.pagePayload));
  assert.deepEqual(offsets, Array.from({ length: reads }, (_, i) => {
    const offset = (total - 1 - i) * fixtures.pagePayload;
    return [offset, Math.min(fixtures.pagePayload, row.size - offset)];
  }), row.name);
}

for (const row of fixtures.cases) await exercise(row);
console.log(fixtures.cases.length + " File-to-page traces passed with independent BLAKE3 frames and exact byte reassembly.");

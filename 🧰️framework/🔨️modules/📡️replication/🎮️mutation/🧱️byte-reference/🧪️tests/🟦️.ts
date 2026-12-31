/** 🧪️ Byte trees and reference lines, the TypeScript twin, with `@noble/hashes` and Ajv as oracles. Run with `bun test`
 * or `node --test`. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { blake3 } from "@noble/hashes/blake3.js";
import Ajv from "ajv";
import { BYTE_CHUNK_BYTES, BYTE_NODE_CHILDREN, byteFileUrl, byteLink, byteLinks, parseByteFileUrl, isBlobReference, parseStoredReferenceLine, readByteFile, readByteFileRange, storedReferenceLine, visitByteFileBlobs, writeByteFile, type ByteTreeLink } from "../🟦️.ts";

const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const fixture = read("./🧫️fixtures/🔣️.json");
const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");

function tree(size: number, seed: number) {
  const bytes = Buffer.alloc(size);
  for (let at = 0; at < size; at += 1) bytes[at] = (at + seed + Math.floor(at / BYTE_CHUNK_BYTES) * 7) % 251;
  const blobs = new Map<string, Uint8Array>();
  const put = (blob: Uint8Array) => {
    const hash = blake3(blob);
    blobs.set(hex(hash), blob);
    return Buffer.from(hash);
  };
  let layer: Buffer[] = [];
  for (let at = 0; at < size; at += BYTE_CHUNK_BYTES) layer.push(put(bytes.subarray(at, at + BYTE_CHUNK_BYTES)));
  while (layer.length > 1) {
    const above: Buffer[] = [];
    for (let at = 0; at < layer.length; at += BYTE_NODE_CHILDREN) above.push(put(Buffer.concat(layer.slice(at, at + BYTE_NODE_CHILDREN))));
    layer = above;
  }
  return { bytes, blobs, root: hex(layer[0]!) };
}

test("files read back through the links of their tree", () => {
  for (const row of fixture.files) {
    const { bytes, blobs, root } = tree(row.byteSize, row.seed);
    assert.equal(root, row.root, row.name);
    const open: ByteTreeLink[] = [byteLink({ root, byteSize: row.byteSize })!];
    let at = 0;
    while (open.length > 0) {
      const link = open.pop()!;
      const blob = blobs.get(link.hash)!;
      const children = byteLinks(link, blob);
      assert.ok(children, row.name);
      if (link.kind === "chunk") {
        assert.ok(Buffer.from(blob).equals(bytes.subarray(at, at + blob.length)), row.name);
        at += blob.length;
      }
      open.push(...[...children].reverse());
    }
    assert.equal(at, row.byteSize, row.name);
  }
});

test("a whole file is read by its reference, in order and with progress", async () => {
  for (const row of fixture.files) {
    const { bytes, blobs, root } = tree(row.byteSize, row.seed);
    const seen: number[] = [];
    const whole = await readByteFile({ root, byteSize: row.byteSize }, async (hash) => blobs.get(hash), { progress: (read) => seen.push(read) });
    assert.ok(Buffer.from(whole).equals(bytes), row.name);
    assert.equal(seen.at(-1), row.byteSize, row.name);
    assert.ok(seen.every((read, at) => at === 0 || read > seen[at - 1]!), row.name);
  }
});

test("a missing blob, a damaged blob and a cancelled read refuse the whole file", async () => {
  const file = { root: "", byteSize: BYTE_CHUNK_BYTES * 2 };
  const { blobs, root } = tree(file.byteSize, 1);
  file.root = root;
  await assert.rejects(readByteFile(file, async () => undefined), { code: "blob.missing" });
  await assert.rejects(readByteFile(file, async (hash) => (hash === root ? blobs.get(hash) : new Uint8Array(BYTE_CHUNK_BYTES))), { code: "blob.hash-mismatch" });
  await assert.rejects(readByteFile({ root, byteSize: 0 }, async (hash) => blobs.get(hash)), { code: "blob.reference-invalid" });
  const cancel = new AbortController();
  cancel.abort();
  await assert.rejects(readByteFile(file, async (hash) => blobs.get(hash), { signal: cancel.signal }), { name: "AbortError" });
});

test("the byte-file visitor emits only verified blobs and leaves chunks in file order", async () => {
  for (const row of fixture.files) {
    const { bytes, blobs, root } = tree(row.byteSize, row.seed);
    const seen: string[] = [];
    const chunks: Uint8Array[] = [];
    await visitByteFileBlobs({ root, byteSize: row.byteSize }, async (hash) => blobs.get(hash), async (link, blob) => {
      assert.equal(link.hash, hex(blake3(blob)), row.name);
      seen.push(link.hash);
      if (link.kind === "chunk") chunks.push(blob);
    });
    assert.equal(seen[0], row.root, row.name);
    assert.equal(seen.length, row.blobs, row.name);
    assert.deepEqual(new Set(seen), new Set(blobs.keys()), row.name);
    assert.deepEqual(Buffer.concat(chunks), bytes, row.name);
  }
});

test("the byte-file visitor withholds damaged bytes and observes cancellation between blobs", async () => {
  const byteSize = BYTE_CHUNK_BYTES + 1;
  const { root, blobs } = tree(byteSize, 1);
  const file = { root, byteSize };
  const cancellation = new AbortController();
  const seen: string[] = [];
  await assert.rejects(visitByteFileBlobs(file, async () => new Uint8Array(64), () => assert.fail("damaged blob exposed")), { code: "blob.hash-mismatch" });
  await assert.rejects(visitByteFileBlobs(file, async (hash) => blobs.get(hash), (link) => {
    seen.push(link.hash);
    cancellation.abort();
  }, cancellation.signal), { name: "AbortError" });
  assert.deepEqual(seen, [root]);
});

test("a damaged blob and an inadmissible length are refused", () => {
  const { blobs, root } = tree(BYTE_CHUNK_BYTES + 1, 1);
  const link = byteLink({ root, byteSize: BYTE_CHUNK_BYTES + 1 })!;
  const damaged = Uint8Array.from(blobs.get(root)!);
  damaged[0]! ^= 1;
  assert.equal(byteLinks(link, damaged), null);
  assert.equal(byteLinks(link, damaged.subarray(1)), null);
  assert.equal(byteLink({ root, byteSize: 0 }), null);
});

test("reference lines are canonical", () => {
  for (const row of fixture.lines) {
    assert.equal(storedReferenceLine(row.references), row.line, row.name);
    assert.equal(storedReferenceLine(parseStoredReferenceLine(row.line)!), row.line, row.name);
  }
  for (const line of fixture.refused) assert.equal(parseStoredReferenceLine(line), null, line);
  assert.equal(storedReferenceLine([]), null);
});

test("a scene names a file by one URL form", () => {
  for (const row of fixture.urls) {
    assert.equal(byteFileUrl(row.file), row.url);
    assert.deepEqual(parseByteFileUrl(row.url), row.file);
    assert.equal(new URL(row.url).protocol, "semio-blob:");
  }
  for (const url of fixture.refusedUrls) assert.equal(parseByteFileUrl(url), null, url);
});

test("the schema and the guard admit the same references", () => {
  const validate = new Ajv({ strict: false }).compile(read("../🧬️schema/🔣️.json"));
  const good = { root: "0".repeat(64), byteSize: 1, mediaType: "image/jpeg" };
  for (const value of [good, { ...good, byteSize: 0 }, { ...good, byteSize: 2 ** 30 + 1 }, { ...good, root: "x" }, { ...good, extra: 1 }, { root: good.root, byteSize: 1 }]) assert.equal(isBlobReference(value), validate(value), JSON.stringify(value));
});

test("a file written window by window has the root and the blobs of its tree", async () => {
  for (const row of fixture.files) {
    const { bytes } = tree(row.byteSize, row.seed);
    let stored = 0;
    let reported = 0;
    const file = await writeByteFile(
      row.byteSize,
      async (from, to) => bytes.subarray(from, to),
      async (blobs) => {
        for (const blob of blobs) {
          assert.equal(blob.hash, hex(blake3(blob.bytes)), row.name);
          stored += 1;
        }
      },
      { progress: (written) => (reported = written) },
    );
    assert.deepEqual(file, { root: row.root, byteSize: row.byteSize }, row.name);
    assert.equal(stored, row.blobs, row.name);
    assert.equal(reported, row.byteSize, row.name);
  }
});

test("ranges read only their verified leaves", async () => {
  for (const range of fixture.ranges) {
    const row = fixture.files.find((file: { name: string }) => file.name === range.file);
    const { bytes, blobs, root } = tree(row.byteSize, row.seed);
    const seen: string[] = [];
    const result = await readByteFileRange({ root, byteSize: row.byteSize }, range.from, range.to, async (hash) => {
      seen.push(hash);
      return blobs.get(hash);
    });
    assert.deepEqual(Buffer.from(result), bytes.subarray(range.from, range.to), range.name);
    assert.equal(seen.length, range.leaves + range.nodes, range.name);
  }
  const { root, blobs } = tree(BYTE_CHUNK_BYTES + 1, 1);
  const file = { root, byteSize: BYTE_CHUNK_BYTES + 1 };
  await assert.rejects(readByteFileRange(file, -1, 1, async (hash) => blobs.get(hash)), { code: "blob.reference-invalid" });
  await assert.rejects(readByteFileRange(file, 0, file.byteSize + 1, async (hash) => blobs.get(hash)), { code: "blob.reference-invalid" });
  await assert.rejects(readByteFileRange(file, 1, 0, async (hash) => blobs.get(hash)), { code: "blob.reference-invalid" });
  await assert.rejects(readByteFileRange(file, 0, 1, async (hash) => hash === root ? blobs.get(hash) : new Uint8Array(BYTE_CHUNK_BYTES)), { code: "blob.hash-mismatch" });
  const cancel = new AbortController();
  await assert.rejects(readByteFileRange(file, 0, 1, async (hash) => { cancel.abort(); return blobs.get(hash); }, { signal: cancel.signal }), { name: "AbortError" });
});

test("a narrow range only constructs intersecting links in a full node", async () => {
  const { leaves, fill, leafIndex, localOffset, length, links } = fixture.sparseRead;
  const leaf = new Uint8Array(BYTE_CHUNK_BYTES).fill(fill);
  const digest = blake3(leaf);
  const node = new Uint8Array(leaves * digest.length);
  for (let at = 0; at < node.length; at += digest.length) node.set(digest, at);
  const root = hex(blake3(node));
  const child = hex(digest);
  const accesses: number[] = [];
  const original = node.subarray.bind(node);
  node.subarray = (from, to) => {
    if (from !== undefined && to === from + digest.length) accesses.push(from / digest.length);
    return original(from, to);
  };
  const from = leafIndex * BYTE_CHUNK_BYTES + localOffset;
  const result = await readByteFileRange({ root, byteSize: leaves * BYTE_CHUNK_BYTES }, from, from + length, async (hash) => {
    assert.ok(hash === root || hash === child, hash);
    return hash === root ? node : leaf;
  });
  assert.deepEqual(result, leaf.subarray(localOffset, localOffset + length));
  assert.equal(accesses.length, links);
  assert.deepEqual(accesses, [leafIndex]);
});

for (const { name, byteSize, stop, stores, progress } of fixture.writeCancellation) test("write cancellation: " + name, async () => {
  const cancel = new AbortController();
  const { bytes, blobs } = tree(byteSize, 3);
  const reported: number[] = [];
  let writes = 0;
  await assert.rejects(writeByteFile(
    byteSize,
    async (from, to) => {
      if (stop === "read") cancel.abort();
      return bytes.subarray(from, to);
    },
    async entries => {
      for (const { hash, bytes } of entries) assert.equal(hex(bytes), hex(blobs.get(hash)!));
      if (++writes === stop) cancel.abort();
    },
    { signal: cancel.signal, progress: done => { reported.push(done); if (stop === "progress") cancel.abort(); } },
  ), { name: "AbortError" });
  assert.equal(writes, stores);
  assert.deepEqual(reported, progress);
});

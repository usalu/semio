/** 🧪️ Shipped roots: the file arrives whole in the blob store under addresses `@noble/hashes` (BLAKE3) agrees with, once, and
 * a file that differs from the table is refused. */
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import { byteChunks, ByteTreeJob } from "../../../../../../../🔨️modules/📡️replication/🎮️mutation/🗃️byte-reference/🟦️.ts";
import { browserBlobStore } from "../../🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { createShippedRoots, SHIPPED_ROOTS } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const hex = (bytes: Uint8Array): string => Buffer.from(bytes).toString("hex");
const file = Uint8Array.from({ length: fixture.byteSize }, (_, at) => (at * fixture.multiplier) % fixture.modulus);
const rootOf = (bytes: Uint8Array): string => {
  const tree = new ByteTreeJob(bytes.length);
  for (let at = 0, length = tree.nextLength; length !== undefined; at += length, length = tree.nextLength) tree.push(bytes.subarray(at, at + length));
  return tree.finish().reference.root;
};

test("a shipped root arrives whole, verified and read once", async () => {
  const root = rootOf(file), store = browserBlobStore({ factory: new IndexedDbDouble().factory });
  let reads = 0;
  const shipped = createShippedRoots({ store, roots: [{ root, byteSize: file.length, url: () => new URL("file:///shipped") }], read: async () => (reads++, file) });
  expect([shipped.serves(root), shipped.serves("0".repeat(64))]).toEqual([true, false]);
  await Promise.all([shipped.provide(root), shipped.provide(root)]);
  await shipped.provide(root);
  expect(reads).toBe(1);
  const head = (await store.get(root))!.bytes;
  expect(hex(blake3(head))).toBe(root);
  const chunks = byteChunks({ root, byteSize: file.length }, head);
  expect(chunks.map(chunk => chunk.bytes)).toEqual(fixture.chunks);
  const parts: number[] = [];
  for (const chunk of chunks) {
    const held = (await store.get(chunk.hash))!.bytes;
    expect(hex(blake3(held))).toBe(chunk.hash);
    parts.push(...held);
  }
  expect(parts).toEqual(Array.from(file));
});

test("another file, a short file and an unknown root are refused and nothing is kept", async () => {
  const root = rootOf(file), store = browserBlobStore({ factory: new IndexedDbDouble().factory });
  const changed = file.slice();
  changed[7] = (changed[7]! + 1) % 256;
  for (const bytes of [changed, file.subarray(1)]) {
    const shipped = createShippedRoots({ store, roots: [{ root, byteSize: file.length, url: () => new URL("file:///shipped") }], read: async () => bytes });
    await expect(shipped.provide(root)).rejects.toThrow("blob.corrupt");
    expect(await store.get(root)).toBeUndefined();
    await expect(shipped.provide("0".repeat(64))).rejects.toThrow("blob.absent");
  }
});

test("the table states the app's files as they are", async () => {
  for (const entry of SHIPPED_ROOTS) {
    const bytes = new Uint8Array(await Bun.file(entry.url()).arrayBuffer());
    expect([bytes.length, rootOf(bytes)]).toEqual([entry.byteSize, entry.root]);
  }
}, 120000);

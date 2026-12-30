import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import { browserBlobStore, BLOB_DATABASE_NAME } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { withBrowserCustodyV1, browserCustodyHolderV1 } from "../../../../../../../🏪️store/🌐️browser-store/🔒️custody/🟦️.ts";
import { withActiveBrowserCustodyV1 } from "../../../../../../../🏪️store/🌐️browser-store/🔒️custody/🧱️active/🟦️.ts";
import { keepBrowserImagesV1 } from "../../../../../../../🏪️store/🌐️browser-store/🫧️images/🟦️.ts";
import { storedReferenceLine } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { BYTE_CONTENT_TREE } from "../../../../../../../🏪️store/📦️blob/🌳️closure/🧱️bytes/🟦️.ts";
import { openPortableArchiveBlobV1, stagePortableArchiveBlobV1 } from "../../../../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🌐️browser/🟦️.ts";
import { writeByteFile } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import fixture from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🧪️tests/🧫️fixtures/🔣️.json";
import { archiveByteFileRootsV1, restoreArchiveByteFilesV1 } from "../🟦️.ts";
import batchCase from "./archive-batch.json" with { type: "json" };

const locks = { request: async (name: string, _options: unknown, run: (lock: unknown) => Promise<unknown>) => run({ name, mode: "exclusive" }) } as unknown as Pick<LockManager, "request">;
const row = fixture.files.find(file => file.name === "three chunks")!;
const bytes = Uint8Array.from({ length: row.byteSize }, (_, i) => (i + row.seed + Math.floor(i / 65536) * 7) % 251);
const signal = () => new AbortController().signal;

async function archive(data = bytes) {
  const blobs = new Map<string, Uint8Array>();
  const reference = await writeByteFile(data.length, async (from, to) => data.slice(from, to), async rows => { for (const blob of rows) blobs.set(blob.hash, blob.bytes.slice()); });
  const roots = archiveByteFileRootsV1([reference]);
  const packed = await stagePortableArchiveBlobV1(new Uint8Array([1]), roots, BYTE_CONTENT_TREE, async link => blobs.get(link.hash), { signal: signal() });
  return { blobs, roots, packed, reference };
}

test("canonical portable restore holds an independently addressed tree across store instances", async () => {
  const hashes = [0, 65536, 131072].map(offset => blake3(bytes.subarray(offset, offset + 65536)));
  expect(Buffer.from(blake3(Buffer.concat(hashes))).toString("hex")).toBe(row.root);
  const { blobs, roots, packed } = await archive();
  const opened = await openPortableArchiveBlobV1(packed, { signal: signal() });
  const db = new IndexedDbDouble(), store = browserBlobStore({ factory: db.factory });
  const batches: string[][] = [];
  const counted = { ...store, pin: (...args: Parameters<typeof store.pin>) => {
    batches.push(args[1].map(blob => blob.hash));
    return store.pin(...args);
  } };
  const restored = await restoreArchiveByteFilesV1(counted, "archive-import", signal(), port => opened.restore(roots, BYTE_CONTENT_TREE, port, signal()));
  expect(batches).toHaveLength(1);
  expect([...batches[0]!].sort()).toEqual([...blobs.keys()].sort());
  const reopened = browserBlobStore({ factory: db.factory });
  expect(await reopened.holders()).toEqual(["archive-import"]);
  expect(db.rows(BLOB_DATABASE_NAME, "pinned")).toHaveLength(row.blobs);
  for (const [hash, content] of blobs) expect((await reopened.get(hash))?.bytes).toEqual(content);
  await restored.release();
  expect(await reopened.holders()).toEqual([]);
  expect(db.rows(BLOB_DATABASE_NAME, "pinned")).toHaveLength(0);
});

test("truncated content rolls back temporary custody without releasing another holder", async () => {
  const { roots, packed } = await archive();
  const db = new IndexedDbDouble(), store = browserBlobStore({ factory: db.factory });
  const shared = bytes.slice(0, 65536);
  await store.pin("existing-document", [{ hash: Buffer.from(blake3(shared)).toString("hex"), mediaType: "application/octet-stream", bytes: shared }]);
  const opened = await openPortableArchiveBlobV1(packed.slice(0, packed.size - 1), { signal: signal() });
  await expect(restoreArchiveByteFilesV1(store, "archive-bad", signal(), port => opened.restore(roots, BYTE_CONTENT_TREE, port, signal()))).rejects.toThrow();
  expect(await store.holders()).toEqual(["existing-document"]);
  expect(db.rows(BLOB_DATABASE_NAME, "pinned")[0]!.holders).toEqual(["existing-document"]);
});

test("archive restore flushes bounded batches and rolls back a partially pinned tree on cancellation", async () => {
  const size = batchCase.chunks * batchCase.chunkBytes;
  const data = Uint8Array.from({ length: size }, (_, i) => (i + Math.floor(i / batchCase.chunkBytes) * 7) % 251);
  const { roots, packed } = await archive(data);
  const expectedHashes = Array.from({ length: batchCase.chunks }, (_, index) =>
    blake3(data.subarray(index * batchCase.chunkBytes, (index + 1) * batchCase.chunkBytes)));
  expect(roots[0]!.hash).toBe(Buffer.from(blake3(Buffer.concat(expectedHashes))).toString("hex"));

  const opened = await openPortableArchiveBlobV1(packed, { signal: signal() });
  const db = new IndexedDbDouble(), store = browserBlobStore({ factory: db.factory });
  const batchSizes: number[] = [];
  const counted = { ...store, pin: (...args: Parameters<typeof store.pin>) => {
    batchSizes.push(args[1].length);
    return store.pin(...args);
  } };
  const full = signal();
  const restored = await restoreArchiveByteFilesV1(counted, "archive-full", full, port => opened.restore(roots, BYTE_CONTENT_TREE, port, full));
  expect(batchSizes).toEqual(batchCase.batches);
  expect(db.rows(BLOB_DATABASE_NAME, "pinned")).toHaveLength(batchCase.chunks + 1);
  await restored.release();

  const existing = data.slice(0, batchCase.chunkBytes);
  await store.pin("existing-document", [{ hash: Buffer.from(expectedHashes[0]!).toString("hex"), mediaType: "application/octet-stream", bytes: existing }]);
  batchSizes.length = 0;
  const cancelled = new AbortController();
  await expect(restoreArchiveByteFilesV1(counted, "archive-cancelled", cancelled.signal, port =>
    opened.restore(roots, BYTE_CONTENT_TREE, port, cancelled.signal, progress => {
      if (progress.blobs === batchCase.cancelAtBlob) cancelled.abort();
    }),
  )).rejects.toThrow();
  expect(batchSizes).toEqual([batchCase.batches[0]]);
  expect(await store.holders()).toEqual(["existing-document"]);
  expect(db.rows(BLOB_DATABASE_NAME, "pinned")).toHaveLength(1);
  expect(db.rows(BLOB_DATABASE_NAME, "pinned")[0]!.holders).toEqual(["existing-document"]);
});

test("the browser library persists, duplicates and purges the exact restored mesh roster", async () => {
  const { roots, packed, reference } = await archive();
  const running = signal();
  const opened = await openPortableArchiveBlobV1(packed, { signal: running });
  const blobs = browserBlobStore({ factory: new IndexedDbDouble().factory, budget: 0 });
  const restored = await restoreArchiveByteFilesV1(blobs, "temporary", running, port => opened.restore(roots, BYTE_CONTENT_TREE, port, running));
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  const ids = ["source", "duplicate"];
  const library = browserLibraryV1(store, blobs, () => ids.shift()!, locks);
  const id = await library.create("Mesh document", "s.block.3d");
  const source = { holder: restored.holder, hashes: restored.value.contentHashes };
  const references = await withActiveBrowserCustodyV1(store, locks, id, async ({custody}) => {
    const held = await keepBrowserImagesV1(blobs, id, [storedReferenceLine([reference])!], running, undefined, source, undefined, custody);
    expect(await store.write(id, Uint8Array.of(1), null, { references: held, custody })).toMatchObject({ ok: true });
    return held;
  });
  await restored.release();
  expect(await store.references(id)).toEqual([...source.hashes].sort());
  expect(await blobs.holders()).toEqual([browserCustodyHolderV1("source",1)]);

  const copy = await library.duplicate(id, "Mesh document copy");
  expect(await store.references(copy)).toEqual(references);
  expect(await library.file(copy)).toEqual(await library.file(id, { archive: Uint8Array.of(1), schema: "s.block.3d", name: "Mesh document copy", references }));
  await library.remove(id);
  await library.purge(id);
  expect(await blobs.holders()).toEqual([browserCustodyHolderV1("duplicate",1)]);
  for (const hash of references) expect((await blobs.get(hash))?.pinned).toBe(true);
  await library.remove(copy);
  await library.purge(copy);
  expect(await blobs.holders()).toEqual([]);
  for (const hash of references) expect(await blobs.get(hash)).toBeUndefined();
});

test("interrupted archive custody keeps its source and can resume before cache eviction", async () => {
  const size = batchCase.chunks * batchCase.chunkBytes;
  const data = Uint8Array.from({ length: size }, (_, i) => (i + Math.floor(i / batchCase.chunkBytes) * 7) % 251);
  const { blobs, roots, packed, reference } = await archive(data);
  const opened = await openPortableArchiveBlobV1(packed, { signal: signal() });
  const db = new IndexedDbDouble(), store = browserBlobStore({ factory: db.factory, budget: 0 });
  const restored = await restoreArchiveByteFilesV1(store, "temporary", signal(), port => opened.restore(roots, BYTE_CONTENT_TREE, port, signal()));
  const source = { holder: restored.holder, hashes: restored.value.contentHashes };
  const lines = [storedReferenceLine([reference])!];
  const abort = new AbortController();
  let batches = 0;
  await expect(withBrowserCustodyV1(locks, "example", permit => keepBrowserImagesV1({ ...store, async hold(...args) {
    const missing = await store.hold(...args);
    batches += 1;
    if (batches === batchCase.cancelAfterCustodyBatches) abort.abort();
    return missing;
  } }, "example", lines, abort.signal, undefined, source, undefined, {generation:1,permit}))).rejects.toThrow();
  expect(await store.holders()).toEqual([browserCustodyHolderV1("example",1), "temporary"]);
  await withBrowserCustodyV1(locks, "example", permit => keepBrowserImagesV1(store, "example", lines, signal(), undefined, source, undefined, {generation:1,permit}));
  await restored.release();
  const reopened = browserBlobStore({ factory: db.factory, budget: 0 });
  expect(await reopened.holders()).toEqual([browserCustodyHolderV1("example",1)]);
  for (const [hash, content] of blobs) expect((await reopened.get(hash))?.bytes).toEqual(content);
});

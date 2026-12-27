import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import { browserBlobStore, BLOB_DATABASE_NAME } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { BYTE_CONTENT_TREE } from "../../../../../../../🏪️store/📦️blob/🌳️closure/🧱️bytes/🟦️.ts";
import { openPortableArchiveBlobV1, stagePortableArchiveBlobV1 } from "../../../../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🌐️browser/🟦️.ts";
import { writeByteFile } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import fixture from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🧪️tests/🧫️fixtures/🔣️.json";
import { archiveByteFileRootsV1, restoreArchiveByteFilesV1 } from "../🟦️.ts";

const row = fixture.files.find(file => file.name === "three chunks")!;
const bytes = Uint8Array.from({ length: row.byteSize }, (_, i) => (i + row.seed + Math.floor(i / 65536) * 7) % 251);
const signal = () => new AbortController().signal;

async function archive() {
  const blobs = new Map<string, Uint8Array>();
  const reference = await writeByteFile(bytes.length, async (from, to) => bytes.slice(from, to), async rows => { for (const blob of rows) blobs.set(blob.hash, blob.bytes.slice()); });
  const roots = archiveByteFileRootsV1([reference]);
  const packed = await stagePortableArchiveBlobV1(new Uint8Array([1]), roots, BYTE_CONTENT_TREE, async link => blobs.get(link.hash), { signal: signal() });
  return { blobs, roots, packed };
}

test("canonical portable restore holds an independently addressed tree across store instances", async () => {
  const hashes = [0, 65536, 131072].map(offset => blake3(bytes.subarray(offset, offset + 65536)));
  expect(Buffer.from(blake3(Buffer.concat(hashes))).toString("hex")).toBe(row.root);
  const { blobs, roots, packed } = await archive();
  const opened = await openPortableArchiveBlobV1(packed, { signal: signal() });
  const db = new IndexedDbDouble(), store = browserBlobStore({ factory: db.factory });
  const restored = await restoreArchiveByteFilesV1(store, "archive-import", port => opened.restore(roots, BYTE_CONTENT_TREE, port, signal()));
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
  await expect(restoreArchiveByteFilesV1(store, "archive-bad", port => opened.restore(roots, BYTE_CONTENT_TREE, port, signal()))).rejects.toThrow();
  expect(await store.holders()).toEqual(["existing-document"]);
  expect(db.rows(BLOB_DATABASE_NAME, "pinned")[0]!.holders).toEqual(["existing-document"]);
});

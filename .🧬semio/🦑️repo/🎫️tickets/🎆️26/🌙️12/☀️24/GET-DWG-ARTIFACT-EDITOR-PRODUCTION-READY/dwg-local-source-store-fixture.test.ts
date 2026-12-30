import { test, expect } from 'bun:test';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { blake3 } from '@noble/hashes/blake3.js';
import { bytesToHex } from '@noble/hashes/utils.js';

const load = (path: string) => import(pathToFileURL(resolve(process.cwd(), path)).href);

test('owned byte-tree pins survive store recreation and require the actual holder', async () => {
  const { browserBlobStore } = await load('🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts');
  const { IndexedDbDouble } = await load('🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts');
  const { writeByteFile, readByteFile } = await load('🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts');
  const db = new IndexedDbDouble();
  const holder = 'fixture-original-document-holder';
  const data = Uint8Array.from({ length: 10037 }, (_, i) => (i * 43 + 29) & 255);
  const first = browserBlobStore({ factory: db.factory });
  let count = 0;
  const ref = await writeByteFile(data.length, async (from: number, to: number) => data.slice(from, to), async (blobs: readonly { hash: string; bytes: Uint8Array }[]) => {
    for (const blob of blobs) { expect(blob.hash).toBe(bytesToHex(blake3(blob.bytes))); count++; }
    await first.pin(holder, blobs.map(blob => ({ ...blob, mediaType: 'application/octet-stream' })));
  });
  expect(count).toBeGreaterThan(0);
  const reopened = browserBlobStore({ factory: db.factory });
  expect(await reopened.holders()).toContain(holder);
  expect(await reopened.get(ref.root, 'foreign-holder')).toBeUndefined();
  const restored = await readByteFile(ref, async (hash: string) => (await reopened.get(hash, holder))?.bytes);
  expect(restored).toEqual(data);
  await reopened.acknowledge(holder);
  expect(await reopened.get(ref.root, holder)).toBeUndefined();
});


test("held local-source event schema admits complete provenance and refuses partial identities", async () => {
  const { default: Ajv } = await import("ajv");
  const schema = await Bun.file(resolve(process.cwd(), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY/dwg-local-source-events.schema.json")).json();
  const check = new Ajv({ strict: false }).compile(schema);
  const file = { root: "a".repeat(64), byteLength: 10037 };
  const prepared = { version: 1, event: "prepared", operationId: "op-1", holder: "local-holder-1", documentId: "doc-1", pluginId: "stdio-cad", appId: "dwg-editor", formatKind: "s.stdio.dwg@ac1024", baseRevision: "2", source: file, archive: file };
  expect(check(prepared)).toBe(true);
  expect(check({ version: 1, event: "committed", operationId: "op-1", documentId: "doc-1", baseRevision: "2", publicationReceipt: "receipt-1" })).toBe(true);
  expect(check({ version: 1, event: "retired", operationId: "op-1", reason: "cancelled" })).toBe(true);
  expect(check({ ...prepared, baseRevision: "-1" })).toBe(false);
  expect(check({ ...prepared, documentId: "" })).toBe(false);
  expect(check({ ...prepared, source: { ...file, root: "not-a-hash" } })).toBe(false);
  const { archive, ...missing } = prepared;
  expect(check(missing)).toBe(false);
});

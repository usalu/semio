/** 🧪️ A scene's byte file URL becomes a loadable object URL, over the neutral byte file fixture and an in-repo IndexedDB
 * double, with `@noble/hashes` as the address oracle. Run with `bun test` or `node --test`. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { blake3 } from "@noble/hashes/blake3.js";

import { byteFileUrl } from "../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { browserBlobStore } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { byteFileSources } from "../🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("../../../../../../🏪️store/🔄️sync/🫧️blob-transfer/🧪️tests/🧫️fixtures/🧱️byte-files/🔣️.json", import.meta.url), "utf8"));
const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");

function tree(size: number, seed: number) {
  const bytes = Buffer.alloc(size);
  for (let at = 0; at < size; at += 1) bytes[at] = ((at + seed + Math.floor(at / 65536) * 7) % 251) ^ (at % 65536 === 0 ? Math.floor(at / 65536 / 251) : 0);
  const blobs: { hash: string; mediaType: string; bytes: Uint8Array }[] = [];
  const put = (blob: Uint8Array) => {
    const hash = blake3(blob);
    blobs.push({ hash: hex(hash), mediaType: "application/octet-stream", bytes: Uint8Array.from(blob) });
    return Buffer.from(hash);
  };
  let layer: Buffer[] = [];
  for (let at = 0; at < size; at += 65536) layer.push(put(bytes.subarray(at, at + 65536)));
  while (layer.length > 1) {
    const above: Buffer[] = [];
    for (let at = 0; at < layer.length; at += 2048) above.push(put(Buffer.concat(layer.slice(at, at + 2048))));
    layer = above;
  }
  return { bytes, blobs, root: hex(layer[0]!) };
}

async function settle(sources: ReturnType<typeof byteFileSources>, url: string): Promise<string> {
  for (;;) {
    try {
      return sources.suspend(url);
    } catch (thrown) {
      if (!(thrown instanceof Promise)) throw thrown;
      await thrown;
    }
  }
}

test("the URL of a stored file loads its bytes, from the device or a shared source", { timeout: 120_000 }, async () => {
  for (const row of fixture.files) {
    const { bytes, blobs, root } = tree(row.byteSize, row.seed);
    assert.equal(root, row.root, row.name);
    const store = browserBlobStore({ factory: new IndexedDbDouble().factory });
    const elsewhere = new Map(blobs.slice(0, 1).map((blob) => [blob.hash, blob.bytes]));
    await store.pin("test", blobs.slice(1));
    const sources = byteFileSources(() => ({ store, missing: async (hash) => elsewhere.get(hash) }));
    const url = byteFileUrl({ root, byteSize: row.byteSize })!;
    const loadable = await settle(sources, url);
    assert.ok(Buffer.from(await (await fetch(loadable)).arrayBuffer()).equals(bytes), row.name);
    assert.deepEqual(sources.progress(url), { read: row.byteSize, total: row.byteSize });
    assert.equal(sources.suspend(url), loadable);
  }
});

test("a file nobody holds fails and can be asked again", async () => {
  const { blobs, root } = tree(70_000, 3);
  const store = browserBlobStore({ factory: new IndexedDbDouble().factory });
  const sources = byteFileSources(() => ({ store, missing: async () => undefined }));
  const url = byteFileUrl({ root, byteSize: 70_000 })!;
  await assert.rejects(settle(sources, url), { code: "blob.missing" });
  await store.pin("test", blobs);
  assert.match(await settle(sources, url), /^blob:/);
});

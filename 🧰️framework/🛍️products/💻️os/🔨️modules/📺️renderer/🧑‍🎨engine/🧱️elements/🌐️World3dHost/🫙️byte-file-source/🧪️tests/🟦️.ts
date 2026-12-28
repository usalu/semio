/** 🧪️ A scene's byte file URL becomes a loadable object URL, over the neutral byte file fixture and an in-repo IndexedDB
 * double, with `@noble/hashes` as the address oracle. Run with `bun test`. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "bun:test";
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
  sources.resetFailed(url);
  assert.match(await settle(sources, url), /^blob:/);
});

test("releasing one viewport keeps shared mesh bytes live and releasing the last cancels the read", async () => {
  const size = 17;
  const { bytes, root } = tree(size, 3);
  const url = byteFileUrl({ root, byteSize: size })!;
  const started = Promise.withResolvers<AbortSignal>();
  let requests = 0;
  const sources = byteFileSources(() => ({
    store: { get: async () => undefined },
    missing: async (_hash, _stored, signal) => {
      requests++;
      if (requests > 1) return bytes;
      assert.ok(signal);
      started.resolve(signal);
      return new Promise<never>((_, reject) => signal.addEventListener("abort", () => reject(signal.reason), { once: true }));
    },
  }));
  const releaseModel = sources.retain(url);
  const releaseViewer = sources.retain(url);
  const suspendUntilLoaded = () => {
    try {
      sources.suspend(url);
    } catch (pending) {
      assert.ok(pending instanceof Promise);
      return pending;
    }
    throw new Error("expected a pending mesh read");
  };
  const model = suspendUntilLoaded();
  const viewer = suspendUntilLoaded();
  assert.equal(model, viewer);
  const signal = await started.promise;
  assert.equal(requests, 1);
  assert.deepEqual(sources.downloading(url), { key: url, read: 0, total: size });
  releaseModel();
  await Promise.resolve();
  assert.equal(signal.aborted, false);
  releaseViewer();
  await Promise.all([model, viewer]);
  assert.equal(signal.aborted, true);
  assert.equal(sources.downloading(url), undefined);

  const releaseResumed = sources.retain(url);
  try {
    const loadable = await sources.load(url);
    assert.deepEqual(Buffer.from(await (await fetch(loadable)).arrayBuffer()), bytes);
  } finally {
    releaseResumed();
  }
});

test("releasing a mesh during read completion leaves a ready URL or a typed cancellation", async () => {
  const size = 17;
  const { bytes, root } = tree(size, 3);
  const url = byteFileUrl({ root, byteSize: size })!;
  for (let delay = 0; delay < 15; delay++) {
    const released = Promise.withResolvers<void>();
    const sources = byteFileSources(() => ({
      store: { get: async () => undefined },
      missing: async () => {
        void (async () => {
          for (let turn = 0; turn < delay; turn++) await Promise.resolve();
          release();
          released.resolve();
        })();
        return bytes;
      },
    }));
    const release = sources.retain(url);
    await sources.load(url).then(async loadable => {
      try {
        assert.deepEqual(Buffer.from(await (await fetch(loadable)).arrayBuffer()), bytes);
      } finally {
        URL.revokeObjectURL(loadable);
      }
    }, error => assert.equal(error?.name, "AbortError"));
    await released.promise;
  }
});

test("preview delivery assembles verified leaf blobs without a full-file typed array", async () => {
  const size = 2 * 65536 + 31;
  const { bytes, blobs, root } = tree(size, 6);
  const remote = new Map(blobs.map(blob => [blob.hash, blob.bytes]));
  const sources = byteFileSources(() => ({
    store: { get: async () => undefined },
    missing: async hash => remote.get(hash),
  }));
  const NativeBlob = globalThis.Blob;
  const assembly: number[][] = [];
  class TracedBlob extends NativeBlob {
    constructor(parts: BlobPart[] = [], options?: BlobPropertyBag) {
      super(parts, options);
      assembly.push(parts.map(part => part instanceof NativeBlob ? -part.size : ArrayBuffer.isView(part) ? part.byteLength : 0));
    }
  }
  let loadable: string | undefined;
  try {
    globalThis.Blob = TracedBlob;
    const url = byteFileUrl({ root, byteSize: size })!;
    loadable = await sources.load(url);
    assert.deepEqual(assembly, [[65536], [65536], [31], [-65536, -65536, -31]]);
    assert.ok(Buffer.from(await (await fetch(loadable)).arrayBuffer()).equals(bytes));
  } finally {
    globalThis.Blob = NativeBlob;
    if (loadable) URL.revokeObjectURL(loadable);
  }
});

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
import { openWorldGlbSource } from "../../🧩️glb-surface/🟦️.tsx";
import { createWorldMeshLoading } from "../../⏳️mesh-loading/🟦️.ts";
import { createWorldMeshOpeningV1 } from "../../⏳️mesh-loading/🛫️opening/🟦️.ts";
import opening from "./opening.json";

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
  const release = sources.retain(url);
  try { for (;;) {
    try {
      return sources.suspend(url);
    } catch (thrown) {
      if (!(thrown instanceof Promise)) throw thrown;
      await thrown;
    }
  } } finally { release(); }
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
    assert.equal(sources.resolvedUrl(url), loadable);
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


test("individual abort releases only its own byte-file reader", async () => {
  const cases: { name: string; readers: number; cancel: number; sharedAbort: boolean }[] = JSON.parse(readFileSync(new URL("./cancellation.json", import.meta.url), "utf8")).cases;
  for (const row of cases) {
    const { bytes, root } = tree(17, 7);
    const url = byteFileUrl({ root, byteSize: bytes.length })!;
    const started = Promise.withResolvers<AbortSignal>();
    const response = Promise.withResolvers<Uint8Array | undefined>();
    let calls = 0;
    const sources = byteFileSources(() => ({ store: { get: async () => undefined }, missing: async (_hash, _stored, signal) => {
      calls++; assert.ok(signal); started.resolve(signal);
      return new Promise((resolve, reject) => {
        signal.addEventListener("abort", () => reject(signal.reason), { once: true });
        response.promise.then(resolve, reject);
      });
    } }));
    const controllers = Array.from({ length: row.readers }, () => new AbortController());
    const listeners = controllers.map(({ signal }) => {
      const add = signal.addEventListener.bind(signal), remove = signal.removeEventListener.bind(signal);
      const count = { added: 0, removed: 0 };
      signal.addEventListener = ((type: string, ...args: unknown[]) => { if (type === "abort") count.added++; return add(type, ...args as [EventListenerOrEventListenerObject]); }) as typeof signal.addEventListener;
      signal.removeEventListener = ((type: string, ...args: unknown[]) => { if (type === "abort") count.removed++; return remove(type, ...args as [EventListenerOrEventListenerObject]); }) as typeof signal.removeEventListener;
      return count;
    });
    const readers = controllers.map(controller => sources.load(url, controller.signal));
    const canceled = readers.slice(0, row.cancel).map(reader => assert.rejects(reader, { name: "AbortError" }));
    const shared = await started.promise;
    for (const controller of controllers.slice(0, row.cancel)) controller.abort();
    await Promise.all(canceled);
    for (const count of listeners.slice(0, row.cancel)) assert.deepEqual(count, { added: 1, removed: 1 });
    await Promise.resolve();
    assert.equal(shared.aborted, row.sharedAbort, row.name);
    assert.equal(calls, 1, row.name);
    if (!row.sharedAbort) {
      response.resolve(bytes);
      const ready = await readers[row.cancel]!;
      assert.deepEqual(Buffer.from(await (await fetch(ready)).arrayBuffer()), bytes);
      URL.revokeObjectURL(ready);
    }
  }
});

test("preaborted reads do not start and abort listeners are removed on both outcomes", async () => {
  const { bytes, root } = tree(17, 8);
  const url = byteFileUrl({ root, byteSize: bytes.length })!;
  let calls = 0;
  const started = Promise.withResolvers<void>();
  const response = Promise.withResolvers<Uint8Array | undefined>();
  const sources = byteFileSources(() => ({ store: { get: async () => { calls++; return undefined; } }, missing: async () => { started.resolve(); return response.promise; } }));
  const pre = new AbortController(); pre.abort();
  await assert.rejects(sources.load(url, pre.signal), { name: "AbortError" });
  assert.equal(calls, 0);
  const controller = new AbortController();
  const signal = controller.signal;
  const add = signal.addEventListener.bind(signal), remove = signal.removeEventListener.bind(signal);
  let added = 0, removed = 0;
  signal.addEventListener = ((type: string, ...args: unknown[]) => { if (type === "abort") added++; return add(type, ...args as [EventListenerOrEventListenerObject]); }) as typeof signal.addEventListener;
  signal.removeEventListener = ((type: string, ...args: unknown[]) => { if (type === "abort") removed++; return remove(type, ...args as [EventListenerOrEventListenerObject]); }) as typeof signal.removeEventListener;
  const pending = sources.load(url, signal);
  await started.promise;
  response.resolve(bytes);
  const ready = await pending;
  assert.equal(added, 1); assert.equal(removed, 1);
  URL.revokeObjectURL(ready);
});


test("completed unleased sources evict least recently used URLs exactly once", async () => {
  const fixture = JSON.parse(readFileSync(new URL("./eviction.json", import.meta.url), "utf8"));
  const files = fixture.cases.map((row: { bytes: number; seed: number }) => tree(row.bytes, row.seed));
  const blobs = new Map<string, Uint8Array>(files.flatMap((file: ReturnType<typeof tree>) => file.blobs.map(blob => [blob.hash, blob.bytes] as [string, Uint8Array])));
  const sources = byteFileSources(() => ({ store: { get: async () => undefined }, missing: async hash => blobs.get(hash) }), { maxBytes: fixture.maxBytes, maxEntries: fixture.maxEntries });
  const urls = files.map((file: ReturnType<typeof tree>) => byteFileUrl({ root: file.root, byteSize: file.bytes.length })!);
  const events: [string, string][] = [];
  const unsubscribe = sources.onEvicted((source, object) => events.push([source, object]));
  const first = await sources.load(urls[0]!);
  const second = await sources.load(urls[1]!);
  assert.equal(await sources.load(urls[0]!), first);
  const third = await sources.load(urls[2]!);
  await Promise.resolve();
  assert.deepEqual(events, [[urls[1], second]]);
  assert.equal(sources.resolvedUrl(urls[0]!), first);
  assert.equal(sources.resolvedUrl(urls[1]!), undefined);
  await assert.rejects(fetch(second));
  const replacement = await sources.load(urls[1]!);
  assert.notEqual(replacement, second);
  assert.equal(events.filter(([, value]) => value === second).length, 1);
  unsubscribe(); unsubscribe();
  void third;
});

test("active leases protect oversize sources and ownerless suspense is refused", async () => {
  const { bytes, blobs, root } = tree(17, 15);
  const url = byteFileUrl({ root, byteSize: bytes.length })!;
  const remote = new Map(blobs.map(blob => [blob.hash, blob.bytes]));
  const sources = byteFileSources(() => ({ store: { get: async () => undefined }, missing: async hash => remote.get(hash) }), { maxBytes: 1, maxEntries: 1 });
  assert.throws(() => sources.suspend(url), /lease/);
  const release = sources.retain(url);
  const object = await sources.load(url);
  await Promise.resolve();
  assert.equal(sources.suspend(url), object);
  assert.deepEqual(Buffer.from(await (await fetch(object)).arrayBuffer()), bytes);
  const evicted: string[] = [];
  sources.onEvicted((_source, value) => evicted.push(value));
  release(); release();
  await Promise.resolve();
  assert.deepEqual(evicted, [object]);
  assert.equal(sources.resolvedUrl(url), undefined);
  await assert.rejects(fetch(object));
});


test("reacquisition before delayed eviction protects the exact live entry", async () => {
  const { bytes, blobs, root } = tree(17, 16);
  const url = byteFileUrl({ root, byteSize: bytes.length })!;
  const remote = new Map(blobs.map(blob => [blob.hash, blob.bytes]));
  const sources = byteFileSources(() => ({ store: { get: async () => undefined }, missing: async hash => remote.get(hash) }), { maxBytes: 0, maxEntries: 0 });
  const revoked: string[] = [];
  const unsubscribe = sources.onEvicted((_source, object) => revoked.push(object));
  const first = sources.retain(url);
  const object = await sources.load(url);
  first();
  const second = sources.retain(url);
  await Promise.resolve();
  assert.equal(sources.resolvedUrl(url), object);
  assert.deepEqual(revoked, []);
  second();
  await Promise.resolve();
  assert.deepEqual(revoked, [object]);
  const third = sources.retain(url);
  const replacement = await sources.load(url);
  assert.notEqual(replacement, object);
  unsubscribe();
  third();
  await Promise.resolve();
  assert.deepEqual(revoked, [object]);
  assert.equal(sources.resolvedUrl(url), undefined);
});


test("eviction notification can acquire another idle source without revoking it", async () => {
  const files = [tree(17, 18), tree(17, 19), tree(17, 20)];
  const blobs = new Map(files.flatMap(file => file.blobs.map(blob => [blob.hash, blob.bytes] as [string, Uint8Array])));
  const urls = files.map(file => byteFileUrl({ root: file.root, byteSize: file.bytes.length })!);
  const sources = byteFileSources(() => ({ store: { get: async () => undefined }, missing: async hash => blobs.get(hash) }), { maxBytes: 34, maxEntries: 2 });
  const first = await sources.load(urls[0]!);
  const second = await sources.load(urls[1]!);
  let held: (() => void) | undefined;
  const evicted: string[] = [];
  sources.onEvicted((_source, object) => { evicted.push(object); if (object === first) held = sources.retain(urls[1]!); });
  await sources.load(urls[2]!);
  await Promise.resolve();
  assert.deepEqual(evicted, [first]);
  assert.equal(sources.resolvedUrl(urls[1]!), second);
  assert.deepEqual(Buffer.from(await (await fetch(second)).arrayBuffer()), files[1]!.bytes);
  held!();
  await Promise.resolve();
  assert.equal(sources.resolvedUrl(urls[1]!), second);
});


test("an oversize standalone load can start reading before its cache lease retires", async () => {
  const { bytes, blobs, root } = tree(17, 21);
  const remote = new Map(blobs.map(blob => [blob.hash, blob.bytes]));
  const sources = byteFileSources(() => ({ store: { get: async () => undefined }, missing: async hash => remote.get(hash) }), { maxBytes: 0, maxEntries: 0 });
  const object = await sources.load(byteFileUrl({ root, byteSize: bytes.length })!);
  assert.deepEqual(Buffer.from(await (await fetch(object)).arrayBuffer()), bytes);
});

test("a placed retained mesh starts reading before the canvas and shares the same bytes at handover", async () => {
  const { bytes, blobs, root } = tree(opening.byteSize, opening.seed);
  const url = byteFileUrl({ root, byteSize: bytes.length })!;
  const factory = new IndexedDbDouble().factory;
  const store = browserBlobStore({ factory });
  await store.pin("opening", blobs);
  const previous = Object.getOwnPropertyDescriptor(globalThis, "indexedDB");
  Object.defineProperty(globalThis, "indexedDB", { configurable: true, value: factory });
  const loading = createWorldMeshLoading();
  const preCanvas = createWorldMeshOpeningV1(loading, openWorldGlbSource);
  const sources: ReturnType<typeof openWorldGlbSource>[] = [];
  try {
    preCanvas.want([url]);
    assert.equal(loading.getSnapshot().pending, opening.pendingBeforeCanvas);
    const mounted = openWorldGlbSource(url);
    assert.ok(mounted);
    sources.push(mounted);
    preCanvas.handover();
    assert.equal(loading.getSnapshot().pending, 0);
    const objectUrl = await mounted.ready;
    assert.equal(typeof objectUrl, "string");
    assert.deepEqual(Buffer.from(await (await fetch(String(objectUrl))).arrayBuffer()), bytes);
  } finally {
    preCanvas.release();
    for (const source of sources) source?.release();
    if (previous) Object.defineProperty(globalThis, "indexedDB", previous);
    else Reflect.deleteProperty(globalThis, "indexedDB");
  }
});

test("releasing one opening settles its waiter and keeps the shared transfer for the mounted renderer", async () => {
  const { bytes, root } = tree(opening.byteSize, opening.seed);
  const url = byteFileUrl({ root, byteSize: bytes.length })!;
  const read = Promise.withResolvers<Uint8Array>();
  const started = Promise.withResolvers<AbortSignal>();
  let requests = 0;
  const sources = byteFileSources(() => ({
    store: { get: async () => undefined },
    missing: async (_hash, _read, signal) => {
      requests++;
      assert.ok(signal);
      started.resolve(signal);
      return read.promise;
    },
  }));
  const first = sources.open(url);
  const second = sources.open(url);
  try {
    const signal = await started.promise;
    const cancelled = assert.rejects(first.ready, { name: "AbortError" });
    first.release();
    first.release();
    await cancelled;
    assert.equal(signal.aborted, false);
    assert.equal(requests, opening.sharedReads);
    read.resolve(bytes);
    const objectUrl = await second.ready;
    assert.equal(sources.suspend(url), objectUrl);
    assert.deepEqual(Buffer.from(await (await fetch(objectUrl)).arrayBuffer()), bytes);
  } finally { first.release(); second.release(); }
});

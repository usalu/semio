import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import originalFixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🗄️document-originals/🧫️fixtures/🔣️.json" with { type: "json" };

import folderFixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🌐️browser/🧪️tests/🧫️cases.json" with { type: "json" };

const entrypoint = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts");
const bundle = await Bun.build({ entrypoints: [entrypoint], target: "browser", format: "esm", write: false });
assert.ok(bundle.success, bundle.logs.join("\n"));
const originals = await Bun.build({ entrypoints: [resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🗄️document-originals/🟦️.ts")], target: "browser", format: "esm", write: false });
assert.ok(originals.success, originals.logs.join("\n"));
const folders = await Bun.build({ entrypoints: [resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts")], target: "browser", format: "esm", write: false });
assert.ok(folders.success, folders.logs.join("\n"));
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    const url = new URL(request.url);
    if (url.pathname === "/store.js") return new Response(bundle.outputs[0], { headers: { "content-type": "text/javascript" } });
    if (url.pathname === "/folders.js") return new Response(folders.outputs[0], { headers: { "content-type": "text/javascript" } });
    if (url.pathname === "/originals.js") return new Response(originals.outputs[0], { headers: { "content-type": "text/javascript" } });
    return new Response("<!doctype html><title>Browser blob retention</title>", { headers: { "content-type": "text/html" } });
  },
});
try {
  const channel = !existsSync(chromium.executablePath()) && process.platform === "darwin" && existsSync("/Applications/Google Chrome.app") ? "chrome" : undefined;
  const browser = await chromium.launch({ channel });
  try {
    const context = await browser.newContext();
    const page = await context.newPage();
    await page.goto(server.url.href);
    const result = await page.evaluate(async ({ holdBatch, blobs }) => {
      const moduleUrl = "/store.js";
      const { browserBlobStore } = await import(moduleUrl);
      const store = browserBlobStore({ factory: indexedDB });
      const { source, destination, pinned, cached, ordered, missing, cancelAfter } = holdBatch;
      const hash = (name: string) => blobs[name as keyof typeof blobs].hash;
      const blob = (name: string) => {
        const { seed, length } = blobs[name as keyof typeof blobs];
        return { hash: hash(name), mediaType: "application/octet-stream", bytes: Uint8Array.from({ length }, (_, at) => (seed * 31 + at * 7 + (at >> 8)) & 255) };
      };
      await store.pin(source, pinned.map(blob));
      await store.cache(cached.map(blob));
      const absent = await store.hold(destination, [ordered[0]!, ...missing, ...ordered].map(hash));
      const cancelled = [];
      for (const stop of cancelAfter) {
        const controller = new AbortController();
        const completed: number[] = [];
        const refused = await store.hold(destination, ordered.map(hash), {
          signal: controller.signal,
          onProgress: (progress: { completed: number; completedBytes: number }) => {
            completed.push(progress.completedBytes);
            if (progress.completed === stop) controller.abort();
          },
        }).then(() => false, (error: unknown) => error === controller.signal.reason);
        cancelled.push({ refused, completed, holders: await store.holders() });
      }
      const accepted = await store.hold(destination, ordered.map(hash));
      return { absent, cancelled, accepted };
    }, fixture);
    assert.deepEqual(result.absent, fixture.holdBatch.missing.map(name => fixture.blobs[name as keyof typeof fixture.blobs].hash));
    assert.deepEqual(result.cancelled, fixture.holdBatch.cancelAfter.map(stop => ({ refused: true, completed: fixture.holdBatch.progressBytes.slice(0, stop), holders: [fixture.holdBatch.source] })));
    assert.deepEqual(result.accepted, []);
    await page.close();
    const reopened = await context.newPage();
    await reopened.goto(server.url.href);
    const retained = await reopened.evaluate(async ({ holdBatch, blobs }) => {
      const moduleUrl = "/store.js";
      const { browserBlobStore } = await import(moduleUrl);
      const store = browserBlobStore({ factory: indexedDB });
      await store.acknowledge(holdBatch.source);
      const values = await Promise.all([...new Set(holdBatch.ordered)].map(async name => {
        const expected = blobs[name as keyof typeof blobs];
        const blob = await store.get(expected.hash);
        return blob?.pinned === true && blob.bytes.length === expected.length &&
          blob.bytes.every((byte: number, at: number) => byte === (expected.seed * 31 + at * 7 + (at >> 8)) % 256);
      }));
      return { holders: await store.holders(), values };
    }, fixture);
    assert.deepEqual(retained, { holders: [fixture.holdBatch.destination], values: [true, true] });
    console.log("Chromium IndexedDB retained the complete batch across tab reopening and rolled back both cancellation points.");
    const pending = await reopened.evaluate(async ({ active, orphan, unmanaged }) => {
      const storageUrl = "/store.js", originalsUrl = "/originals.js";
      const { browserBlobStore } = await import(storageUrl);
      const { browserDocumentOriginals } = await import(originalsUrl);
      const store = browserBlobStore({ factory: indexedDB });
      const owners = { saved: async () => [], open: async () => [], claim: () => undefined };
      const bytes = Uint8Array.from({ length: active.length }, (_, at) => (active.seed * 31 + at * 7 + (at >> 8) + (at >> 16) * 13) & 255);
      type BlobInput = { hash: string; mediaType: string; bytes: Uint8Array };
      const first = Promise.withResolvers<{ holder: string; input: BlobInput }>();
      const release = Promise.withResolvers<void>();
      const retaining = browserDocumentOriginals(() => ({
        ...store,
        async pin(holder: string, inputs: BlobInput[], options: unknown) {
          await store.pin(holder, inputs, options);
          first.resolve({ holder, input: inputs[0]! });
          await release.promise;
        },
      }), owners);
      const kept = retaining.keeperFor(undefined).keep(new Blob([bytes]), "image/png", { signal: new AbortController().signal, progress() {} });
      (globalThis as typeof globalThis & { finishOriginal: () => Promise<string> }).finishOriginal = async () => {
        release.resolve();
        return kept;
      };
      const { holder, input } = await Promise.race([first.promise, kept.then(() => { throw new Error("Missing browser pending holder"); })]);
      const lockHeld = (await navigator.locks.query()).held?.some(lock => lock.name === holder);
      await store.pin(orphan.holder, [input]);
      await store.pin(unmanaged, [input]);
      return { lockHeld, holder };
    }, originalFixture.pendingCustody);
    assert.ok(pending.lockHeld);
    const collector = await context.newPage();
    await collector.goto(server.url.href);
    const released = await collector.evaluate(async () => {
      const storageUrl = "/store.js", originalsUrl = "/originals.js";
      const { browserBlobStore } = await import(storageUrl);
      const { browserDocumentOriginals } = await import(originalsUrl);
      const store = browserBlobStore({ factory: indexedDB });
      const owners = { saved: async () => [], open: async () => [], claim: () => undefined };
      await browserDocumentOriginals(() => store, owners).collect();
      return store.holders();
    });
    assert.ok(released.includes(pending.holder));
    assert.ok(released.includes(originalFixture.pendingCustody.unmanaged));
    assert.ok(!released.includes(originalFixture.pendingCustody.orphan.holder));
    const address = await reopened.evaluate(() => (globalThis as typeof globalThis & { finishOriginal: () => Promise<string> }).finishOriginal());
    assert.match(address, /^[a-f0-9]{64}$/);
    const finalHolders = await collector.evaluate(async () => {
      const storageUrl = "/store.js";
      const { browserBlobStore } = await import(storageUrl);
      return browserBlobStore({ factory: indexedDB }).holders();
    });
    assert.ok(!finalHolders.includes(pending.holder));
    assert.ok(finalHolders.some((holder: string) => holder.startsWith(`document-original:${address}:`)));
    console.log("Chromium Web Locks protected an active original across tabs and allowed crashed temporary custody to be released.");
    const snapshot = folderFixture.snapshots[0]!;
    const revisions = await collector.evaluate(async (vector) => {
      const moduleUrl = "/folders.js";
      const { indexedDbDocumentRecordsV1, sharedBrowserFolderV1 } = await import(moduleUrl);
      const records = indexedDbDocumentRecordsV1(indexedDB);
      const path = "/@browser/os", documentId = "atomic-browser-archive", key = path + "\n" + documentId;
      const commit = (text: string, format: number, savedAtMs: number, signal?: AbortSignal) => {
        const archive = new TextEncoder().encode(text);
        return records.commit({ key, path, documentId, format, bytes: archive.length, savedAtMs }, archive, signal);
      };
      await commit(vector.prior, 1, 1);
      const prior = records.read(key);
      const replace = commit(vector.future, vector.futureFormat, 2);
      const first = await prior;
      await replace;
      const cancel = new AbortController();
      const offered = commit(vector.prior, vector.futureFormat, 3, cancel.signal);
      await Promise.resolve();
      cancel.abort();
      const cancelError = await offered.then(() => null, (error: unknown) => (error as Error).name);
      const url = "/folder?" + new URLSearchParams({ uri: "folder://" + path, documentId });
      const folder = sharedBrowserFolderV1();
      const response = await folder.request(url, undefined, "collector");
      const write = await folder.request(url, { method: "PUT", body: new TextEncoder().encode(vector.prior).buffer }, "collector");
      return { revision: first?.head.savedAtMs, cancelError, contents: new TextDecoder().decode(first?.archive), read: response.status, write: write.status, retained: (await records.read(key))?.head.savedAtMs };
    }, snapshot);
    assert.deepEqual(revisions, { revision: 1, cancelError: "AbortError", contents: snapshot.prior, read: snapshot.futureStatus, write: snapshot.futureStatus, retained: 2 });
    console.log("Chromium IndexedDB read one complete revision and protected the concurrent newer archive.");
  } finally {
    await browser.close();
  }
} finally {
  await server.stop(true);
}

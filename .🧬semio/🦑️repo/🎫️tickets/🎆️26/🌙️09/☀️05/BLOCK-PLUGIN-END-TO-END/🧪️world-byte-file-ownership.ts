import assert from "node:assert/strict";
import { resolve } from "node:path";
import { chromium } from "playwright";
import law from "./🔣️world-byte-file-ownership.json";
const { byteFileSources } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🫙️byte-file-source/🟦️.ts"));
const { byteFileUrl, writeByteFile } = await import(resolve("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts"));

const original = Uint8Array.from(law.bytes);
const bodies = new Map<string, Uint8Array>();
const file = await writeByteFile(original.length, async (from: number, to: number) => original.slice(from, to), async blobs => {
 for (const blob of blobs) bodies.set(blob.hash, blob.bytes);
});
const url = byteFileUrl(file);
assert.ok(url);

type Transfer = { signal: AbortSignal; complete(): void };
const transfers: Transfer[] = [];
const source = byteFileSources(() => ({
 store: { get: async () => undefined },
 missing: async (hash, stored, signal) => {
  assert.ok(signal);
  const bytes = bodies.get(hash);
  assert.ok(bytes);
  const result = await new Promise<Uint8Array>((done, reject) => {
   const abort = () => reject(signal.reason);
   signal.addEventListener("abort", abort, { once: true });
   transfers.push({
    signal,
    complete: () => { signal.removeEventListener("abort", abort); done(bytes); },
   });
  });
  return result;
 },
}));
const tick = () => new Promise(resolve => setTimeout(resolve, 0));
const suspend = () => {
 try {
  source.suspend(url);
  assert.fail("Expected a suspended source");
 } catch (error) {
  assert.ok(error instanceof Promise);
  return error;
 }
};

const ownerA = source.retain(url);
const ownerB = source.retain(url);
const a = suspend();
assert.equal(suspend(), a);
await tick();
assert.equal(transfers.length, law.sharedTransferCount);
ownerA();
ownerA();
await tick();
assert.equal(transfers[0]!.signal.aborted, false);
ownerB();
await a;
assert.equal(transfers[0]!.signal.aborted, true);
assert.equal(source.resolvedUrl(url), undefined);

const ownerAfterNavigation = source.retain(url);
const recovered = suspend();
assert.notEqual(recovered, a);
const icon = source.load(url);
await tick();
assert.equal(transfers.length, law.retryTransferCount);
ownerAfterNavigation();
await tick();
assert.equal(transfers[1]!.signal.aborted, false);
transfers[1]!.complete();
const object = await icon;
assert.equal(source.suspend(url), object);
const decoded = new Uint8Array(await (await fetch(object)).arrayBuffer());
assert.deepEqual(decoded, original);
assert.deepEqual(source.progress(url), { read: original.length, total: original.length });
URL.revokeObjectURL(object);

const switched = byteFileSources(() => ({
 store: { get: async () => undefined },
 missing: async (hash, _stored, signal) => {
  assert.ok(signal);
  const bytes = bodies.get(hash);
  return new Promise<Uint8Array | undefined>((done, reject) => {
   const abort = () => reject(signal.reason);
   signal.addEventListener("abort", abort, { once: true });
   transfers.push({ signal, complete: () => { signal.removeEventListener("abort", abort); done(bytes); } });
  });
 },
}));
const handle = switched.retain(url);
let pending: Promise<void>;
try { switched.suspend(url); assert.fail("Expected a suspended source"); }
catch (error) { assert.ok(error instanceof Promise); pending = error; }
await tick();
handle();
const replacement = switched.retain(url);
await tick();
assert.equal(transfers.length, law.retryTransferCount + 1);
assert.equal(transfers[2]!.signal.aborted, false);
transfers[2]!.complete();
await pending!;
const finalUrl = switched.suspend(url);
assert.equal(await (await fetch(finalUrl)).arrayBuffer().then(body => body.byteLength), original.length);
replacement();
URL.revokeObjectURL(finalUrl);
console.log("Shared byte-file owners, actual abort signal, reacquisition, icon ownership and exact bytes passed");

const browserBuild = await Bun.build({ entrypoints: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🫙️byte-file-source/🟦️.ts"], target: "browser", format: "esm" });
assert.ok(browserBuild.success, browserBuild.logs.join("\n"));
const browserModule = await browserBuild.outputs[0]!.text();
const browser = await chromium.launch({ channel: "chrome" });
try {
 const page = await browser.newPage();
 const origin = "http://127.0.0.1:19747";
 const blobPath = origin + "/semio-blob/" + file.root;
 const firstRequested = Promise.withResolvers<void>();
 const releaseResponse = Promise.withResolvers<void>();
 let requests = 0;
 await page.route(origin + "/**", async route => {
  const request = route.request().url();
  if (request === blobPath) {
   if (++requests === 1) {
    firstRequested.resolve();
    await releaseResponse.promise;
    await route.abort().catch(() => undefined);
   } else {
    await route.fulfill({ contentType: "application/octet-stream", body: Buffer.from(original) });
   }
  } else if (request === origin + "/byte-file.js") {
   await route.fulfill({ contentType: "text/javascript", body: browserModule });
  } else {
   await route.fulfill({ contentType: "text/html", body: "<!doctype html><main></main>" });
  }
 });
 await page.goto(origin);
 await page.evaluate(async reference => {
  const { pageByteFileSources: source } = await import("/byte-file.js");
  const exits = [source.retain(reference), source.retain(reference)];
  try { source.suspend(reference); } catch (error) { if (!(error instanceof Promise)) throw error; }
  Object.assign(window, { byteFileFixture: { exits, source } });
 }, url);
 let timeout: ReturnType<typeof setTimeout>;
 try {
  await Promise.race([firstRequested.promise, new Promise<never>((_, reject) => {
   timeout = setTimeout(() => reject(new Error("Chromium did not request the replicated blob")), 8000);
  })]);
 } finally { clearTimeout(timeout!); }
 const cancelled = page.waitForEvent("requestfailed", { predicate: request => request.url() === blobPath, timeout: 8000 });
 const firstStillPending = await page.evaluate(async () => {
  const { exits } = (window as any).byteFileFixture;
  exits[0]();
  await Promise.resolve();
  return performance.getEntriesByType("resource").every(entry => !entry.name.includes("/semio-blob/"));
 });
 assert.ok(firstStillPending);
 await page.evaluate(() => (window as any).byteFileFixture.exits[1]());
 assert.match((await cancelled).failure()?.errorText ?? "", /ERR_ABORTED/);
 releaseResponse.resolve();
 const received = await page.evaluate(async reference => {
  const object = await (window as any).byteFileFixture.source.load(reference);
  return [...new Uint8Array(await (await fetch(object)).arrayBuffer())];
 }, url);
 assert.deepEqual(received, law.bytes);
 assert.equal(requests, law.retryTransferCount);
 console.log("Chromium cancelled the real blob route on last release and recovered the exact bytes on retry");
} finally {
 await browser.close();
}

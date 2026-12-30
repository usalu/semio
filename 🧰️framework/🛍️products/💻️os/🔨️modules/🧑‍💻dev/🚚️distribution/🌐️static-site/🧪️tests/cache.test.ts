import { expect, test } from "bun:test";
import { sha256 } from "@noble/hashes/sha2.js";
import { bytesToHex } from "@noble/hashes/utils.js";
import { cachedStaticSitePartV1, installStaticRoutesV1, readStaticSitePartV1 } from "../🛰️routes/🟦️.ts";
import fixture from "./🧫️fixtures/part-cache.json" with { type: "json" };

const path = `/semio-parts/${fixture.sha256}.gzpart`;
const part = { path, bytes: new TextEncoder().encode(fixture.content).length };

function storage(value: string) {
  let held: Response | undefined = new Response(value, { headers: { "x-fixture": "original" } });
  let deleted = 0, fetched = 0;
  const cache = {
    match: async () => held?.clone(),
    delete: async () => { deleted++; held = undefined; return true; },
    put: async (_key: string, response: Response) => { held = response.clone(); },
  } as unknown as Cache;
  return { cache, get deleted() { return deleted; }, get fetched() { return fetched; }, network: async () => { fetched++; return new Response(fixture.content); } };
}

test("fixture digest agrees with the independent SHA-256 implementation", () => {
  expect(bytesToHex(sha256(new TextEncoder().encode(fixture.content)))).toBe(fixture.sha256);
});

test("boot cache reads validate and evict damaged entries", async () => {
  const state = storage(fixture.corrupt), signal = new AbortController().signal;
  expect(await cachedStaticSitePartV1(part, state.cache, signal)).toBeUndefined();
  expect(state.deleted).toBe(1);
  const valid = storage(fixture.content);
  const response = await cachedStaticSitePartV1(part, valid.cache, signal);
  expect(await response?.text()).toBe(fixture.content);
  expect(response?.headers.get("x-fixture")).toBe("original");
  expect(valid.deleted).toBe(0);
});

test("route recovers corrupted cache content from the network and reuses the repaired part", async () => {
  const state = storage(fixture.corrupt);
  const scope = { location: new URL("https://example.test/"), crypto: globalThis.crypto, caches: { open: async () => state.cache }, fetch: state.network } as unknown as typeof globalThis;
  installStaticRoutesV1({ version: 1, entries: [], files: [{ path: "/asset", load: "on-demand", type: "text/plain", encoding: "identity", bytes: part.bytes, sha256: fixture.sha256, parts: [part] }] }, scope);
  expect(await (await scope.fetch("https://example.test/asset")).text()).toBe(fixture.content);
  expect(state.deleted).toBe(1);
  expect(state.fetched).toBe(1);
  expect(await (await scope.fetch("https://example.test/asset")).text()).toBe(fixture.content);
  expect(state.fetched).toBe(1);
});

test("an aborted cache read does not evict a valid entry", async () => {
  const state = storage(fixture.content), controller = new AbortController();
  controller.abort();
  await expect(cachedStaticSitePartV1(part, state.cache, controller.signal)).rejects.toMatchObject({ name: "AbortError" });
  expect(state.deleted).toBe(0);
});

test("a response arriving after cancellation closes its unused body", async () => {
  const controller = new AbortController();
  const stopped = new DOMException("Test response cancelled", "AbortError");
  let cancelled: unknown;
  const body = new ReadableStream<Uint8Array>({ cancel(reason) { cancelled = reason; } }, { highWaterMark: 0 });
  controller.abort(stopped);
  await expect(readStaticSitePartV1(part, new Response(body), undefined, globalThis.crypto, controller.signal)).rejects.toBe(stopped);
  expect(cancelled).toBe(stopped);
  expect(body.locked).toBe(false);
});

test("aborting an in-flight cached body cancels its reader without eviction", async () => {
  const pulling = Promise.withResolvers<void>();
  let cancelled = false, deleted = false;
  const body = new ReadableStream<Uint8Array>({ pull() { pulling.resolve(); }, cancel() { cancelled = true; } }, { highWaterMark: 0 });
  const cache = { match: async () => new Response(body), delete: async () => { deleted = true; return true; } } as unknown as Cache;
  const controller = new AbortController();
  const read = cachedStaticSitePartV1(part, cache, controller.signal);
  await pulling.promise;
  controller.abort();
  await expect(read).rejects.toMatchObject({ name: "AbortError" });
  expect(cancelled).toBe(true);
  expect(deleted).toBe(false);
});

test("a cache match that answers after cancellation retires its unused body", async () => {
  const matching = Promise.withResolvers<void>(), found = Promise.withResolvers<Response>();
  const retired = Promise.withResolvers<unknown>(), controller = new AbortController();
  const reason = new DOMException("Test cache match cancelled", "AbortError");
  let evicted = false;
  const cache = {
    match: () => { matching.resolve(); return found.promise; },
    delete: async () => { evicted = true; return true; },
  } as unknown as Cache;
  const partRead = cachedStaticSitePartV1(part, cache, controller.signal);
  await matching.promise;
  controller.abort(reason);
  await expect(partRead).rejects.toBe(reason);
  const body = new ReadableStream<Uint8Array>({ cancel(value) { retired.resolve(value); } }, { highWaterMark: 0 });
  found.resolve(new Response(body));
  let alarm: ReturnType<typeof setTimeout> | undefined;
  try {
    const deadline = new Promise(resolve => { alarm = setTimeout(() => resolve(undefined), 150); });
    expect(await Promise.race([retired.promise, deadline])).toBe(reason);
    expect(body.locked).toBe(false);
    expect(evicted).toBe(false);
  } finally { clearTimeout(alarm); }
});

test("cancelling the reconstructed response also cancels a pending network part", async () => {
  const pulling = Promise.withResolvers<void>();
  const controller = new AbortController();
  const stopped = new DOMException("Test response cancelled", "AbortError");
  let cancelled: unknown;
  const body = new ReadableStream<Uint8Array>({
    pull() { pulling.resolve(); },
    cancel(reason) { cancelled = reason; },
  }, { highWaterMark: 0 });
  const scope = {
    location: new URL("https://example.test/"),
    crypto: globalThis.crypto,
    fetch: async () => new Response(body),
  } as unknown as typeof globalThis;
  installStaticRoutesV1({ version: 1, entries: [], files: [{ path: "/asset", type: "text/plain", encoding: "identity", bytes: part.bytes, sha256: fixture.sha256, parts: [part] }] }, scope);
  const ready = await scope.fetch("https://example.test/asset", { signal: controller.signal });
  const response = ready.text();
  await pulling.promise;
  controller.abort(stopped);
  const deadlineMs = 150;
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    const deadline = new Promise(resolve => { timer = setTimeout(() => resolve(undefined), deadlineMs); });
    expect(await Promise.race([response.catch(error => error), deadline])).toBe(stopped);
    expect(cancelled).toBe(stopped);
    expect(body.locked).toBe(false);
  } finally { clearTimeout(timer); }
});


test("optional cache writes retain at most one active and one waiting part", async () => {
  const held = Promise.withResolvers<void>();
  const started = Promise.withResolvers<void>();
  let writes = 0, requests = 0;
  const cache = { match: async () => undefined, put: async () => { writes++; started.resolve(); await held.promise; } } as unknown as Cache;
  const scope = { location: new URL("https://example.test/"), crypto: globalThis.crypto, caches: { open: async () => cache }, fetch: async () => { requests++; return new Response(fixture.content); } } as unknown as typeof globalThis;
  installStaticRoutesV1({ version: 1, entries: [], files: [{ path: "/asset", type: "text/plain", encoding: "identity", bytes: part.bytes * 3, sha256: fixture.sha256, parts: [part, part, part] }] }, scope);
  const body = scope.fetch("https://example.test/asset").then(response => response.text());
  await started.promise;
  expect(await body).toBe(fixture.content.repeat(3));
  expect(requests).toBe(3); expect(writes).toBe(1);
  expect(await (await scope.fetch("https://example.test/asset")).text()).toBe(fixture.content.repeat(3));
  expect(writes).toBe(1);
  held.resolve();
  for (let hop = 0; hop < 32; hop++) await Promise.resolve();
  expect(writes).toBe(2);
});


test("a cancelled waiting cache write frees the slot for the next part", async () => {
  const held = Promise.withResolvers<void>();
  const started = Promise.withResolvers<void>();
  let writes = 0;
  const cache = { match: async () => undefined, put: async () => { writes++; if (writes === 1) { started.resolve(); await held.promise; } } } as unknown as Cache;
  const scope = { location: new URL("https://example.test/"), crypto: globalThis.crypto, caches: { open: async () => cache }, fetch: async () => new Response(fixture.content) } as unknown as typeof globalThis;
  installStaticRoutesV1({ version: 1, entries: [], files: [{ path: "/asset", type: "text/plain", encoding: "identity", bytes: part.bytes, sha256: fixture.sha256, parts: [part] }] }, scope);
  expect(await (await scope.fetch("https://example.test/asset")).text()).toBe(fixture.content);
  await started.promise;
  const cancelled = new AbortController();
  expect(await (await scope.fetch("https://example.test/asset", { signal: cancelled.signal })).text()).toBe(fixture.content);
  cancelled.abort(); held.resolve();
  for (let hop = 0; hop < 32; hop++) await Promise.resolve();
  expect(writes).toBe(1);
  expect(await (await scope.fetch("https://example.test/asset")).text()).toBe(fixture.content);
  for (let hop = 0; hop < 32; hop++) await Promise.resolve();
  expect(writes).toBe(2);
});


test("an aborted waiting write immediately makes room while the active write is held", async () => {
  const held = Promise.withResolvers<void>();
  const started = Promise.withResolvers<void>();
  let writes = 0;
  const cache = { match: async () => undefined, put: async () => { writes++; if (writes === 1) { started.resolve(); await held.promise; } } } as unknown as Cache;
  const scope = { location: new URL("https://example.test/"), crypto: globalThis.crypto, caches: { open: async () => cache }, fetch: async () => new Response(fixture.content) } as unknown as typeof globalThis;
  installStaticRoutesV1({ version: 1, entries: [], files: [{ path: "/asset", type: "text/plain", encoding: "identity", bytes: part.bytes, sha256: fixture.sha256, parts: [part] }] }, scope);
  expect(await (await scope.fetch("https://example.test/asset")).text()).toBe(fixture.content);
  await started.promise;
  const cancelled = new AbortController();
  expect(await (await scope.fetch("https://example.test/asset", { signal: cancelled.signal })).text()).toBe(fixture.content);
  cancelled.abort();
  expect(await (await scope.fetch("https://example.test/asset")).text()).toBe(fixture.content);
  expect(writes).toBe(1);
  held.resolve();
  for (let hop = 0; hop < 32; hop++) await Promise.resolve();
  expect(writes).toBe(2);
});

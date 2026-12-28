import { expect, test } from "bun:test";
import { sha256 } from "@noble/hashes/sha2.js";
import { bytesToHex } from "@noble/hashes/utils.js";
import { cachedStaticSitePartV1, installStaticRoutesV1 } from "../🛰️routes/🟦️.ts";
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
  installStaticRoutesV1({ version: 1, entries: [], files: [{ path: "/asset", type: "text/plain", encoding: "identity", bytes: part.bytes, sha256: fixture.sha256, parts: [part] }] }, scope);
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

test("aborting an in-flight cached body cancels its reader without eviction", async () => {
  let cancelled = false, deleted = false;
  const body = new ReadableStream<Uint8Array>({ cancel() { cancelled = true; } });
  const cache = { match: async () => new Response(body), delete: async () => { deleted = true; return true; } } as unknown as Cache;
  const controller = new AbortController();
  const read = cachedStaticSitePartV1(part, cache, controller.signal);
  await Promise.resolve();
  await Promise.resolve();
  controller.abort();
  await expect(read).rejects.toMatchObject({ name: "AbortError" });
  expect(cancelled).toBe(true);
  expect(deleted).toBe(false);
});

/** 🧊️ Exact frozen route with only optional cache publication taken off the critical path. */
import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { sha256 } from "@noble/hashes/sha2.js";
import { bytesToHex } from "@noble/hashes/utils.js";

const source = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🛰️routes/🟦️.ts";
const input = new TextEncoder().encode("bounded cache write");
const digest = bytesToHex(sha256(input));
const part = { path: `/semio-parts/${digest}.gzpart`, bytes: input.length };
const once = (lines: number) => Array.from({ length: lines }, () => part);
async function patched() {
  const root = process.env.RASTER_FROZEN_ROOT;
  if (!root) throw new Error("RASTER_FROZEN_ROOT required");
  const original = await readFile(join(root, source), "utf8");
  const before = "await cache?.put(key, verified.clone()).catch(() => undefined);";
  const after = "if (cache) void Promise.resolve().then(() => signal.aborted ? undefined : cache.put(key, verified.clone())).catch(() => undefined);";
  if (original.split(before).length !== 2) throw new Error("frozen exact patch anchor changed");
  const patches: readonly [string, string][] = [
    [before, after],
    ["const payload = await readStaticSitePartV1(row, await network(path, { signal }), undefined, scope.crypto);", "const payload = await readStaticSitePartV1(row, await network(path, { signal }), undefined, scope.crypto, signal);"],
    ["try {\n    signal?.throwIfAborted();\n    for (let step", "try {\n    if (signal?.aborted) cancel();\n    signal?.throwIfAborted();\n    for (let step"],
    ["} finally { signal?.removeEventListener(\"abort\", cancel); }", "} finally { signal?.removeEventListener(\"abort\", cancel); reader.releaseLock(); }"],
    ["const digest = new Uint8Array(await crypto.subtle.digest(\"SHA-256\", await body.arrayBuffer()));", "const digest = new Uint8Array(await crypto.subtle.digest(\"SHA-256\", await body.arrayBuffer()));\n  signal?.throwIfAborted();"],
  ];
  let candidate = original;
  for (const [find, replace] of patches) {
    if (candidate.split(find).length !== 2) throw new Error("frozen exact patch anchor changed");
    candidate = candidate.replace(find, replace);
  }
  const live = await readFile(join(process.cwd(), source), "utf8");
  const marker = "  /** 📦️ One verified part of a split file, from the cache or else the network. */";
  const start = live.indexOf("  let cacheWriting = false;"), end = live.indexOf(marker, start);
  if (start < 0 || end < 0 || candidate.split(marker).length !== 2) throw new Error("bounded cache owner anchor changed");
  candidate = candidate.replace(marker, live.slice(start, end) + marker);
  const liveCall = "if (cache && !signal.aborted) cachePart(cache, key, verified, signal);";
  if (!live.includes(liveCall) || candidate.split(after).length !== 2) throw new Error("bounded cache call anchor changed");
  candidate = candidate.replace(after, liveCall);
  const javascript = new Bun.Transpiler({ loader: "ts" }).transformSync(candidate);
  return import(`data:application/javascript;base64,${Buffer.from(javascript).toString("base64")}`);
}
function route(install: Function, cache: unknown, fetch: Function, count = 1) {
  const scope = { location: new URL("https://fixture.invalid/"), crypto: globalThis.crypto,
    caches: { open: async () => cache }, fetch } as unknown as typeof globalThis;
  install({ version: 1, entries: [], files: [{ path: "/core", type: "application/wasm", encoding: "identity", bytes: input.length * count, sha256: digest, parts: once(count) }] }, scope);
  return scope;
}

test("verified bytes do not wait for an optional held cache put", async () => {
  const { installStaticRoutesV1 } = await patched();
  const entered = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const cache = { match: async () => undefined, put: async () => { entered.resolve(); await finish.promise; } };
  const scope = route(installStaticRoutesV1, cache, async () => new Response(input));
  let done = false;
  const body = scope.fetch("https://fixture.invalid/core").then(r => r.arrayBuffer()).then(b => { done = true; return new Uint8Array(b); });
  await entered.promise;
  for (let hop = 0; hop < 64; hop++) await Promise.resolve();
  expect(done).toBe(true);
  expect([...await body]).toEqual([...input]);
  finish.resolve();
});

test("incorrect network bytes never enter the response or cache", async () => {
  const { installStaticRoutesV1 } = await patched();
  let writes = 0;
  const cache = { match: async () => undefined, put: async () => { writes++; } };
  const corrupt = input.slice(); corrupt[0] ^= 1;
  const scope = route(installStaticRoutesV1, cache, async () => new Response(corrupt));
  await expect(scope.fetch("https://fixture.invalid/core").then(r => r.arrayBuffer())).rejects.toThrow("checksum");
  expect(writes).toBe(0);
});

test("a refused cache put cannot fail verified output or its next occurrence", async () => {
  const { installStaticRoutesV1 } = await patched();
  let requests = 0, writes = 0;
  const cache = { match: async () => undefined, put: async () => { writes++; throw new Error("cache refused"); } };
  const scope = route(installStaticRoutesV1, cache, async () => { requests++; return new Response(input); }, 2);
  expect([...new Uint8Array(await (await scope.fetch("https://fixture.invalid/core")).arrayBuffer())]).toEqual([...input, ...input]);
  expect(requests).toBe(2); expect(writes).toBe(2);
});

test("aborting a pending part cancels network input and exposes no bytes", async () => {
  const { installStaticRoutesV1 } = await patched();
  const started = Promise.withResolvers<void>();
  let cancelled = false, writes = 0;
  const cache = { match: async () => undefined, put: async () => { writes++; } };
  const body = new ReadableStream<Uint8Array>({ pull() { started.resolve(); }, cancel() { cancelled = true; } }, { highWaterMark: 0 });
  const scope = route(installStaticRoutesV1, cache, async () => new Response(body));
  const controller = new AbortController();
  const reading = scope.fetch("https://fixture.invalid/core", { signal: controller.signal }).then(r => r.arrayBuffer());
  await started.promise; controller.abort();
  const timeout = new Promise((_, reject) => setTimeout(() => reject(new Error("abort timeout")), 1000));
  await expect(Promise.race([reading, timeout])).rejects.toMatchObject({ name: "AbortError" });
  expect(cancelled).toBe(true); expect(writes).toBe(0);
});


test("pre-aborted part cancels and releases a late response body", async () => {
  const { readStaticSitePartV1 } = await patched();
  const controller = new AbortController(); controller.abort();
  let cancelled = false;
  const body = new ReadableStream<Uint8Array>({ cancel() { cancelled = true; } }, { highWaterMark: 0 });
  await expect(readStaticSitePartV1(part, new Response(body), undefined, globalThis.crypto, controller.signal)).rejects.toMatchObject({ name: "AbortError" });
  expect(cancelled).toBe(true); expect(body.locked).toBe(false);
});

test("abort during digest cannot publish a verified-looking result", async () => {
  const { readStaticSitePartV1 } = await patched();
  const started = Promise.withResolvers<void>(), finish = Promise.withResolvers<ArrayBuffer>();
  const controller = new AbortController();
  const crypto = { subtle: { digest: () => { started.resolve(); return finish.promise; } } } as unknown as Crypto;
  const read = readStaticSitePartV1(part, new Response(input), undefined, crypto, controller.signal);
  await started.promise; controller.abort(); finish.resolve(sha256(input).buffer as ArrayBuffer);
  await expect(read).rejects.toMatchObject({ name: "AbortError" });
});


test("held optional cache is bounded to one active and one waiting part", async () => {
  const { installStaticRoutesV1 } = await patched();
  const started = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  let writes = 0, requests = 0;
  const cache = { match: async () => undefined, put: async () => { writes++; started.resolve(); await finish.promise; } };
  const scope = route(installStaticRoutesV1, cache, async () => { requests++; return new Response(input); }, 3);
  const body = scope.fetch("https://fixture.invalid/core").then(r => r.arrayBuffer());
  await started.promise;
  expect([...new Uint8Array(await body)]).toEqual([...input, ...input, ...input]);
  expect(requests).toBe(3); expect(writes).toBe(1);
  finish.resolve(); for (let hop = 0; hop < 32; hop++) await Promise.resolve();
  expect(writes).toBe(2);
});


test("aborting the waiter frees its slot before the active cache write resolves", async () => {
  const { installStaticRoutesV1 } = await patched();
  const started = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  let writes = 0;
  const cache = { match: async () => undefined, put: async () => { writes++; if (writes === 1) { started.resolve(); await finish.promise; } } };
  const scope = route(installStaticRoutesV1, cache, async () => new Response(input));
  expect([...new Uint8Array(await (await scope.fetch("https://fixture.invalid/core")).arrayBuffer())]).toEqual([...input]);
  await started.promise;
  const cancelled = new AbortController();
  expect([...new Uint8Array(await (await scope.fetch("https://fixture.invalid/core", { signal: cancelled.signal })).arrayBuffer())]).toEqual([...input]);
  cancelled.abort();
  expect([...new Uint8Array(await (await scope.fetch("https://fixture.invalid/core")).arrayBuffer())]).toEqual([...input]);
  expect(writes).toBe(1);
  finish.resolve(); for (let hop = 0; hop < 32; hop++) await Promise.resolve();
  expect(writes).toBe(2);
});

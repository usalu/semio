import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { gzipSync } from "fflate";
import { cachedStaticSitePartV1, installStaticRoutesV1, type StaticSiteManifest } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

const origin = "https://forms.example";
const content = new TextEncoder().encode(fixture.content);
const compressed = gzipSync(content);
const digest = createHash("sha256").update(compressed).digest("hex");
const part = { path: `/r/0123456789ab/semio-parts/${digest}.gzpart`, bytes: compressed.length };
const site: StaticSiteManifest = {
  version: 1,
  release: "0123456789ab",
  entries: [],
  files: [{
    path: fixture.file,
    type: "application/wasm",
    bytes: content.length,
    sha256: createHash("sha256").update(content).digest("hex"),
    parts: [part],
  }],
};

type FetchCall = (...args: Parameters<typeof fetch>) => ReturnType<typeof fetch>;

test("cached parts are verified and corrupt entries are evicted", async () => {
  let deleted = false;
  const cache = { match: async () => new Response(new Uint8Array(compressed.length)), delete: async () => { deleted = true; return true; } } as unknown as Cache;
  expect(await cachedStaticSitePartV1(part, cache, new AbortController().signal)).toBeUndefined();
  expect(deleted).toBe(true);
  const valid = { match: async () => new Response(compressed.slice().buffer) } as unknown as Cache;
  expect(await (await cachedStaticSitePartV1(part, valid, new AbortController().signal))?.arrayBuffer()).toEqual(compressed.slice().buffer);
});

function install(network: FetchCall, manifest: StaticSiteManifest = site): FetchCall {
  const scope = { fetch: network, location: new URL(origin), crypto: globalThis.crypto };
  installStaticRoutesV1(manifest, scope as unknown as typeof globalThis);
  return scope.fetch;
}

test("the published fetch router preserves unmatched percent escapes and serves encoded program names", async () => {
  const requested: string[] = [];
  const fetch = install(async input => {
    const path = new URL(String(input), origin).pathname;
    requested.push(path);
    return new Response(path === part.path ? compressed.slice().buffer : path);
  }, { ...site, files: [{ ...site.files[0]!, path: fixture.encodedFile }] });
  const unmatched = new URL(fixture.malformedEscape, origin);
  expect(await (await fetch(unmatched)).text()).toBe(unmatched.pathname);
  expect(await (await fetch(new URL(fixture.encodedFile, origin))).text()).toBe(fixture.content);
  expect(requested).toEqual([unmatched.pathname, part.path]);
});

test("the split route uses the network when access to CacheStorage is refused", async () => {
  const requested: string[] = [];
  const scope = {
    location: new URL(origin),
    crypto: globalThis.crypto,
    get caches(): CacheStorage { throw new DOMException(fixture.cacheAccess, "SecurityError"); },
    fetch: async (input: string) => {
      requested.push(input);
      return new Response(compressed.slice().buffer);
    },
  };
  installStaticRoutesV1(site, scope as unknown as typeof globalThis);
  expect(await (await scope.fetch(fixture.file)).text()).toBe(fixture.content);
  expect(requested).toEqual([part.path]);
});

test("the split route decodes a part produced by an independent gzip implementation", async () => {
  const fetch = install(async input => {
    expect(input).toBe(part.path);
    return new Response(compressed.slice().buffer);
  });
  const response = await fetch(fixture.file);
  expect(response.headers.get("content-type")).toBe("application/wasm");
  expect(await response.text()).toBe(fixture.content);
});

for (const mode of fixture.cancellations) {
  test(`the split route aborts a pending part on ${mode} cancellation`, async () => {
    const request = new AbortController();
    const started = Promise.withResolvers<AbortSignal | null | undefined>();
    const pending = Promise.withResolvers<Response>();
    const fetch = install(async (_input, options) => {
      const signal = options?.signal;
      signal?.addEventListener("abort", () => pending.reject(signal.reason), { once: true });
      started.resolve(signal);
      return pending.promise;
    });
    const reader = (await fetch(fixture.file, { signal: request.signal })).body!.getReader();
    const read = reader.read();
    void read.catch(() => undefined);
    try {
      const signal = await started.promise;
      expect(signal).toBeInstanceOf(AbortSignal);
      const reason = new Error(mode);
      if (mode === "request") request.abort(reason);
      else await reader.cancel(reason);
      expect(signal?.aborted).toBe(true);
      expect(signal?.reason).toBe(reason);
      if (mode === "request") await expect(read).rejects.toBe(reason);
      else await expect(read).resolves.toEqual({ done: true, value: undefined });
    } finally {
      pending.resolve(new Response(compressed.slice().buffer));
    }
  });
}

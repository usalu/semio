import { afterEach, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { gzipSync } from "node:zlib";
import { verifyAuthoredCoreRouteInPageV1 } from "./📜️authored-core-route.mjs";
import fixture from "./🧫️authored-core-route.json" with { type: "json" };

const previousFetch = globalThis.fetch;
const previousRoutes = globalThis.__semioRoutes;
afterEach(() => {
  globalThis.fetch = previousFetch;
  if (previousRoutes === undefined) delete globalThis.__semioRoutes;
  else globalThis.__semioRoutes = previousRoutes;
});

test("verifies the exact raw and routed site core with the real web decoder", async () => {
  const wasm = Uint8Array.from(fixture.wasm);
  expect(WebAssembly.validate(wasm)).toBe(true);
  for (const row of fixture.cases) {
    const path = `/module/remodel.core.wasm${row.gzip ? ".gz.bin" : ""}`;
    const url = new URL(path, fixture.hostname);
    const evidence = { url: url.href, gzip: row.gzip, split: row.split, bytes: wasm.length, sha256: row.badDigest ? "0".repeat(64) : createHash("sha256").update(wasm).digest("hex") };
    globalThis.__semioRoutes = resource => resource.href === url.href && (row.actualSplit ?? row.split);
    globalThis.fetch = async (resource, options) => {
      expect(resource.href).toBe(url.href);
      expect(options.signal.aborted).toBe(false);
      const source = row.truncated ? wasm.subarray(0, -1) : wasm;
      return new Response(row.gzip ? gzipSync(source) : source, { headers: { "content-type": row.mime } });
    };
    if (row.result === "pass") {
      const observed = await verifyAuthoredCoreRouteInPageV1(evidence);
      expect(observed).toEqual({ sha256: evidence.sha256, bytes: wasm.length, split: row.split, contentType: row.mime });
    } else await expect(verifyAuthoredCoreRouteInPageV1(evidence)).rejects.toThrow(row.result);
  }
});

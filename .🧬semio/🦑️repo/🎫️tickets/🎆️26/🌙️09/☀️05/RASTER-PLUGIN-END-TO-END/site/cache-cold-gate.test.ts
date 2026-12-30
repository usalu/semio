/** 🧊️ A validated part can feed the compiler while an optional cache write remains pending. */
import { expect, test } from "bun:test";
import { join } from "node:path";
import { sha256 } from "@noble/hashes/sha2.js";
import { bytesToHex } from "@noble/hashes/utils.js";

const source = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🛰️routes/🟦️.ts";
const content = new TextEncoder().encode("bounded cache write");
const digest = bytesToHex(sha256(content));
const path = `/semio-parts/${digest}.gzpart`;

async function run(root: string) {
  const { installStaticRoutesV1 } = await import(join(root, source));
  const writing = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const cache = { match: async () => undefined, put: async () => { writing.resolve(); await finish.promise; } };
  const scope = { location: new URL("https://fixture.invalid/"), crypto: globalThis.crypto,
    caches: { open: async () => cache }, fetch: async () => new Response(content) } as unknown as typeof globalThis;
  installStaticRoutesV1({ version: 1, entries: [], files: [{ path: "/core", type: "application/wasm", encoding: "identity", bytes: content.length, sha256: digest, parts: [{ path, bytes: content.length }] }] }, scope);
  let settled = false;
  const result = scope.fetch("https://fixture.invalid/core").then(response => response.arrayBuffer()).then(bytes => { settled = true; return new Uint8Array(bytes); });
  await writing.promise;
  for (let hop = 0; hop < 64; hop++) await Promise.resolve();
  const beforeRelease = settled;
  finish.resolve();
  expect([...await result]).toEqual([...content]);
  return beforeRelease;
}

test("frozen optional cache write blocks while live hands verified bytes downstream", async () => {
  const frozen = process.env.RASTER_FROZEN_ROOT;
  if (!frozen) throw new Error("RASTER_FROZEN_ROOT required");
  expect(await run(frozen)).toBe(false);
  expect(await run(process.cwd())).toBe(true);
});

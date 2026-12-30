import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { blake3 } from "@noble/hashes/blake3.js";
const renderer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/";
const blobs = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/";
const framework = "🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
const fixture = JSON.parse(readFileSync(blobs + "🧪️tests/🧫️fixtures/🔣️.json", "utf8"));
const { createByteFileStagingV1 } = await import(resolve(renderer + "🛠️ShellHelpers/🗂️byte-file-import/🟦️.ts"));
const { browserBlobStore } = await import(resolve(blobs + "🗄️store/🟦️.ts"));
const { IndexedDbDouble } = await import(resolve(blobs + "🧪️tests/🗄️indexeddb-double/🟦️.ts"));
const { parseByteFileUrl, BYTE_FILE_URL_SCHEME } = await import(resolve(framework));
const { keepBrowserImagesV1 } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🫧️images/🟦️.ts"));
function content(name: string) { const row = fixture.blobs[name]; return Uint8Array.from({ length: row.length }, (_, at) => (row.seed * 31 + at * 7 + (at >> 8)) & 255); }
function blob(name: string) { const bytes = content(name), hash = Buffer.from(blake3(bytes)).toString("hex"); expect(hash).toBe(fixture.blobs[name].hash); return { hash, bytes, mediaType: "application/octet-stream" }; }
for (const released of [false, true]) test(released ? "terminal release leaves an unclaimed reference evictable" : "a held staged reference survives the same pressure", async () => {
  const factory = new IndexedDbDouble().factory;
  let clock = 0;
  const store = browserBlobStore({ factory, budget: fixture.budget, now: () => ++clock });
  const stage = createByteFileStagingV1(store);
  const a = blob("a"), b = blob("b"), c = blob("c");
  const url = await stage.keep(new Blob([a.bytes]), { signal: new AbortController().signal, progress: () => {} });
  expect(parseByteFileUrl(url)?.root).toBe(a.hash);
  const relinquish = stage.submit(url);
  expect(relinquish).toBeDefined();
  if (released) await relinquish!();
  await store.cache([b]); await store.cache([c]);
  expect((await store.get(a.hash))?.pinned ?? false).toBe(!released);
  if (released) expect(await store.get(a.hash)).toBeUndefined();
  else expect((await store.get(a.hash))?.bytes).toEqual(a.bytes);
  if (!released) await relinquish!();
  await stage.release();
});

test("the canonical browser document claim survives temporary release and pressure", async () => {
  const factory = new IndexedDbDouble().factory;
  let clock = 0;
  const store = browserBlobStore({ factory, budget: fixture.budget, now: () => ++clock });
  const stage = createByteFileStagingV1(store);
  const a = blob("a"), b = blob("b"), c = blob("c");
  const url = await stage.keep(new Blob([a.bytes]), { signal: new AbortController().signal, progress: () => {} });
  const relinquish = stage.submit(url);
  expect(relinquish).toBeDefined();
  expect(await keepBrowserImagesV1(store, "document-key", [url.slice(BYTE_FILE_URL_SCHEME.length)])).toEqual([a.hash]);
  await relinquish!();
  expect(await store.holders()).toEqual(["browser:document-key"]);
  await store.cache([b]); await store.cache([c]);
  expect((await store.get(a.hash))?.pinned).toBe(true);
  expect((await store.get(a.hash))?.bytes).toEqual(a.bytes);
  await store.acknowledge("browser:document-key");
  await stage.release();
});

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { largeObjCatalogFixture, verifyLargeObjCatalogGlb } from "./🧪️obj-large-fixture.ts";
import { blake3 } from "@noble/hashes/blake3.js";
import { unzipSync } from "three/addons/libs/fflate.module.js";

const renderer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/";
const moduleAt = (path: string) => import(resolve(renderer, path));
const { createByteFileStagingV1 } = await moduleAt("🛠️ShellHelpers/🗂️byte-file-import/🟦️.ts");
const { pickPortableCatalogV1 } = await moduleAt("🛠️ShellHelpers/🎒️portable-catalog/🟦️.ts");
const { deliverRetainedZipPlan } = await moduleAt("🏛️ShellHost/⚡️host-effects/📤️export-effects/🗜️retained-zip/🟦️.ts");
const { browserBlobStore } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts"));
const { IndexedDbDouble } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts"));
const { parseByteFileUrl, readByteFileRange, BYTE_CHUNK_BYTES } = await import(resolve("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts"));

const fixture = await largeObjCatalogFixture();
const glb = new Uint8Array(fixture.bytes);
await verifyLargeObjCatalogGlb(glb, fixture);
if (process.argv.includes("--browser")) {
  const { chromium } = await import("playwright");
  const { createHash } = await import("node:crypto");
  const compilation = await Bun.build({
    target: "browser", format: "esm",
    entrypoints: [resolve(renderer, "🛠️ShellHelpers/🧊️model-file/🟦️.ts")],
  });
  assert.equal(compilation.outputs.length, 1);
  const compiled = await compilation.outputs[0]!.text();
  const origin = "http://127.0.0.1:39725";
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage();
    await page.route(origin + "/**", route => route.request().url().endsWith("/model.js")
      ? route.fulfill({ contentType: "text/javascript", body: compiled })
      : route.fulfill({ contentType: "text/html", body: '<input type="file" multiple>' }));
    await page.goto(origin);
    const picker = page.locator("input");
    await picker.setInputFiles([fixture.picks[2]!, fixture.picks[0]!, fixture.picks[1]!]);
    const measured = await page.evaluate(async () => {
      const { modelSelectionV1 } = await import(new URL("/model.js", location.href).href);
      const files = Array.from(document.querySelector("input")!.files!);
      if (files.some(file => file.name.includes("/"))) throw new Error("Expected normal flat file chooser names");
      const signal = new AbortController().signal;
      let preview: File | undefined;
      const progress: number[] = [];
      const [entry] = await modelSelectionV1(files, 256, 8 * 1024 * 1024, {
        signal,
        progress: (done: number, total: number) => progress.push(done / total),
        preview: (file: File) => { preview = file; },
      }, { obj: true, gltf: true });
      if (!entry || !("file" in entry) || entry.file !== preview) throw new Error("Picker and preview need the same normalized model");
      const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", await entry.file.arrayBuffer()));
      const cancel = new AbortController();
      let cancelledPreview = false;
      const cancelled = await modelSelectionV1(files, 256, 8 * 1024 * 1024, {
        signal: cancel.signal,
        progress: (done: number, total: number) => { if (done / total >= 0.05) cancel.abort(); },
        preview: () => { cancelledPreview = true; },
      }, { obj: true, gltf: true }).then(() => false, (error: unknown) => error instanceof DOMException && error.name === "AbortError");
      return { names: files.map(file => file.name), bytes: entry.file.size, progress, cancelled, cancelledPreview,
        sha256: Array.from(digest, byte => byte.toString(16).padStart(2, "0")).join("") };
    });
    assert.deepEqual(measured.names, [fixture.picks[2]!.name, fixture.picks[0]!.name, fixture.picks[1]!.name]);
    assert.equal(measured.bytes, glb.length);
    assert.equal(measured.sha256, createHash("sha256").update(glb).digest("hex"));
    assert.equal(measured.cancelled, true);
    assert.equal(measured.cancelledPreview, false);
    assert.equal(measured.progress.at(-1), 1);
    assert.ok(measured.progress.every((value, index, list) => index === 0 || value >= list[index - 1]!));
    console.log(JSON.stringify({ chromePicker: measured.names, bytes: measured.bytes, sha256: measured.sha256 }));
  } finally {
    await browser.close();
  }
}

const signal = new AbortController().signal;

const factory = new IndexedDbDouble().factory, store = browserBlobStore({ factory });
const input = createByteFileStagingV1(store);
const original = await input.keep(new Blob([glb]), { signal, progress() {} });
const reference = parseByteFileUrl(original)!;
const leafHashes = [];
for (let at = 0; at < glb.length; at += BYTE_CHUNK_BYTES) leafHashes.push(Buffer.from(blake3(glb.subarray(at, at + BYTE_CHUNK_BYTES))));
assert.equal(reference.root, Buffer.from(blake3(Buffer.concat(leafHashes))).toString("hex"));
const load = async (hash: string) => (await store.get(hash))?.bytes;
const revision = "a".repeat(64);
for (const schema of ["manifest", "block5d.catalog.geometry.v2"]) {
  const row = { url: "semio-catalog:meshes/0.glb" };
  const manifest = JSON.stringify(schema === "manifest" ? { schema, objectKinds: [{ representations: [row] }] } : { schema, representations: [row] });
  const plan = JSON.stringify({ version: 1, revision, entries: [{ path: "catalog.json", text: manifest }, { path: "meshes/0.glb", reference: original }] });
  const chunks: Uint8Array[] = [];
  let closed = false;
  await deliverRetainedZipPlan("part.puzzle-catalog.zip", "application/zip", plan, {
    signal, active: () => true,
    beginRead: async (actual: string) => { assert.equal(actual, revision); return { assertCurrent: async () => {}, readRange: async (url: string, from: number, to: number) => readByteFileRange(parseByteFileUrl(url)!, from, to, load) }; },
    sinkFactory: async () => ({ write: async (bytes: Uint8Array) => { chunks.push(bytes.slice()); }, close: async () => { closed = true; }, abort: async () => { throw Error("unexpected abort"); } }),
  });
  assert.ok(closed);
  const zip = Buffer.concat(chunks);
  assert.deepEqual(Buffer.from(unzipSync(zip)["meshes/0.glb"]!), Buffer.from(glb));
  const output = createByteFileStagingV1(store);
  const selected = await pickPortableCatalogV1(new File([zip], "part.puzzle-catalog.zip"), schema, { signal, progress() {}, keepVerified: output.keepVerified });
  assert.equal(selected.contents, manifest);
  assert.equal(JSON.parse(selected.args.fileCatalogAssets)["0"], original);
  assert.deepEqual(Buffer.from(await readByteFileRange(parseByteFileUrl(selected.references[0])!, 0, glb.length, load)), Buffer.from(glb));
  await output.release();
}
await input.release();
assert.deepEqual(await store.holders(), []);
console.log("large textured OBJ source GLB retained through 3D and 5D catalog ZIP staging with exact byte root");

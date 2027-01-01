import { strict as assert } from "node:assert";
import { pathToFileURL } from "node:url";
import { unzipSync } from "three/addons/libs/fflate.module.js";

const root = process.cwd();
const writer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🗜️retained-zip/🟦️.ts";
const { deliverRetainedZipPlan } = await import(pathToFileURL(`${root}/${writer}`).href);
const fixture = await Bun.file(`${root}/✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json`).json();
const positions = Buffer.alloc(fixture.bundle.mesh.vertices.length * 4);
fixture.bundle.mesh.vertices.forEach((value: number, index: number) => positions.writeFloatLE(value, index * 4));
const json = Buffer.from(JSON.stringify({ asset: { version: "2.0" }, buffers: [{ byteLength: positions.length }], bufferViews: [{ buffer: 0, byteLength: positions.length }], extras: { padding: "x".repeat(fixture.bundle.mesh.paddingBytes * 4) } }));
const jsonLength = (json.length + 3) & ~3;
const glb = Buffer.alloc(20 + jsonLength + 8 + positions.length);
glb.write("glTF", 0); glb.writeUInt32LE(2, 4); glb.writeUInt32LE(glb.length, 8);
glb.writeUInt32LE(jsonLength, 12); glb.write("JSON", 16); glb.fill(0x20, 20, 20 + jsonLength); json.copy(glb, 20);
glb.writeUInt32LE(positions.length, 20 + jsonLength); glb.write("BIN\0", 24 + jsonLength); positions.copy(glb, 28 + jsonLength);
const manifest = structuredClone(fixture.wire);
manifest.representations[1].url = "semio-catalog:meshes/1.glb";
const revision = "ab".repeat(32);
const reference = `semio-blob:${"a".repeat(64)}:${glb.length}b`;
const plan = JSON.stringify({ version: 1, revision, entries: [{ path: "catalog.json", text: JSON.stringify(manifest) }, { path: "meshes/1.glb", reference }] });
for (const stale of [false, true]) {
  const chunks: Uint8Array[] = [];
  let closed = 0, aborted = 0, offset = 0, checks = 0;
  const delivery = deliverRetainedZipPlan("catalog.zip", "application/zip", plan, {
    signal: new AbortController().signal,
    active: () => true,
    beginRead: async (actual: string) => {
      assert.equal(actual, revision);
      return {
        readRange: async (url: string, from: number, to: number, maximum: number) => {
          assert.equal(url, reference); assert.equal(from, offset); assert.ok(to - from <= maximum); offset = to;
          return glb.subarray(from, to);
        },
        assertCurrent: async () => { checks++; if (stale) throw Error("fixture-stale-revision"); },
      };
    },
    sinkFactory: async () => ({ write: async (chunk: Uint8Array) => { chunks.push(chunk.slice()); }, close: async () => { closed++; }, abort: async () => { aborted++; } }),
  });
  if (stale) {
    await assert.rejects(delivery, /fixture-stale-revision/);
    assert.deepEqual([closed, aborted, checks], [0, 1, 1]);
  } else {
    const count = await delivery;
    assert.deepEqual([closed, aborted, checks], [1, 0, 1]);
    assert.equal(offset, glb.length);
    const zip = Buffer.concat(chunks); assert.equal(zip.length, count);
    const members = unzipSync(zip);
    assert.deepEqual(JSON.parse(Buffer.from(members["catalog.json"]!).toString("utf8")), manifest);
    assert.deepEqual(Buffer.from(members["meshes/1.glb"]!), glb);
    const load = (path: string) => import(pathToFileURL(`${root}/${path}`).href);
    const base = "🧰️framework/🛍️products/💻️os/🔨️modules";
    const shell = `${base}/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers`;
    const cache = `${base}/🏪️store/👷️worker/🧱️blob-cache`;
    const { pickPortableCatalogV1 } = await load(`${shell}/🎒️portable-catalog/🟦️.ts`);
    const { createByteFileStagingV1 } = await load(`${shell}/🗂️byte-file-import/🟦️.ts`);
    const { browserBlobStore } = await load(`${cache}/🗄️store/🟦️.ts`);
    const { IndexedDbDouble } = await load(`${cache}/🧪️tests/🗄️indexeddb-double/🟦️.ts`);
    const { parseByteFileUrl, readByteFile } = await load("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts");
    const store = browserBlobStore({ factory: new IndexedDbDouble().factory });
    const staging = createByteFileStagingV1(store);
    const picked = await pickPortableCatalogV1(new File([zip], "fixture.puzzle-catalog.zip"), manifest.schema, {
      signal: new AbortController().signal, progress() {}, keepVerified: staging.keepVerified,
    });
    assert.deepEqual(JSON.parse(picked.contents), manifest);
    assert.equal(picked.references.length, 1);
    assert.equal(picked.args.fileCatalog, manifest.schema);
    const assets = JSON.parse(picked.args.fileCatalogAssets);
    assert.equal(assets["1"], picked.references[0]);
    const reference = parseByteFileUrl(assets["1"]); assert.ok(reference);
    const restored = await readByteFile(reference, async (hash: string) => (await store.get(hash))?.bytes);
    assert.deepEqual(Buffer.from(restored), glb);
    const submitted = staging.submitMany(picked.references);
    assert.equal(submitted.length, 1);
    await staging.release();
    await Promise.all(submitted.map((file: { release(): Promise<void> }) => file.release()));
    assert.deepEqual(await store.holders(), []);
    const damaged = Buffer.from(zip);
    const damagedOffset = damaged.indexOf(Buffer.from("glTF")); assert.ok(damagedOffset >= 0);
    damaged[damagedOffset + 24] ^= 1;
    const refused = createByteFileStagingV1(store);
    await assert.rejects(pickPortableCatalogV1(new File([damaged], "damaged.puzzle-catalog.zip"), manifest.schema, {
      signal: new AbortController().signal, progress() {}, keepVerified: refused.keepVerified,
    }));
    await refused.release();
    assert.deepEqual(await store.holders(), []);
  }
}
console.log("Block5D geometry fixture: paged ZIP, verified staged bytes and stale-owner abort pass (mock source, IndexedDB double, fflate oracle)");

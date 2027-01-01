import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { unzipSync } from "three/addons/libs/fflate.module.js";
import { blake3 } from "@noble/hashes/blake3.js";
import fixture from "../../../../../../../✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json";
import { deliverSegmentedRetainedZipPlan } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🗜️retained-zip/🟦️.ts";
import { pickPortableCatalogV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎒️portable-catalog/🟦️.ts";
import { createByteFileStagingV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🗂️byte-file-import/🟦️.ts";
import { byteFileSources } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🫙️byte-file-source/🟦️.ts";
import { browserBlobStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { parseByteFileUrl, readByteFile } from "../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";

function check(condition: unknown, detail: string): asserts condition { if (!condition) throw Error(detail); }
function same(a: Uint8Array, b: Uint8Array) { return a.length === b.length && a.every((value, i) => value === b[i]); }
function toHex(bytes: Uint8Array) { return Array.from(bytes, byte => byte.toString(16).padStart(2, "0")).join(""); }
function fixtureGlb(multiplier: number) {
  const vertices = fixture.bundle.mesh.vertices;
  const positions = new Uint8Array(vertices.length * 4);
  const values = new DataView(positions.buffer);
  vertices.forEach((value, i) => values.setFloat32(i * 4, value, true));
  const source = new TextEncoder().encode(JSON.stringify({ asset: { version: "2.0" }, buffers: [{ byteLength: positions.length }], bufferViews: [{ buffer: 0, byteLength: positions.length }], extras: { padding: "x".repeat(fixture.bundle.mesh.paddingBytes * multiplier) } }));
  const length = (source.length + 3) & ~3;
  const bytes = new Uint8Array(20 + length + 8 + positions.length), view = new DataView(bytes.buffer);
  bytes.set([103, 108, 84, 70]); view.setUint32(4, 2, true); view.setUint32(8, bytes.length, true);
  view.setUint32(12, length, true); bytes.set([74, 83, 79, 78], 16); bytes.fill(32, 20, 20 + length); bytes.set(source, 20);
  view.setUint32(20 + length, positions.length, true); bytes.set([66, 73, 78, 0], 24 + length); bytes.set(positions, 28 + length);
  return bytes;
}
function largeGeometryGlb() {
  const count = 270_000, positions = new Uint8Array(count * 12), values = new DataView(positions.buffer);
  for (let i = 0; i < count; i++) {
    values.setFloat32(i * 12, (i % 3) === 1 ? 1 : 0, true);
    values.setFloat32(i * 12 + 4, (i % 3) === 2 ? 1 : 0, true);
    values.setFloat32(i * 12 + 8, Math.floor(i / 3) / 100_000, true);
  }
  const json = new TextEncoder().encode(JSON.stringify({ asset: { version: "2.0" }, buffers: [{ byteLength: positions.length }], bufferViews: [{ buffer: 0, byteLength: positions.length }], accessors: [{ bufferView: 0, componentType: 5126, count, type: "VEC3", min: [0, 0, 0], max: [1, 1, (count / 3 - 1) / 100_000] }], meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }], nodes: [{ mesh: 0 }], scenes: [{ nodes: [0] }], scene: 0 }));
  const n = (json.length + 3) & ~3, bytes = new Uint8Array(28 + n + positions.length), view = new DataView(bytes.buffer);
  bytes.set([103, 108, 84, 70]); view.setUint32(4, 2, true); view.setUint32(8, bytes.length, true);
  view.setUint32(12, n, true); bytes.set([74, 83, 79, 78], 16); bytes.fill(32, 20, 20 + n); bytes.set(json, 20);
  view.setUint32(20 + n, positions.length, true); bytes.set([66, 73, 78, 0], 24 + n); bytes.set(positions, 28 + n);
  return bytes;
}
async function verifyCatalogChrome() {
  const glb = largeGeometryGlb(), inline = fixtureGlb(9), manifest = structuredClone(fixture.wire);
  manifest.representations[0].url = "semio-catalog:meshes/0.glb";
  manifest.representations[1].url = "semio-catalog:meshes/1.glb";
  const parsed = await new GLTFLoader().parseAsync(glb.buffer, "");
  const mesh = parsed.scene.children[0] as unknown as { geometry: { attributes: { position: { count: number } } } };
  check(mesh.geometry.attributes.position.count === 270_000, "independent GLB geometry");
  const revision = "ab".repeat(32), reference = `semio-blob:${"a".repeat(64)}:${glb.length}b`;
  let binary = "";
  for (let i = 0; i < inline.length; i += 8192) binary += String.fromCharCode(...inline.subarray(i, i + 8192));
  const plan = new TextEncoder().encode(JSON.stringify({ version: 1, revision, entries: [{ path: "catalog.json", text: JSON.stringify(manifest) }, { path: "meshes/0.glb", base64: btoa(binary) }, { path: "meshes/1.glb", reference }] }));
  check(plan.length > 256 * 1024, "segmented plan crosses inline limit");
  let archive = new Uint8Array(), pages = 0, planPages = 0, staleAbort = false;
  for (const stale of [false, true]) {
    console.log("delivery", stale);
    const chunks: Uint8Array[] = []; let offset = 0, planOffset = 0, closed = false, aborted = false;
    try {
      await deliverSegmentedRetainedZipPlan("fixture.puzzle-catalog.zip", "42", "semio-segmented-handle-v1:identity", async operation => {
        check(operation === 42n, "operation binding");
        if (planOffset === plan.length) return undefined;
        const page = plan.subarray(planOffset, planOffset + 4096); planOffset += page.length; planPages++; return page;
      }, {
        signal: new AbortController().signal, active: () => true,
        beginRead: async expected => {
          check(expected === revision, "revision binding");
          return { readRange: async (url, from, to, maximum) => {
            check(url === reference && from === offset && to - from <= maximum, "range binding"); offset = to; pages++;
            return glb.subarray(from, to);
          }, assertCurrent: async () => { if (stale) throw Error("fixture-stale-revision"); } };
        },
        sinkFactory: async () => ({ write: async chunk => { chunks.push(chunk.slice()); }, close: async () => { closed = true; }, abort: async () => { aborted = true; } }),
      });
      check(!stale && closed && !aborted && offset === glb.length, "writer completion");
      archive = new Uint8Array(chunks.reduce((sum, chunk) => sum + chunk.length, 0));
      let at = 0; for (const chunk of chunks) { archive.set(chunk, at); at += chunk.length; }
    } catch (error) {
      check(stale && error instanceof Error && error.message === "fixture-stale-revision" && !closed && aborted, "stale source cleanup");
      staleAbort = true;
    }
  }
  console.log("unzip");
  const independent = unzipSync(archive);
  check(same(independent["meshes/0.glb"]!, inline) && same(independent["meshes/1.glb"]!, glb), "independent ZIP bytes");
  check(JSON.stringify(JSON.parse(new TextDecoder().decode(independent["catalog.json"]))) === JSON.stringify(manifest), "independent ZIP manifest");
  const store = browserBlobStore({ factory: indexedDB }), staging = createByteFileStagingV1(store);
  let stagedIndex = 0;
  console.log("pick");
  const picked = await pickPortableCatalogV1(new File([archive], "fixture.puzzle-catalog.zip"), manifest.schema, {
    signal: new AbortController().signal, progress() {},
    keepVerified: async (file, claim, control) => {
      const expected = [inline, glb][stagedIndex++];
      check(expected !== undefined && claim.byteSize === expected.length && claim.contentBlake3 === toHex(blake3(expected)), "independent file claim");
      return staging.keepVerified(file, claim, control);
    },
  });
  check(picked.contents === JSON.stringify(manifest) && picked.references.length === 2, "catalog metadata");
  const assets = JSON.parse(picked.args.fileCatalogAssets);
  for (const [index, expected] of [inline, glb].entries()) {
    const actual = parseByteFileUrl(assets[String(index)]);
    check(actual !== null && assets[String(index)] === picked.references[index], "stored reference");
    const bytes = await readByteFile(actual, async hash => (await store.get(hash))?.bytes);
    check(same(bytes, expected), "stored byte-tree contents");
  }
  console.log("picked");
  const submitted = staging.submitMany(picked.references);
  check(submitted.length === 2, "exact staging handoff");
  await staging.release();
  check((await store.holders()).length > 0, "submitted holder remains live");
  const durable = [...new Set(submitted.flatMap(owner => [...owner.hashes]))];
  check((await store.hold("browser:fixture-document", durable)).length === 0, "durable tree coverage");
  for (const owner of submitted) await owner.release();
  check((await store.holders()).join() === "browser:fixture-document", "holder retirement");
  const reopened = browserBlobStore({ factory: indexedDB });
  const source = byteFileSources(() => ({ store: reopened, missing: async () => undefined }), { maxBytes: 0, maxEntries: 0 });
  const release = source.retain(assets["1"]);
  const objectUrl = await source.load(assets["1"]);
  const reloaded = new Uint8Array(await (await fetch(objectUrl)).arrayBuffer());
  check(same(reloaded, glb), "World3d retained mesh exact bytes after reopen");
  const scene = await new GLTFLoader().parseAsync(reloaded.buffer, "");
  const rendered = scene.scene.children[0] as unknown as { geometry: { attributes: { position: { count: number; getX(i: number): number; getY(i: number): number } } } };
  check(rendered.geometry.attributes.position.count === 270_000 && rendered.geometry.attributes.position.getX(1) === 1 && rendered.geometry.attributes.position.getY(2) === 1, "World3d reopened geometry");
  release();
  await store.acknowledge("browser:fixture-document");
  check((await store.holders()).length === 0, "durable holder retirement");
  console.log("released");
  const damaged = archive.slice();
  let position = -1; for (let i = 0; i + 4 < damaged.length; i++) if (damaged[i] === 103 && damaged[i + 1] === 108 && damaged[i + 2] === 84 && damaged[i + 3] === 70) { position = i; break; }
  check(position >= 0, "fixture member"); damaged[position + 24] ^= 1;
  const refused = createByteFileStagingV1(store); let rejected = false;
  try { await pickPortableCatalogV1(new File([damaged], "damaged.puzzle-catalog.zip"), manifest.schema, { signal: new AbortController().signal, progress() {}, keepVerified: refused.keepVerified }); }
  catch { rejected = true; }
  await refused.release();
  check(rejected && (await store.holders()).length === 0, "corrupt archive refusal and cleanup");
  return { pages, planPages, planBytes: plan.length, archiveBytes: archive.length, storedBytes: glb.length, inlineBytes: inline.length, staleAbort, staged: picked.references.length, worldGeometry: true, corruptRefused: rejected, holders: 0 };
}
Object.assign(globalThis, { verifyCatalogChrome });

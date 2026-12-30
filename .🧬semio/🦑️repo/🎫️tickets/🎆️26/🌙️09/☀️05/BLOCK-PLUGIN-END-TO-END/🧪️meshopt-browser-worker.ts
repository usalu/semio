/** 🧵️ Bundles and runs the Block export decoder as a module worker in Chrome. */
import assert from "node:assert/strict";
import { mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { MeshoptEncoder } from "meshoptimizer";
import { chromium } from "playwright";
import { build } from "vite";
import { semioProductionTestBoundaryVitePlugin } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🚧️production-test-boundary/🟦️.ts";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { OBJLoader } from "three/addons/loaders/OBJLoader.js";
import { Vector3, type Mesh, type Object3D } from "three";
import { modelFileSetV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🟦️.ts";

const ticket = dirname(fileURLToPath(import.meta.url));
const writer = process.argv[2] === "--writer";
const root = join(ticket, "🗑️generated", writer ? "meshopt-writer-proof" : "meshopt-worker-proof");
await mkdir(root, { recursive: true });
const built = join(root, "dist");
const source = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🧊️mesh-parts/🧵️meshopt-worker/🟦️.ts");
const fixture = JSON.parse(await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set-meshopt.json"), "utf8"));
const { positions, count, stride } = fixture;
await MeshoptEncoder.ready;
const input = MeshoptEncoder.encodeGltfBuffer(new Uint8Array(Float32Array.from(positions).buffer), count, stride, "ATTRIBUTES");
await writeFile(join(root, "index.html"), '<!doctype html><meta charset="utf-8"><script type="module" src="./start.ts"></script>');
const url = JSON.stringify(relative(root, source).replaceAll("\\", "/"));
const writerInput = async () => {
  const extension = "EXT_meshopt_compression";
  const document = { ...fixture.document, extensionsRequired: [extension],
    buffers: [{ byteLength: count * stride }, { byteLength: input.length, uri: "mesh.bin" }],
    bufferViews: [{ buffer: 0, byteLength: count * stride, byteStride: stride,
      extensions: { [extension]: { buffer: 1, byteLength: input.length, byteStride: stride, count, mode: "ATTRIBUTES" } } }] };
  const [model] = await modelFileSetV1([new File([JSON.stringify(document)], "triangle.gltf"), new File([Uint8Array.from(input)], "mesh.bin")], 1_000_000, { signal: new AbortController().signal, progress() {} });
  assert.ok(model && "file" in model);
  return Buffer.from(await model.file.arrayBuffer()).toString("base64");
};
const writerUrl = JSON.stringify(relative(root, resolve(dirname(source), "../🟦️.ts")).replaceAll("\\", "/"));
await writeFile(join(root, "start.ts"), (writer ? [
  'import { writeMeshPartsV1 } from ' + writerUrl + ';',
  'const bytes = Uint8Array.from(atob(' + JSON.stringify(writer ? await writerInput() : "") + '), character => character.charCodeAt(0));',
  'const part = { name: "triangle", url: "file:triangle.glb", translation: [2,0,0], rotation: [0,0,0,1], scale: [1,1,1] };',
  'const sources = { read: async () => bytes, signal: new AbortController().signal, progress() {} };',
  'void (async () => {',
  '  const files = {};',
  '  for (const format of ["glb", "gltf", "obj"]) {',
  '    const file = await writeMeshPartsV1({ format, parts: [part] }, sources);',
  '    files[format] = btoa(String.fromCharCode(...new Uint8Array(await file.arrayBuffer())));',
  '  }',
  '  const original = globalThis.Worker, controller = new AbortController();',
  '  let starts = 0, stops = 0, finished = false, refusal = "";',
  '  globalThis.Worker = class extends original {',
  '    postMessage(...args) { starts++; super.postMessage(...args); queueMicrotask(() => controller.abort()); }',
  '    terminate() { stops++; super.terminate(); }',
  '  };',
  '  try {',
  '    await writeMeshPartsV1({ format: "obj", parts: [part] }, { ...sources, signal: controller.signal, progress: done => { finished ||= done === 1000; } });',
  '  } catch (error) { refusal = error.name; } finally { globalThis.Worker = original; }',
  '  document.body.textContent = JSON.stringify({ files, cancel: { starts, stops, finished, refusal } });',
  '})().catch(error => { document.body.textContent = JSON.stringify({ error: String(error) }); });',
] : [
  'const worker = new Worker(new URL(' + url + ', import.meta.url), { type: "module" });',
  'worker.onmessage = ({ data }) => {',
  '  document.body.textContent = JSON.stringify(data.error ? data : { positions: [...new Float32Array(data.bytes)] });',
  '  worker.terminate();',
  '};',
  'worker.onerror = event => { document.body.textContent = JSON.stringify({ error: event.message || "worker load failed" }); };',
  'const source = Uint8Array.from(' + JSON.stringify([...input]) + ').buffer;',
  'worker.postMessage({ source, count: ' + count + ', stride: ' + stride + ', mode: "ATTRIBUTES", filter: "NONE" }, [source]);',
 ]).join("\n"));
await build({ root, configFile: false, logLevel: "warn", plugins: [semioProductionTestBoundaryVitePlugin()], build: { outDir: built, emptyOutDir: true }, worker: { format: "es", plugins: () => [semioProductionTestBoundaryVitePlugin()] } });

async function exportedPositions(format: string, value: string): Promise<number[]> {
  const bytes = Buffer.from(value, "base64");
  globalThis.ProgressEvent ??= class extends Event {} as unknown as typeof ProgressEvent;
  const scene: Object3D = format === "obj"
    ? new OBJLoader().parse(bytes.toString("utf8"))
    : (await new GLTFLoader().parseAsync(format === "gltf" ? bytes.toString("utf8") : Uint8Array.from(bytes).buffer, "")).scene;
  scene.updateMatrixWorld(true);
  const values: number[] = [];
  scene.traverse(object => {
    const mesh = object as Mesh;
    if (!mesh.isMesh) return;
    const position = mesh.geometry.getAttribute("position");
    for (let at = 0; at < position.count; at++) values.push(...new Vector3().fromBufferAttribute(position, at).applyMatrix4(mesh.matrixWorld).toArray());
  });
  return values;
}

const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    const url = decodeURIComponent(new URL(request.url).pathname);
    const path = resolve(built, url === "/" ? "index.html" : "." + url);
    if (!path.startsWith(built + sep)) return new Response(null, { status: 404 });
    const file = Bun.file(path);
    if (url === "/favicon.ico") return new Response(null, { status: 404 });
    return new Response(file);
  },
});
try {
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage();
    await page.goto(server.url.href);
    await page.waitForFunction(() => document.body.textContent?.startsWith("{"), undefined, { timeout: 15_000 });
    const received = JSON.parse(await page.locator("body").innerText());
    if (writer) {
      assert.deepEqual(Object.keys(received.files ?? {}), ["glb", "gltf", "obj"], received.error);
      assert.deepEqual(received.cancel, { starts: 1, stops: 1, finished: false, refusal: "AbortError" });
      const expected = positions.map((value: number, at: number) => value + (at % 3 === 0 ? 2 : 0));
      for (const [format, bytes] of Object.entries(received.files)) assert.deepEqual(await exportedPositions(format, String(bytes)), expected, format);
    } else assert.deepEqual(received, { positions });
    const chunks = await readdir(join(built, "assets"));
    const assets = await Promise.all(chunks.map(async file => ({ file, bytes: (await readFile(join(built, "assets", file))).length })));
    if (!writer) assert.ok(assets.reduce((total, asset) => total + asset.bytes, 0) < 128 * 1024, "The mesh decoding worker must avoid loading UI or PDF renderer bundles");
    console.log(JSON.stringify({ positions, formats: writer ? Object.keys(received.files) : undefined, cancel: received.cancel, assets }));
  } finally { await browser.close(); }
} finally { await server.stop(true); }

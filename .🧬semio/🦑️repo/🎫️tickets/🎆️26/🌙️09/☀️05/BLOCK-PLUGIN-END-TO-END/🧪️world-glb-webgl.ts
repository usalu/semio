import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const directory = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
await mkdir(directory, { recursive: true });
const entry = join(directory, "world-glb-webgl-entry.ts");
const receipts = JSON.stringify(resolve(process.argv[2]!));
const observer = JSON.stringify(resolve(process.argv[3]!));
await writeFile(entry, [
  "import { WebGLRenderer, Scene, OrthographicCamera } from 'three';",
  "import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';",
  "import { recordWorldDraw, watchWorldGlbDrawV1, retireWorldDrawV1 } from " + receipts + ";",
  "import { observeGlbDrawV1 } from " + observer + ";",
  String.raw
`
function triangleGlb() {
  const coords = new Float32Array([-0.5, -0.5, 0, 0.5, -0.5, 0, 0, 0.5, 0]);
  const model = {
    asset: { version: "2.0" },
    extensionsUsed: ["KHR_materials_unlit"],
    scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0 }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 }, material: 0 }] }],
    materials: [{ extensions: { KHR_materials_unlit: {} }, pbrMetallicRoughness: { baseColorFactor: [1, 0, 0, 1] } }],
    accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [-0.5, -0.5, 0], max: [0.5, 0.5, 0] }],
    bufferViews: [{ buffer: 0, byteLength: coords.byteLength }],
    buffers: [{ byteLength: coords.byteLength }],
  };
  const encoded = new TextEncoder().encode(JSON.stringify(model));
  const jsonLength = (encoded.byteLength + 3) & ~3;
  const bytes = new Uint8Array(28 + jsonLength + coords.byteLength);
  const fields = new DataView(bytes.buffer);
  for (const [offset, word] of [[0, 0x46546c67], [4, 2], [8, bytes.length], [12, jsonLength], [16, 0x4e4f534a], [20 + jsonLength, coords.byteLength], [24 + jsonLength, 0x004e4942]]) fields.setUint32(offset, word, true);
  bytes.fill(0x20, 20, 20 + jsonLength);
  bytes.set(encoded, 20);
  bytes.set(new Uint8Array(coords.buffer), 28 + jsonLength);
  return bytes.buffer;
}

globalThis.drawReceiptSmoke = async () => {
  const renderer = new WebGLRenderer({ preserveDrawingBuffer: true, alpha: false });
  renderer.setSize(64, 64);
  const canvas = renderer.domElement;
  const surface = document.createElement("section");
  surface.dataset.meshesJson = "[]";
  surface.dataset.worldGeometryRevision = "1";
  surface.append(canvas);
  document.body.append(surface);
  const world = new Scene();
  const camera = new OrthographicCamera(-1, 1, 1, -1, 0.1, 10);
  camera.position.z = 2;
  const model = await new GLTFLoader().parseAsync(triangleGlb(), "");
  world.add(model.scene);
  const target = { surface, revision: "1", instance: "triangle", mesh: "first", source: "fixture:triangle.glb", committedRevision: "ab".repeat(32) };
  let joined = 0, retired = 0, draws = 0, source = "fixture:other.glb";
  const detach = observeGlbDrawV1(model.scene, (_renderer, _scene, _camera, geometry) => {
    draws++;
    recordWorldDraw(canvas, surface, "1", true, target.instance, target.instance, target.mesh, geometry.getAttribute("position").count, source, target.committedRevision, draws > 1);
  });
  const stop = watchWorldGlbDrawV1(canvas, target, () => { joined++; });
  try {
    renderer.render(world, camera);
    await Promise.resolve();
    if (joined !== 0 || draws !== 1) throw Error("wrong GLB draw settled the watch");
    source = target.source;
    renderer.render(world, camera);
    if (joined !== 0) throw Error("watch fired inside the draw");
    await Promise.resolve();
    if (joined !== 1 || draws !== 2) throw Error("fresh GLB draw did not settle once");
    const pixel = new Uint8Array(4);
    const gl = renderer.getContext();
    gl.readPixels(32, 32, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
    if (pixel[0] < 200 || pixel[1] > 30 || pixel[2] > 30 || pixel[3] !== 255) throw Error("expected red triangle pixel");
    watchWorldGlbDrawV1(canvas, target, () => { retired++; });
    renderer.render(world, camera);
    retireWorldDrawV1(canvas);
    await Promise.resolve();
    if (retired !== 0) throw Error("retired renderer settled an exact watch");
    return { draws, matched: joined, retired, pixel: [...pixel], triangles: renderer.info.render.triangles };
  } finally { stop(); detach(); renderer.dispose(); renderer.forceContextLoss(); surface.remove(); }
};
`
].join("\n"));
const bundle = await Bun.build({ entrypoints: [entry], target: "browser", format: "esm", minify: { syntax: true } });
if (!bundle.success) throw new Error(bundle.logs.map(String).join("\n"));
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
try {
  const page = await browser.newPage();
  page.on("pageerror", error => console.error(error));
  await page.addScriptTag({ type: "module", content: await bundle.outputs[0]!.text() });
  await page.waitForFunction(() => Object.hasOwn(globalThis, "drawReceiptSmoke"), undefined, { timeout: 5000 });
  const result = await page.evaluate(() => (globalThis as typeof globalThis & { drawReceiptSmoke: () => Promise<unknown> }).drawReceiptSmoke());
  console.log(JSON.stringify({ chrome: browser.version(), result }));
} finally { await browser.close(); }

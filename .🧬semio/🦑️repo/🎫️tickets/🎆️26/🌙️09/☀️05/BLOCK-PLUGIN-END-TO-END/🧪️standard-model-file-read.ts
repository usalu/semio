import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { modelFilesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🟦️.ts";

const geometry = await readFile(new URL("./🧪️smoke-triangle.obj", import.meta.url), "utf8");
const triangle = new File([geometry, "#" + "x".repeat(800_000)], "triangle.obj");
const abort = new AbortController();
const slice = triangle.slice.bind(triangle);
const bounds: [number, number][] = [];
let returnLate!: (buffer: ArrayBuffer) => void;
const late = new Promise<ArrayBuffer>(resolve => { returnLate = resolve; });
triangle.slice = (start = 0, end = triangle.size, type = "") => {
  bounds.push([start, end]);
  if (bounds.length === 2) {
    queueMicrotask(() => abort.abort());
    return { arrayBuffer: () => late } as Blob;
  }
  return slice(start, end, type);
};
const maximum = 1024 * 1024;
const input = modelFilesV1([triangle], 64, maximum, { signal: abort.signal, progress() {} });
const outcome = await Promise.race([
  input.then(() => "resolved", (error: unknown) => error),
  new Promise(resolve => setTimeout(() => resolve("timeout"), 250)),
]);
returnLate(new ArrayBuffer(256 * 1024));
assert.ok(outcome instanceof Error && outcome.name === "AbortError", "The actual standard model route must abort a pending read slice");
assert.deepEqual(bounds, [[0, 256 * 1024], [256 * 1024, 512 * 1024]]);

const fresh = new File([geometry, "#" + "x".repeat(800_000)], "triangle.obj");
const progress: number[] = [];
const normalized = await modelFilesV1([fresh], 64, maximum, {
  signal: new AbortController().signal,
  progress: (done, total) => progress.push(done / total),
});
assert.ok("file" in normalized[0]!);
assert.ok(progress.some(value => value > 0 && value < 0.5));
assert.equal(progress.at(-1), 1);
assert.deepEqual(progress, [...progress].sort((a,b) => a - b));
const glb = normalized[0]!.file;
globalThis.ProgressEvent ??= class extends Event {} as unknown as typeof ProgressEvent;
const parsed = await new GLTFLoader().parseAsync(await glb.arrayBuffer(), "");
const mesh = parsed.scene.getObjectsByProperty("isMesh", true)[0] as import("three").Mesh;
assert.deepEqual([...mesh.geometry.getAttribute("position").array], [0,0,0,2,0,0,0,1,0]);
const small = new File([geometry], "triangle.obj");
const smallResult = await modelFilesV1([small], 1000, maximum, { signal: new AbortController().signal, progress() {} });
assert.ok("file" in smallResult[0]! && smallResult[0].file === small);
console.log("Standard model import canceled exactly the pending read, preserved the small original, and normalized identical geometry");

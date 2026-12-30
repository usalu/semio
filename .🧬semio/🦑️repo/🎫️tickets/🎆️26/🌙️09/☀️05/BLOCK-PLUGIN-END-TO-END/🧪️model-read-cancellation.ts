import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
globalThis.ProgressEvent ??= class extends Event {} as unknown as typeof ProgressEvent;
import { normalizedOriginalModelV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🟦️.ts";
import { modelGlbStepsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/🔣️.json";
const fixtures = JSON.parse(readFileSync(root, "utf8"));
let release!: (data: ArrayBuffer) => void, began!: () => void;
const held = new Promise<ArrayBuffer>(resolve => { release = resolve; });
const begun = new Promise<void>(resolve => { began = resolve; });
const file = new File(["v 0 0 0"], "slow.obj");
const pendingRead = () => { began(); return held; };
Object.defineProperty(file, "arrayBuffer", { value: pendingRead });
Object.defineProperty(file, "slice", { value: () => ({ arrayBuffer: pendingRead }) });
const abort = new AbortController();
const pending = normalizedOriginalModelV1(file, 1048576, { signal: abort.signal, progress: () => {} });
await begun; abort.abort();
let outcome: unknown;
try { outcome = await Promise.race([pending.then(() => "success", error => error), new Promise<string>(resolve => setTimeout(() => resolve("timeout"), 50))]); }
finally { release(new TextEncoder().encode("v 0 0 0").buffer); await pending.catch(() => {}); }
assert.ok(outcome instanceof Error && outcome.name === "AbortError", `abort did not settle during read: ${outcome}`);
const source = "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n#" + "x".repeat(800_000);
const large = new File([source], "large.obj");
const originalSlice = large.slice.bind(large), spans: number[] = [];
Object.defineProperty(large, "slice", { value: (start: number, end: number) => { spans.push(end - start); return originalSlice(start, end); } });
const progress: number[] = [];
await normalizedOriginalModelV1(large, 2_000_000, { signal: new AbortController().signal, progress: (done, total) => progress.push(done / total) });
assert.ok(spans.length > 1 && spans.every(size => size <= 262144));
assert.ok(progress.some(value => value > 0 && value < .5));
assert.equal(progress.at(-1), 1); assert.ok(progress.every((value, i) => value >= 0 && value <= 1 && (i === 0 || value >= progress[i-1]!)));
let seamGlb: Uint8Array | undefined;
for (const row of fixtures.models) {
  const bytes = row.base64 === undefined ? new TextEncoder().encode(row.text) : Uint8Array.from(Buffer.from(row.base64, "base64"));
  const input = new File([bytes], row.name);
  const steps = modelGlbStepsV1(row.name, input.type, bytes, 2_000_000);
  let value = steps.next(); while (!value.done) value = steps.next();
  const actual = await normalizedOriginalModelV1(input, 2_000_000, { signal: new AbortController().signal, progress: () => {} });
  assert.deepEqual(new Uint8Array(await actual.arrayBuffer()), value.value, row.case);
  if (row.case === "obj texture seams and relative indices") seamGlb = value.value;
}
assert.ok(seamGlb);
const parsed = await new GLTFLoader().parseAsync(Uint8Array.from(seamGlb).buffer, "");
const mesh: any = parsed.scene.children[0];
assert.equal(mesh.geometry.getAttribute("uv").count, 5);
const original = new File([Uint8Array.from(seamGlb)], "seam.glb", { type: "model/gltf-binary" });
const normalized = await normalizedOriginalModelV1(original, 2_000_000, { signal: new AbortController().signal, progress: () => {} });
assert.deepEqual(new Uint8Array(await normalized.arrayBuffer()), seamGlb);
console.log("pending-read abort, bounded progress, fixture parity, Three.js and exact GLB pass-through passed");

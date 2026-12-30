/** ⏱️ Measures native filling planning on the same larger IFC fixture. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { performance } from "node:perf_hooks";
import vector from "./ifc-window-fill-cases.json";

const [mode, baseline] = process.argv.slice(2);
assert.ok((mode === "common" || mode === "optimized") && baseline);
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const wall = join(root, "🧬️schema/🏗️authoring/wall.ts");
const plan: { file: string }[] = JSON.parse(await readFile(join(baseline, "plan.json"), "utf8"));
const index = plan.findIndex(entry => entry.file === relative(process.cwd(), wall).split(sep).join("/"));
assert.ok(index >= 0);
const previous = await readFile(join(baseline, index + ".original"), "utf8");
const opening = await readFile(new URL(mode === "optimized" ? "./ifc-filling-shared-optimized.txt" : "./ifc-wall-opening-shared-candidate.txt", import.meta.url), "utf8");
const filling = await readFile(new URL(mode === "optimized" ? "./ifc-filling-optimized.txt" : "./ifc-window-fill-candidate.txt", import.meta.url), "utf8");
const before = 'import { ifcReal } from "../../🚪️io/step.ts";';
assert.equal(previous.split(before).length, 2);
const overlay = previous.replace(before, before.replace("ifcReal", "ifcReal, ifcNumber")) + opening + "\n" + filling;
Bun.plugin({ name: "measure-filling-planner", setup(builder) {
  builder.onLoad({ filter: /🏗️authoring\/wall\.ts$/u }, ({ path }) => {
    if (resolve(path) === wall) return { contents: overlay, loader: "ts", resolveDir: dirname(path) };
  });
} });

const load = (path: string) => import(pathToFileURL(join(root, path)).href);
const { parseIfc4x3Step } = await load("🚪️io/step.ts");
const { insertIfc4x3WindowFillingSteps } = await load("🧬️schema/🏗️authoring/wall.ts");
const original = await parseIfc4x3Step(await readFile(new URL("./ifc-wall-opening-authored.ifc", import.meta.url), "utf8"));
const planInput = {
  hostId: BigInt(vector.hostId), openingId: BigInt(vector.openingId), windowGuid: vector.windowGuid,
  relationGuid: vector.relationGuid, name: vector.name, thickness: vector.thickness,
};
for (const added of [3000, 15000]) {
  const snapshot = structuredClone(original);
  for (let index = 0; index < added; index++) snapshot.entities.push({
    id: BigInt(100 + index), name: "IFCMATERIAL", args: [{ kind: "string", value: "Sample material" }, { kind: "unset" }, { kind: "unset" }],
  });
  const samples = [];
  let yields = 0;
  for (let sample = 0; sample < 10; sample++) {
    const start = performance.now();
    const steps = insertIfc4x3WindowFillingSteps(snapshot, planInput);
    let next = steps.next();
    yields = 0;
    while (!next.done) {
      yields++;
      next = steps.next();
    }
    const elapsed = performance.now() - start;
    assert.equal(next.value.entities?.added?.length, 16);
    if (sample >= 2) samples.push(elapsed);
  }
  samples.sort((a, b) => a - b);
  console.log(JSON.stringify({ mode, entities: snapshot.entities.length, yields, medianMs: Number(((samples[3] + samples[4]) / 2).toFixed(2)), maxMs: Number(samples[7].toFixed(2)) }));
}

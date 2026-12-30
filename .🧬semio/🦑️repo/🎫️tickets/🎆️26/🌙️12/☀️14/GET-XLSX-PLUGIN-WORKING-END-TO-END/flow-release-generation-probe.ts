import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { dirname, join, parse, resolve } from "node:path";
import { flowBrowserGenerationBindingV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🌐️browser/📦️publication/🎫️generation/🟦️.ts";
import { readTaskGenerationReceiptDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🏁️scheduler/🎫️generation/🟦️.ts";

const fixture = await Bun.file(join(import.meta.dir, "flow-release-generation-vectors.json")).json();
const source = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🎁️browser-package/📦️packages/🦀️rust/📋️project.json";
const project = await Bun.file(resolve(source)).json();
const base = { project: project.name, root: project.root, id: project.name + ":wasm:release", target: "wasm", configuration: "release", definition: project.targets.wasm };
const intent = { version: 1, mode: "release", graph: fixture.graph };
const products = join(parse(process.cwd()).root, "semio-flow-test");
const original = flowBrowserGenerationBindingV1(base, products, intent);
assert.deepEqual(original.outputs, [{ path: join(products, "browser", "release", "flow"), owner: project.targets.wasm.metadata.semio.wasmPackageSourceV1.sourceOwner + "/Cargo.toml:flow-browser" }]);
const observations = [];
for (const row of fixture.cases) {
  const task = { ...base, ...row.task };
  const request = { ...intent, ...row.intent };
  const files = (row.files ?? [".semio-artifact.json", "flow_core.js"]).map(path => ({ path, sha256: "e".repeat(64), bytes: 42 }));
  const receipt = { version: 1, producer: original.producer, graph: original.graph, artifacts: [{ ...original.outputs[0], ...row.artifact, files }], ...row.receipt };
  let accepted = false;
  try {
    const declaration = flowBrowserGenerationBindingV1(task, products, request);
    const data = readTaskGenerationReceiptDataV1(receipt, declaration);
    assert(Object.isFrozen(data) && Object.isFrozen(data.artifacts[0]!.files));
    assert.deepEqual(JSON.parse(JSON.stringify(data)), receipt);
    accepted = true;
  } catch (error) {
    if (error instanceof assert.AssertionError) throw error;
  }
  assert.equal(accepted, row.accept, row.id);
  observations.push({ id: row.id, task: { id: task.id, configuration: task.configuration }, intent: request, declaration: original, receipt, accepted });
}
const file = join(import.meta.dir, "🗑️generated", "flow-generation-probe.json");
await mkdir(dirname(file), { recursive: true });
await Bun.write(file, JSON.stringify(observations));
console.log(observations.length + " real Flow generation and scheduler receipt cases passed");

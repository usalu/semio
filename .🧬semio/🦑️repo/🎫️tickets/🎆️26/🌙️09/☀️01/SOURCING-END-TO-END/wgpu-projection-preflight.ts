import { readFileSync } from "node:fs";
import { join } from "node:path";
import { renderWgpuBrowserBundles } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📽️projection/🟦️.ts";
const root = process.cwd();
const taxonomy = JSON.parse(readFileSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json"), "utf8"));
const result = await renderWgpuBrowserBundles(root, taxonomy.generatorContracts["wgpu-frame-worker"].packageGeneration.browserProfile);
console.log(JSON.stringify({ entries: result.entryInputs.map(row=>({id:row.id, inputs:row.inputs.length})), modules:result.inputs.length, artifacts:result.nodes.length }));

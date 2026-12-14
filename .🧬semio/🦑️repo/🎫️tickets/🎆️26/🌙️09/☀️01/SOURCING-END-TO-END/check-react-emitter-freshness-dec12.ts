import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";

const workspace = process.cwd();
const root = "/Users/ueli/.lv/o/3f08/c/8c8aeb089d9a";
const artifact = join(workspace, ".cache/b/p/m/ep/darwin/562e217e681f548d86be312cbfea006c8d89e985a4fbb5eaea727d8aeb658dd1/compilation");
const { staleDescriptorEmitterInputsV1, staleDescriptorEmitterCargoInputsV1 } = await import(join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🌡️freshness/🟦️.ts"));
const { decodeCargoProvenanceV1 } = await import(join(workspace, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts"));
const observation = await readFile(join(artifact, "receipt.json"), "utf8");
const index = JSON.parse(await readFile(join(artifact, "index.json"), "utf8"));
const files = new Map((await readdir(join(artifact, "blobs"))).map(name => ["blobs/" + name, { path: join(artifact, "blobs", name) }]));
for (const target of [root, workspace]) {
  const sources = await staleDescriptorEmitterInputsV1(observation, target, undefined, workspace);
  const cargo = await staleDescriptorEmitterCargoInputsV1(decodeCargoProvenanceV1(observation), target, { origin: index.origin, files }, undefined, workspace);
  console.log(JSON.stringify({ target, sources, cargo }));
}

/** 🚚️ Stages the runtime assets of the canvas for a private copy, from the owner's own list. usage: bun stage-assets.mjs <copy of the snapshot> */
import { copyFileSync, existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
const root = process.argv[2];
const { runtimeAssetStageTrees } = await import(join(root, "🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts"));
for (const tree of runtimeAssetStageTrees(join(root, ".cache/b/p/m"), "prototype")) {
  rmSync(tree.root, { recursive: true, force: true }); mkdirSync(tree.root, { recursive: true });
  for (const { name, source } of tree.files) { const target = join(tree.root, name); mkdirSync(dirname(target), { recursive: true }); if (!existsSync(join(root, source))) throw new Error(`missing ${source}`); copyFileSync(join(root, source), target); }
  writeFileSync(join(tree.root, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: tree.owner, files: tree.files.map(file => file.name).sort() }) + "\n");
  console.log(tree.destination, tree.files.length);
}
/** 🏷️ The materialized component carries the same marker, with every file it consists of. */
const { componentModuleOwnerV1 } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/📋️data/🟦️.ts"));
const { readdirSync, statSync } = await import("node:fs");
const component = join(root, ".cache/b/p/m/browser/prototype/modules/🏬️bim");
const files = readdirSync(component, { recursive: true }).map(String).filter(name => name !== ".semio-artifact.json" && statSync(join(component, name)).isFile()).sort();
writeFileSync(join(component, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: componentModuleOwnerV1("🌎️hub/🧩️compositions/🏙️bim/🧩️component/📦️packages/🦀️rust"), files }) + "\n");
console.log("component", files.length);

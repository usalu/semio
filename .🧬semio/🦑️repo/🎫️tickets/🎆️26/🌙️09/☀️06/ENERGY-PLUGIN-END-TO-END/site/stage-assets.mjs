/** 🚚️ Stages the canvas runtime assets and marks energy's materialized component in an interface source (after BIM's site/stage-assets.mjs).
 * usage: bun stage-assets.mjs <interface source> */
import {copyFileSync, existsSync, mkdirSync, readdirSync, rmSync, statSync, writeFileSync} from "node:fs";
import {dirname, join, resolve} from "node:path";

const root = resolve(process.argv[2]);
const {runtimeAssetStageTrees} = await import(join(root, "🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts"));
for (const tree of runtimeAssetStageTrees(join(root, ".cache/b/p/m"), "prototype")) {
  rmSync(tree.root, {recursive: true, force: true});
  mkdirSync(tree.root, {recursive: true});
  for (const {name, source} of tree.files) {
    const target = join(tree.root, name);
    mkdirSync(dirname(target), {recursive: true});
    if (!existsSync(join(root, source))) throw Error("missing " + source);
    copyFileSync(join(root, source), target);
  }
  writeFileSync(join(tree.root, ".semio-artifact.json"), JSON.stringify({version: 1, owner: tree.owner, files: tree.files.map(file => file.name).sort()}) + "\n");
  console.log(tree.destination, tree.files.length);
}
const {componentModuleOwnerV1} = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/📋️data/🟦️.ts"));
const modules = join(root, ".cache/b/p/m/browser/prototype/modules"), component = join(modules, "🔋️energy");
const files = readdirSync(component, {recursive: true}).map(String).filter(name => name !== ".semio-artifact.json" && statSync(join(component, name)).isFile()).sort();
writeFileSync(join(component, ".semio-artifact.json"), JSON.stringify({version: 1, owner: componentModuleOwnerV1("🌎️hub/🧩️compositions/🔋️energy/🧩️component/📦️packages/🦀️rust"), files}) + "\n");
console.log("component", files.length);

// Stages the canvas runtime asset trees into a products store without the graph service: the same trees, files and markers as
// `semio-framework-canvas:stage-runtime-assets`. Run: node <this file> <checkout> <products root> <prototype|release>
import { copyFile, mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [checkout, products, mode] = process.argv.slice(2).map((value, index) => (index < 2 ? resolve(value) : value));
const framework = join(checkout!, "🧰️framework");
const { runtimeAssetStageTrees } = await import(pathToFileURL(join(framework, "🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts")).href);
for (const tree of runtimeAssetStageTrees(products!, mode!)) {
  await mkdir(tree.root, { recursive: true });
  for (const file of tree.files) await copyFile(join(checkout!, file.source), join(tree.root, file.name));
  await writeFile(join(tree.root, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: tree.owner, files: tree.files.map((file: { name: string }) => file.name) }));
}

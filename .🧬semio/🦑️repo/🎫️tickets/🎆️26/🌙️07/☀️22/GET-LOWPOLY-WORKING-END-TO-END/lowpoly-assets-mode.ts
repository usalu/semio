/** 📦️ Stages the canvas runtime assets of the live tree with their ownership receipts into the products root of a private copy. Usage: bun lowpoly-assets.ts <repository> <private copy> */
import { copyFile, mkdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
const [repository, copy, mode] = process.argv.slice(2) as [string, string, string];
if (mode !== "prototype" && mode !== "release") throw Error("mode must be prototype or release");
const { runtimeAssetStageTrees } = await import(join(repository, "🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts"));
for (const tree of runtimeAssetStageTrees(join(copy, ".cache/b/p/m"), mode)) {
  await rm(tree.root, { recursive: true, force: true });
  await mkdir(tree.root, { recursive: true });
  for (const file of tree.files) await copyFile(join(repository, file.source), join(tree.root, file.name));
  await writeFile(join(tree.root, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: tree.owner, files: tree.files.map((file: { name: string }) => file.name).sort() }));
}

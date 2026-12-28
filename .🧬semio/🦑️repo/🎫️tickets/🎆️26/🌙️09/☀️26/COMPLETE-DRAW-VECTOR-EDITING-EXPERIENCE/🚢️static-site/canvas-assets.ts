/** 🖼️ Puts Canvas's runtime assets (math, text, mono and emoji faces, icon pack) among the products of a snapshot: the products of a component cut do not hold them, and copying them needs no compiler. */
import { copyFile, mkdir, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [snapshot, mode] = process.argv.slice(2);
if (!snapshot || (mode !== "prototype" && mode !== "release")) throw Error("usage: canvas-assets.ts <snapshot> <prototype|release>");
const root = resolve(snapshot);
const { runtimeAssetStageTrees } = await import(pathToFileURL(join(root, "🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts")).href);
let count = 0;
for (const tree of runtimeAssetStageTrees(join(root, ".cache/b/p/m"), mode)) {
  await rm(tree.root, { recursive: true, force: true });
  for (const file of tree.files) {
    await mkdir(dirname(join(tree.root, file.name)), { recursive: true });
    await copyFile(join(root, file.source), join(tree.root, file.name));
    count++;
  }
  await writeFile(join(tree.root, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: tree.owner, files: tree.files.map((file: { name: string }) => file.name) }));
}
console.log(`[canvas-assets] ${count} files staged`);

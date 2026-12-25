/** 🔤️ Stages the fonts and icons that the browser engines and the component fetch at run time, for the distribution to copy to their routes. Usage (cwd: the site's copy, environment of env.sh): bun runtime-assets.ts */
import { copyFileSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { isAbsolute, join } from "node:path";
const root = process.cwd();
const { runtimeAssetStageTrees } = await import(join(root, "🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts"));
const { repositoryCachePartitionRootDataV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts"));
for (const tree of runtimeAssetStageTrees(repositoryCachePartitionRootDataV1(root, "products"), "release")) {
  rmSync(tree.root, { recursive: true, force: true });
  mkdirSync(tree.root, { recursive: true });
  for (const file of tree.files) copyFileSync(isAbsolute(file.source) ? file.source : join(root, file.source), join(tree.root, file.name));
  writeFileSync(join(tree.root, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: tree.owner, files: tree.files.map((file: { name: string }) => file.name).sort() }));
}

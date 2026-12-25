/** 🔤️ Copies the fonts and icons the browser engines and the component fetch at run time into a bundled site, at the routes they fetch them from. Usage (cwd: the site's copy): bun runtime-assets.ts <site folder> */
import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, isAbsolute, join } from "node:path";
const { runtimeAssetStageTrees } = await import(join(process.cwd(), "🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts"));
const site = process.argv[2]!;
for (const tree of runtimeAssetStageTrees(join(site, "."), "release")) for (const file of tree.files) {
  const target = join(site, tree.destination, file.name);
  mkdirSync(dirname(target), { recursive: true });
  copyFileSync(isAbsolute(file.source) ? file.source : join(process.cwd(), file.source), target);
}

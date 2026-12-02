/** 🩺️ Checks the styled 3D bodies of every rendition file (all styles, all scales) with the real validators (`validateRendition`: kernel body validators, swatch, bone, material and the 3D envelope against the realistic body of the same scale) and counts the solids per scale.
 * Run: `repo capacity run --memory=3000 --cpu=1 -- <bun> 🧰️check-volumes.ts [--asset a,b] [--style goofy,retro] [--scale 100,200] [--issues-only true]`; prints the files and their issues, with exit code 1 for invalid volumes.
 */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, path)).href);
const { assetPathsFromFiles, availableStyles, DEFAULT_CATALOG_ROOT, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const list = (name: string): readonly string[] | undefined => flags.get(name)?.split(",").filter((entry) => entry !== "");
const onlyAssets = list("asset");
const onlyStyles = list("style");
const onlyScales = list("scale");
const issuesOnly = flags.get("issues-only") === "true";
const root = DEFAULT_CATALOG_ROOT;
const styles = new Map<string, any>((await loadStyles(root)).map((entry: any) => [entry.style.id, entry.style]));
const scaleOf = (path: string): string | undefined => /^volumes\.(\d+)/u.exec(path)?.[1];
let failed = 0;
let files = 0;
for (const entry of await assetPathsFromFiles(root)) {
  if (onlyAssets !== undefined && !onlyAssets.includes(entry.folder)) continue;
  const ids = (await availableStyles(entry.categoryFolder, entry.folder, root)).filter((id: string) => id !== "realistic" && (onlyStyles === undefined || onlyStyles.includes(id)));
  if (ids.length === 0) continue;
  const asset = JSON.parse(readFileSync(entry.path, "utf8")).asset;
  for (const id of ids) {
    const document = await readRendition(entry.categoryFolder, entry.folder, id, root);
    if (document === null) continue;
    files++;
    if (issuesOnly && files % 100 === 0) console.error(`Validated ${files} volume files`);
    const volumes = (document.rendition as any).volumes;
    if (volumes === undefined) { console.log(`${entry.folder}/${id}: no volumes yet`); continue; }
    const issues = validateRendition(asset, styles.get(id), document.rendition) as { path: string; code: string; message: { en: string } }[];
    const bodies = Object.entries(volumes).filter(([scale]) => onlyScales === undefined || onlyScales.includes(scale)).map(([scale, v]: [string, any]) => `1:${scale} ${v.body.length} solids`);
    const mine = issues.filter((i) => i.path.startsWith("volumes") && (onlyScales === undefined || scaleOf(i.path) === undefined || onlyScales.includes(scaleOf(i.path)!)));
    if (!issuesOnly || mine.length > 0) console.log(`${entry.folder}/${id}: ${bodies.join(", ")}; volume issues ${mine.length}`);
    for (const i of mine.slice(0, 12)) console.log(`   ${i.code} ${i.path}: ${i.message.en.slice(0, 200)}`);
    if (mine.length > 0) failed += 1;
  }
}
console.log(failed === 0 ? `volumes: all valid (${files} files)` : `volumes: ${failed} of ${files} file(s) with issues`);
process.exit(failed === 0 ? 0 : 1);

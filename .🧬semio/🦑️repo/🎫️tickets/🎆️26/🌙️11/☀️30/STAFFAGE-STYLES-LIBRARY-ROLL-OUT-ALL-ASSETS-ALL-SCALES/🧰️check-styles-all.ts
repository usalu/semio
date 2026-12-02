/** 🩺️ Checks every rendition file of the catalog (all styles, all scales) with the real validators: the style registries, the manifest `styles`, and `validateRendition` (schema-level meaning, valid range, envelope of the 2D views and of the 3D body against the realistic asset at the same scale, kernel body validators, `style-volumes-mismatch`).
 * Run: `repo capacity run --memory=3000 --cpu=1 -- <bun> 🧰️check-styles-all.ts [--style goofy,retro] [--asset a,b] [--scale 100,200] [--limit 20]`; prints one line per problem and a summary, exit code 1 on any problem. `--scale` keeps only the issues of those scales (the file is still validated whole). Nothing is written.
 */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { scopeManifest } from "./🧰️manifest-scope";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, path)).href);
const { assetPathsFromFiles, availableStyles, DEFAULT_CATALOG_ROOT, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { manifestStylesIssues, validateRendition, validateStyle } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const list = (name: string): readonly string[] | undefined => flags.get(name)?.split(",").filter((entry) => entry !== "");
const onlyStyles = list("style");
const onlyAssets = list("asset");
const onlyScales = list("scale");
const limit = Number(flags.get("limit") ?? 20);
const scaleOf = (path: string): string | undefined => /^(?:representations|volumes)\.(\d+)/u.exec(path)?.[1];

const started = Date.now();
const root = DEFAULT_CATALOG_ROOT;
const styles = await loadStyles(root);
let problems = 0;
const report = (at: string, issues: readonly { code: string; path: string; message: { en: string } }[]): void => {
  const kept = onlyScales === undefined ? issues : issues.filter((issue) => { const scale = scaleOf(issue.path); return scale === undefined || onlyScales.includes(scale); });
  problems += kept.length;
  for (const issue of kept.slice(0, limit)) console.log(`✗ ${at} ${issue.code} ${issue.path}: ${issue.message.en}`);
  if (kept.length > limit) console.log(`  … ${kept.length - limit} more in ${at}`);
};
for (const loaded of styles) if (onlyStyles === undefined || onlyStyles.includes(loaded.style.id)) report(`registry ${loaded.folder}`, validateStyle(loaded.style, loaded.folder));
const manifest = JSON.parse(readFileSync(`${root}/🔣️.json`, "utf8"));
const entries = await assetPathsFromFiles(root);
const available = new Map<string, readonly string[]>();
for (const entry of entries) {
  available.set(entry.folder, await availableStyles(entry.categoryFolder, entry.folder, root));
}
const scoped = scopeManifest(manifest, available, onlyAssets, onlyStyles);
report("manifest", manifestStylesIssues(scoped.manifest, scoped.available));
let renditions = 0;
let scales = 0;
for (const entry of entries) {
  if (onlyAssets !== undefined && !onlyAssets.includes(entry.folder)) continue;
  const ids = (available.get(entry.folder) ?? []).filter((id) => id !== "realistic" && (onlyStyles === undefined || onlyStyles.includes(id)));
  if (ids.length === 0) continue;
  const asset = JSON.parse(readFileSync(entry.path, "utf8")).asset;
  for (const id of ids) {
    const style = styles.find((loaded: any) => loaded.style.id === id)?.style;
    const document = await readRendition(entry.categoryFolder, entry.folder, id, root);
    renditions++;
    if (style === undefined || document === null) { report(`${entry.folder}/${id}`, [{ code: "style-unknown", path: "", message: { en: "no registry or document" } }]); continue; }
    scales += Object.keys(document.rendition.representations).length;
    report(`${entry.folder}/${id}`, validateRendition(asset, style, document.rendition));
    if (renditions % 50 === 0) console.error(`Validated ${renditions} rendition files`);
  }
}
console.log(`styles ${styles.length}, renditions ${renditions}, scales ${scales}, manifest rows ${scoped.manifest.entries.length}, problems ${problems}, ${((Date.now() - started) / 1000).toFixed(1)} s`);
process.exit(problems ? 1 : 0);

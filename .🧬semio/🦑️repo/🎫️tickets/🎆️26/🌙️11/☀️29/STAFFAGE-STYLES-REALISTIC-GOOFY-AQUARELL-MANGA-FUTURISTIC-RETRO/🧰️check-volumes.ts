/** 🩺️ Checks the styled volumes of every rendition file that has `volumes` with the real validators (`validateRendition`: kernel body validators, swatch, bone, material and the 3D envelope) and counts what each file holds.
 * Run: `repo capacity run --memory=3000 -- <bun> 🧰️check-volumes.ts [--asset a,b] [--style goofy,retro]`; prints one block per file, nothing is written.
 */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { STYLE_IDS } = await load("🧬️schema/🟦️.ts");
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const only = flags.get("asset")?.split(",");
const onlyStyles = flags.get("style")?.split(",");
const root = DEFAULT_CATALOG_ROOT;
const styles = new Map<string, any>((await loadStyles(root)).map((entry: any) => [entry.style.id, entry.style]));
const catalog = await loadCatalogFromFiles(root, undefined, only === undefined ? new Set(["standing-adult", "apple-tree", "domestic-cat", "cafe-chair", "city-car", "street-lamp"]) : new Set(only));
let failed = 0;
for (const loaded of catalog.loaded) {
  if (only !== undefined && !only.includes(loaded.asset.id)) continue;
  for (const id of STYLE_IDS) {
    if (id === "realistic" || (onlyStyles !== undefined && !onlyStyles.includes(id))) continue;
    const document = await readRendition(loaded.categoryFolder, loaded.folder, id, root);
    if (document === null) continue;
    const volumes = (document.rendition as any).volumes;
    if (volumes === undefined) { console.log(`${loaded.asset.id}/${id}: no volumes yet`); continue; }
    const issues = validateRendition(loaded.asset, styles.get(id), document.rendition) as { path: string; code: string; message: { en: string } }[];
    const bodies = Object.entries(volumes).map(([scale, v]: [string, any]) => `1:${scale} ${v.body.length} solids`);
    const mine = issues.filter((i) => i.path.startsWith("volumes"));
    const other = issues.filter((i) => !i.path.startsWith("volumes"));
    console.log(`${loaded.asset.id}/${id}: ${bodies.join(", ")}; volume issues ${mine.length}, other issues ${other.length}`);
    for (const i of [...mine, ...other].slice(0, 12)) console.log(`   ${i.code} ${i.path}: ${i.message.en.slice(0, 200)}`);
    if (mine.length > 0) failed += 1;
  }
}
console.log(failed === 0 ? "volumes: all valid" : `volumes: ${failed} file(s) with issues`);

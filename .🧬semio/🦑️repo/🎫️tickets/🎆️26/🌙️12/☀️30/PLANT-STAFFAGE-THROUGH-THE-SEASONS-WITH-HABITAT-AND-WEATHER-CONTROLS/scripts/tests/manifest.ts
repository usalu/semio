/** The manifest against every asset with the catalog's own validateManifest; each asset is cut to the fields it reads, so the catalog is never held whole. Titles of entry and asset are compared too. */
import { existsSync, readFileSync, readdirSync } from "node:fs";

const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { validateManifest } = await import(`${S}/🔨️modules/🗂️catalog/🟦️.ts`);
const read = (path: string): any => JSON.parse(readFileSync(path, "utf8"));
const root = `${S}/🗂️catalog`;
const manifest = read(`${root}/🔣️.json`);
const keys = ["id", "category", "title", "poses", "clips", "symbols", "exports", "completion", "representations", "dimensions", "elements", "thermal", "styles", "presentation"];
const assets: any[] = [];
const styles = new Map<string, string[]>();
for (const category of manifest.categories) {
  for (const folder of readdirSync(`${root}/${category.folder}`)) {
    const path = `${root}/${category.folder}/${folder}`;
    if (!existsSync(`${path}/🔣️.json`)) continue;
    const document = read(`${path}/🔣️.json`);
    const asset = document.asset ?? document;
    const lean = structuredClone(Object.fromEntries(keys.filter((key) => key in asset).map((key) => [key, asset[key]]))) as any;
    lean.representations = Object.fromEntries(Object.entries(lean.representations).map(([scale, value]: [string, any]) => [scale, { status: value.status, alternatives: value.alternatives }]));
    assets.push(lean);
    styles.set(asset.id, ["realistic", ...(existsSync(`${path}/🎭️styles`) ? readdirSync(`${path}/🎭️styles`) : [])]);
  }
}
const issues = validateManifest(manifest, assets, styles);
const titles = assets.filter((asset) => JSON.stringify(manifest.entries.find((entry: any) => entry.id === asset.id)?.title) !== JSON.stringify(asset.title)).map((asset) => asset.id);
console.log(`${assets.length} assets, ${manifest.entries.length} entries, ${issues.length} manifest issues, ${titles.length} titles differ`);
for (const issue of issues.slice(0, 20)) console.log(issue.code, issue.path, issue.message.en);
console.log(titles.slice(0, 20).join(" "));

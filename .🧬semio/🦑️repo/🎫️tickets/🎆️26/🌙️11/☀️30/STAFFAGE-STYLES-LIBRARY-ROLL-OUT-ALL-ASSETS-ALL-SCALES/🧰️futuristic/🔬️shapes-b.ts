/** 🔬️ Prints the extent of every styled shape of one view in a pose: `bun 🔬️shapes-b.ts <slug> <scale> <view> [pose]`. */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const [slug, scale, view, pose] = process.argv.slice(2);
const style = (await loadStyles(DEFAULT_CATALOG_ROOT)).map((e: any) => e.style).find((e: any) => e.id === "futuristic");
const loaded = (await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug);
const document = await readRendition(loaded.categoryFolder, loaded.folder, "futuristic", DEFAULT_CATALOG_ROOT);
const state = evaluate(loaded.asset, { kind: "pose", pose: pose ?? loaded.asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: Number(scale) } }, { style, rendition: document.rendition });
for (const e of state.shapes[view!]) {
  const b = [Infinity, Infinity, -Infinity, -Infinity];
  for (const r of e.rings) for (const q of r) { b[0] = Math.min(b[0]!, q.x); b[1] = Math.min(b[1]!, q.y); b[2] = Math.max(b[2]!, q.x); b[3] = Math.max(b[3]!, q.y); }
  console.log(e.shape.id.padEnd(22), b.map((n) => n.toFixed(3)).join(" "));
}

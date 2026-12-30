/** 📦️ Prints the realistic parts of a house as boxes in site metres (ahead, up, left), solids of one stem merged, without furniture, inner layers and frames: `bun house-boxes.ts <category/slug> <scale> [filter regex]`. Measuring aid only; nothing is converted.
 * @see ./frames.ts
 */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, path)).href);
const { restBounds } = await load("🔨️modules/🧊️volume/📦️bounds/🟦️.ts");
const [slug, scale, filter] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", slug!, "🔣️.json"), "utf8")).asset;
const groups = new Map<string, any>();
const lists = asset.volumes[scale!];
for (const solid of filter === undefined ? [...(lists.ground ?? []), ...lists.body].filter((s: any) => !/^(furn|partition|door-.*-(leaf|lining)$)|eps|core|inner|lining|-sill|-frame/u.test(s.id)) : lists.body) {
  if (filter !== undefined && !new RegExp(filter, "u").test(solid.id)) continue;
  const b = restBounds(asset, [solid], Number(scale));
  if (b === null) continue;
  const key = `${solid.id.replace(/-?\d+$/u, "")} ${solid.bone} ${solid.material}`;
  const g = groups.get(filter === undefined ? key : `${solid.id} ${solid.bone} ${solid.material}`);
  if (g === undefined) groups.set(filter === undefined ? key : `${solid.id} ${solid.bone} ${solid.material}`, { n: 1, min: [...b.min], max: [...b.max] });
  else { g.n++; for (let i = 0; i < 3; i++) { g.min[i] = Math.min(g.min[i], b.min[i]); g.max[i] = Math.max(g.max[i], b.max[i]); } }
}
for (const [key, g] of groups) console.log(`${key} x${g.n} ${[2, 1, 0].map((i) => `[${g.min[i].toFixed(2)} ${g.max[i].toFixed(2)}]`).join(" ")}`);

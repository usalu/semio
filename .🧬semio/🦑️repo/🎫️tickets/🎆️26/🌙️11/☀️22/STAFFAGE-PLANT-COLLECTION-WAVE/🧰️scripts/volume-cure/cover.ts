/** 🩻 Which member solids of a scale leave the body silhouette, as `volumes-structure-coverage` measures it (raster of a quarter feature): per view every structure solid that lies more than half a feature outside, with the distance and the view point where it is worst. Usage: bun cover.ts <slug>|--file <json> <scale>
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts */
import { readFileSync } from "node:fs";
import { VOLUME_LIMITS, featureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";
import { Mask, VIEWPOINTS, distanceField, referenceOf, type World } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { catalogFile, worldOf } from "./lib.ts";

const args = process.argv.slice(2);
const file = args[0] === "--file" ? (args.shift(), args.shift()!) : catalogFile(args.shift()!);
const d = Number(args[0]);
const asset = JSON.parse(readFileSync(file, "utf8")).asset;
const body = (worldOf(asset, d, "body").worlds as readonly World[]).filter((w) => w.texture !== true);
const parts = new Map((asset.volumes[String(d)].structure as { id: string; part: string }[]).map((s) => [s.id, s.part]));
const members = (worldOf(asset, d, "structure").worlds as readonly World[]).filter((w) => parts.get(w.id) !== "support");
const feature = featureOf(d as never, VOLUME_LIMITS.minFeatureMm);
const cell = feature / 4;
for (const view of VIEWPOINTS) {
  const cut = referenceOf(view, body, undefined, undefined, "mesh").cut;
  const own = members.map((w) => ({ id: w.id, cut: referenceOf(view, [w], undefined, undefined, "mesh").cut }));
  const box = { minX: Infinity, minY: Infinity, maxX: -Infinity, maxY: -Infinity };
  for (const g of [...cut, ...own.flatMap((o) => o.cut)]) for (const r of g) for (const p of r) { box.minX = Math.min(box.minX, p.x); box.maxX = Math.max(box.maxX, p.x); box.minY = Math.min(box.minY, p.y); box.maxY = Math.max(box.maxY, p.y); }
  box.minX -= 4 * cell; box.minY -= 4 * cell; box.maxX += 4 * cell; box.maxY += 4 * cell;
  const a = new Mask(box, cell);
  for (const g of cut) a.fill(g, true);
  a.seal();
  const field = distanceField(a.cells, a.width, a.height);
  const rows: string[] = [];
  for (const o of own) {
    let worst = 0, at = { x: 0, y: 0 };
    for (const g of o.cut) for (const r of g) for (const p of r) {
      const [i, j] = [Math.floor((p.x - box.minX) / cell), Math.floor((p.y - box.minY) / cell)];
      if (i < 0 || j < 0 || i >= a.width || j >= a.height) continue;
      const outside = Math.max(0, (Math.sqrt(field[j * a.width + i]!) - 1) * cell);
      if (outside > worst) { worst = outside; at = p; }
    }
    if (worst > feature / 2) rows.push(`${o.id} ${(worst * 1000).toFixed(1)} mm at (${at.x.toFixed(3)}, ${at.y.toFixed(3)})`);
  }
  console.log(`${asset.id} 1:${d} ${view} (limit ${(feature * 1000).toFixed(1)} mm): ${rows.length === 0 ? "all members inside" : rows.join("; ")}`);
}

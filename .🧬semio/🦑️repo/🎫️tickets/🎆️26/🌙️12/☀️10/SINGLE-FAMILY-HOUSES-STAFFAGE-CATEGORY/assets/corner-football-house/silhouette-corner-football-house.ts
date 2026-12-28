/** 🌓️ Locates the silhouette deviations of the candidate document of this folder: `bun silhouette-corner-football-house.ts <scale> <view> [cell]` prints the thickest places where the drawing covers what the projected body does not and the reverse.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { Mask, distanceField, measureAsset, type Viewpoint } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { featureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const scale = Number(process.argv[2] ?? 50);
const view = (process.argv[3] ?? "elevation") as Viewpoint;
const cell = Number(process.argv[4] ?? 0.02);
const m = measureAsset(asset, scale, asset.presentation.defaultPose, undefined, featureOf(scale)).views[view];
const [drawn, body] = [new Mask(m.box, cell), new Mask(m.box, cell)];
for (const g of [...m.filled, ...m.outlines]) drawn.fill(g);
for (const g of m.reference) body.fill(g, true);
console.log(`1:${scale} ${view} iou ${m.iou.toFixed(4)} hausdorff ${m.hausdorffM.toFixed(4)}`);
for (const [name, a, b] of [["drawn without body", drawn.cells, body.cells], ["body without drawing", body.cells, drawn.cells]] as const) {
  const same = a.map((x, i) => (x && !b[i] ? 0 : 1));
  const field = distanceField(same, drawn.width, drawn.height);
  const worst = [...field.keys()].filter((i) => !same[i]).sort((p, q) => field[q]! - field[p]!);
  const picked: { x: number; y: number; d: number }[] = [];
  for (const i of worst) {
    const p = { x: +(m.box.minX + ((i % drawn.width) + 0.5) * cell).toFixed(2), y: +(m.box.minY + (Math.floor(i / drawn.width) + 0.5) * cell).toFixed(2), d: +(Math.sqrt(field[i]!) * cell).toFixed(3) };
    if (picked.every((q) => Math.hypot(q.x - p.x, q.y - p.y) > 0.6)) picked.push(p);
    if (picked.length === 10) break;
  }
  console.log(name, JSON.stringify(picked));
}

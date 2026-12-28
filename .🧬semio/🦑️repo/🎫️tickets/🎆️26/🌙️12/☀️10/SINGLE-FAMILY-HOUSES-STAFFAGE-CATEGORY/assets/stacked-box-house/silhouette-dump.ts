/** 🌓️ Locates where the silhouette rule sees the body and the drawing of one view of one scale of the candidate disagree: rasters both as the rule does and prints, per 0.5 m tile, the count of cells only the body or only the drawing covers.
 *
 * `bun silhouette-dump.ts <scale> <elevation|front|plan>` */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { featureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { Mask, boundsOf, drawnFor, referenceOf, worldSolids, type Viewpoint } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const scale = Number(process.argv[2] ?? 200);
const view = (process.argv[3] ?? "front") as Viewpoint;
const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } } as never);
const solids = worldSolids(asset, state.bones as never, scale).filter((w) => w.texture !== true);
const drawn = drawnFor(asset, state, view, scale);
const reference = referenceOf(view, solids, undefined, drawn).cut;
const filled = drawn.filter((d) => d.closed && d.filled).map((d) => d.rings);
const b = { minX: Infinity, minY: Infinity, maxX: -Infinity, maxY: -Infinity };
for (const g of [...reference, ...filled]) {
  const [x0, x1, y0, y1] = boundsOf(g);
  b.minX = Math.min(b.minX, x0); b.maxX = Math.max(b.maxX, x1); b.minY = Math.min(b.minY, y0); b.maxY = Math.max(b.maxY, y1);
}
const cell = featureOf(scale) / 4;
const box = { minX: b.minX - 2 * cell, minY: b.minY - 2 * cell, maxX: b.maxX + 2 * cell, maxY: b.maxY + 2 * cell };
const volume = new Mask(box, cell);
for (const g of reference) volume.fill(g, true);
volume.seal();
const area = new Mask(box, cell);
for (const g of filled) area.fill(g);
area.sealRings(filled);
const tiles = new Map<string, [number, number, number, number, number, number]>();
for (let j = 0; j < area.height; j++)
  for (let i = 0; i < area.width; i++) {
    const [v, a] = [volume.cells[j * area.width + i]!, area.cells[j * area.width + i]!];
    if (v === a) continue;
    const key = `${Math.floor((box.minX + i * cell) / 0.5) * 0.5},${Math.floor((box.minY + j * cell) / 0.5) * 0.5}`;
    const [x, y] = [box.minX + i * cell, box.minY + j * cell];
    const t = tiles.get(key) ?? [0, 0, x, y, x, y];
    t[v ? 0 : 1]++;
    [t[2], t[3], t[4], t[5]] = [Math.min(t[2], x), Math.min(t[3], y), Math.max(t[4], x), Math.max(t[5], y)];
    tiles.set(key, t);
  }
console.log("drawn", drawn.length, "filled", filled.length, "unfilled or open", drawn.filter((d) => !(d.closed && d.filled)).length);
for (const [key, [body, drawing, x0, y0, x1, y1]] of [...tiles].sort((p, q) => q[1][0] + q[1][1] - p[1][0] - p[1][1]).slice(0, 40)) console.log(key, "body only", body, "drawing only", drawing, "box", x0.toFixed(2), y0.toFixed(2), x1.toFixed(2), y1.toFixed(2));

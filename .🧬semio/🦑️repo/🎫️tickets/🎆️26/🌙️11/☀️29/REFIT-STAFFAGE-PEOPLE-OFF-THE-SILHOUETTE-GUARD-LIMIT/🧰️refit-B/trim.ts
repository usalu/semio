/** ✂️ Shortens open detail strokes that run out over the edge of the body: trim.ts <id> <scale>:<view>:<stroke id>… takes each stroke as the default pose places it, walks in from both ends to the first point that lies on the projected body solids, steps a further 2 mm (at 1:50, scaled) inwards, and writes the shortened points (in the coordinates the shape is authored in, cut on the same segments) into `sets` of `people/<id>.json`. A hem or sole line then ends on the garment it belongs to; nothing else of the stroke moves. */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { scene } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️silhouette/R4-P/lib.ts";
import { S, readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";

const { project } = await import(join(S, "🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts"));
const [name, ...specs] = process.argv.slice(2) as string[];
const asset = readDoc(name!).doc.asset;
const file = join(import.meta.dir, "people", `${name}.json`);
const recipe = JSON.parse(readFileSync(file, "utf8"));
const r5 = (n: number): number => Math.round(n * 1e5) / 1e5;
for (const spec of specs) {
  const [scale, view, id] = spec.split(":") as [string, string, string];
  const sc = scene(asset, Number(scale), view);
  const placed = (sc.evaluated as any[]).find((s) => s.shape.id === id);
  const local = placed?.shape.points as number[][] | undefined;
  if (placed === undefined || placed.closed || local === undefined || placed.rings[0].length !== local.length) { console.log(`${spec}: not an open stroke of plain points`); continue; }
  const line = placed.rings[0] as { x: number; y: number }[];
  const tris: number[][] = [];
  for (const w of sc.solids as any[]) {
    const q: { x: number; y: number }[] = [];
    for (let i = 0; i < w.positions.length; i += 3) q.push(project(view as never, w.positions[i], w.positions[i + 1], w.positions[i + 2]));
    for (let t = 0; t < w.indices.length; t += 3) { const [a, b, c] = [q[w.indices[t]]!, q[w.indices[t + 1]]!, q[w.indices[t + 2]]!]; tris.push([a.x, a.y, b.x, b.y, c.x, c.y]); }
  }
  const inside = (x: number, y: number): boolean => tris.some(([ax, ay, bx, by, cx, cy]) => { const [d1, d2, d3] = [(x - bx!) * (ay! - by!) - (ax! - bx!) * (y - by!), (x - cx!) * (by! - cy!) - (bx! - cx!) * (y - cy!), (x - ax!) * (cy! - ay!) - (cx! - ax!) * (y - ay!)]; return !((d1 < 0 || d2 < 0 || d3 < 0) && (d1 > 0 || d2 > 0 || d3 > 0)); });
  const lengths = line.slice(1).map((p, i) => Math.hypot(p.x - line[i]!.x, p.y - line[i]!.y));
  const total = lengths.reduce((a, b) => a + b, 0);
  const at = (s: number): { k: number; f: number; x: number; y: number } => { let k = 0; let left = Math.min(Math.max(s, 0), total); while (k < lengths.length - 1 && left > lengths[k]!) left -= lengths[k++]!; const f = lengths[k]! === 0 ? 0 : left / lengths[k]!; return { k, f, x: line[k]!.x + (line[k + 1]!.x - line[k]!.x) * f, y: line[k]!.y + (line[k + 1]!.y - line[k]!.y) * f }; };
  const step = sc.cell / 4;
  const back = (0.002 * Number(scale)) / 50;
  let [from, to] = [0, total];
  while (from < total && !inside(at(from).x, at(from).y)) from += step;
  while (to > from && !inside(at(to).x, at(to).y)) to -= step;
  if (!(to - from > 4 * back)) { console.log(`${spec}: the stroke lies on no body solid, not trimmed`); continue; }
  if (from === 0 && to === total) { console.log(`${spec}: both ends lie on the body, unchanged`); continue; }
  if (from > 0) from += back;
  if (to < total) to -= back;
  const [a, b] = [at(from), at(to)];
  const cut = (e: { k: number; f: number }): number[] => local[e.k]!.map((c, i) => r5(c + (local[e.k + 1]![i]! - c) * e.f));
  const points = [cut(a), ...local.slice(a.k + 1, b.k + 1), cut(b)];
  const list = ((recipe.sets ??= {})[scale] ??= []) as [string, string, any][];
  const next = list.filter(([v, n]) => !(v === view && n === id));
  next.push([view, id, { points }]);
  recipe.sets[scale] = next;
  console.log(`${spec}: ${(from * 1000).toFixed(1)} mm off its start, ${((total - to) * 1000).toFixed(1)} mm off its end, ${local.length} → ${points.length} points`);
}
writeFileSync(file, JSON.stringify(recipe, null, recipe.shapes === undefined ? 2 : undefined) + "\n");

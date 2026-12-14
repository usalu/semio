/** 📍 Names what lies at the places where the body of one scale and its own drawing disagree by more than two smallest features: the far outline cells of each view are gathered into clusters, and for each cluster its centre in view coordinates, its size, the drawn shapes with a corner and the body solids with a vertex within reach of it are listed, and for five cells of it that only one of the two fills, the drawn shapes and the body solids that cover the cell. Usage: bun spot.ts <slug>|--file <json> <scale> [reach in metres, default 0.1] [--dump: each place as text, # both, B body only, d drawing only, : a pocket both fill, b and D a pocket one fills]
 * @see ./sil.ts */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { VOLUME_LIMITS, featureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";
import { Mask, VIEWPOINTS, agreedPockets, boundaryOf, distanceField, drawnFor, referenceOf, worldSolids, type Group, type World } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const args = process.argv.slice(2);
const file = args[0] === "--file" ? (args.shift(), args.shift()!) : `${import.meta.dir}/../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/${args.shift()}/🔣️.json`;
const d = Number(args[0]);
const reach = Number(args[1] !== undefined && !args[1].startsWith("--") ? args[1] : 0.1);
const asset = JSON.parse(readFileSync(file, "utf8")).asset;
const sc = evaluate(asset as never, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: d } } as never);
const coarse = (worldSolids(asset as never, sc.bones as never, d, "body") as readonly World[]).filter((w) => w.texture !== true);
const feature = featureOf(d as never, VOLUME_LIMITS.minFeatureMm);
const cell = feature / 4;
const AXES: Record<string, [number, number]> = { elevation: [0, 1], front: [2, 1], plan: [0, 2] };
type Item = { shape: { id: string; role: string; filled?: boolean; kind: string; bone: string }; rings: Group; closed: boolean };
for (const view of VIEWPOINTS) {
  const items = sc.shapes[view as never] as readonly Item[];
  const ga = referenceOf(view, coarse, undefined, drawnFor(asset as never, sc as never, view, d)).cut;
  const gb = items.filter((i) => i.closed && i.shape.filled !== false && ["body", "detail", "glazing"].includes(i.shape.role)).map((i) => i.rings);
  const frame = { minX: Infinity, minY: Infinity, maxX: -Infinity, maxY: -Infinity };
  for (const g of [...ga, ...gb]) for (const r of g) for (const p of r) { frame.minX = Math.min(frame.minX, p.x); frame.maxX = Math.max(frame.maxX, p.x); frame.minY = Math.min(frame.minY, p.y); frame.maxY = Math.max(frame.maxY, p.y); }
  const m = Math.ceil((4 * feature) / cell) * cell;
  const box = { minX: frame.minX - m, minY: frame.minY - m, maxX: frame.maxX + m, maxY: frame.maxY + m };
  const [a, b] = [new Mask(box, cell), new Mask(box, cell)];
  for (const g of ga) a.fill(g, true);
  for (const g of gb) b.fill(g, true);
  a.seal(); b.seal();
  const [w, h] = [a.width, a.height];
  const [fa, fb] = agreedPockets(a.cells, b.cells, w, h, (4 * feature / cell) ** 2);
  const [ba, bb] = [boundaryOf(fa, w, h), boundaryOf(fb, w, h)];
  const [da, db] = [distanceField(ba, w, h), distanceField(bb, w, h)];
  const lim2 = ((2 * feature) / cell) ** 2;
  const far: { x: number; y: number; who: string; mm: number }[] = [];
  for (let k = 0; k < w * h; k++) {
    const at = { x: box.minX + ((k % w) + 0.5) * cell, y: box.minY + (Math.floor(k / w) + 0.5) * cell };
    if (ba[k] && db[k]! > lim2) far.push({ ...at, who: "body", mm: Math.sqrt(db[k]!) * cell * 1000 });
    if (bb[k] && da[k]! > lim2) far.push({ ...at, who: "drawing", mm: Math.sqrt(da[k]!) * cell * 1000 });
  }
  const clusters: (typeof far)[] = [];
  for (const p of far) { const hit = clusters.find((c) => c.some((q) => Math.hypot(q.x - p.x, q.y - p.y) < 0.3)); if (hit) hit.push(p); else clusters.push([p]); }
  console.log(`${asset.id} 1:${d} ${view}: ${far.length} far outline cells in ${clusters.length} places`);
  const [ax, ay] = AXES[view]!;
  for (const c of clusters) {
    const [x0, x1, y0, y1] = [Math.min(...c.map((p) => p.x)), Math.max(...c.map((p) => p.x)), Math.min(...c.map((p) => p.y)), Math.max(...c.map((p) => p.y))];
    const inside = (x: number, y: number): boolean => x > x0 - reach && x < x1 + reach && y > y0 - reach && y < y1 + reach;
    const shapes = items.filter((i) => i.rings.some((r) => r.some((p) => inside(p.x, p.y)))).map((i) => `${i.shape.id}(${i.shape.kind},${i.shape.role}${i.shape.filled === false ? ",open" : ""},${i.shape.bone})`);
    const solids = coarse.filter((s) => { for (let i = 0; i < s.positions.length; i += 3) if (inside(s.positions[i + ax]!, s.positions[i + ay]!)) return true; return false; }).map((s) => s.id);
    if (args.includes("--dump")) {
      const step = Math.max(1, Math.ceil((x1 - x0 + 2 * reach) / cell / 150));
      for (let y = y1 + reach; y >= y0 - reach; y -= step * cell) {
        let row = "";
        for (let x = x0 - reach; x <= x1 + reach; x += step * cell) {
          const k = Math.floor((y - box.minY) / cell) * w + Math.floor((x - box.minX) / cell);
          row += a.cells[k] && b.cells[k] ? "#" : a.cells[k] ? "B" : b.cells[k] ? "d" : fa[k] && fb[k] ? ":" : fa[k] ? "b" : fb[k] ? "D" : ".";
        }
        console.log(row);
      }
    }
    const holds = (rings: Group, x: number, y: number): boolean => { let odd = false; for (const r of rings) for (let i = 0, j = r.length - 1; i < r.length; j = i++) if (r[i]!.y > y !== r[j]!.y > y && x < ((r[j]!.x - r[i]!.x) * (y - r[i]!.y)) / (r[j]!.y - r[i]!.y) + r[i]!.x) odd = !odd; return odd; };
    const over = (s: World, x: number, y: number): boolean => { const q = (i: number): { x: number; y: number } => ({ x: s.positions[i * 3 + ax]!, y: s.positions[i * 3 + ay]! }); for (let t = 0; t < s.indices.length; t += 3) if (holds([[q(s.indices[t]!), q(s.indices[t + 1]!), q(s.indices[t + 2]!)]], x, y)) return true; return false; };
    const lone: { x: number; y: number }[] = [];
    for (let y = y0; y <= y1 && lone.length < 400; y += cell) for (let x = x0; x <= x1 && lone.length < 400; x += cell) { const k = Math.floor((y - box.minY) / cell) * w + Math.floor((x - box.minX) / cell); if (a.cells[k] !== b.cells[k]) lone.push({ x, y }); }
    const picks = [0.1, 0.3, 0.5, 0.7, 0.9].map((f) => lone[Math.floor(f * lone.length)]).filter((p) => p !== undefined);
    for (const p of picks) console.log(`    at ${p!.x.toFixed(3)} ${p!.y.toFixed(3)}: drawn by ${items.filter((i) => i.closed && i.shape.filled !== false && holds(i.rings, p!.x, p!.y)).map((i) => i.shape.id).join(" ") || "-"} | body ${coarse.filter((s) => over(s, p!.x, p!.y)).map((s) => s.id).join(" ") || "-"}`);
    console.log(`  x ${x0.toFixed(3)}..${x1.toFixed(3)} y ${y0.toFixed(3)}..${y1.toFixed(3)}: body ${c.filter((p) => p.who === "body").length} drawing ${c.filter((p) => p.who === "drawing").length} cells, worst ${Math.max(...c.map((p) => p.mm)).toFixed(0)} mm | shapes ${shapes.join(" ")} | solids ${solids.join(" ")}`);
  }
}

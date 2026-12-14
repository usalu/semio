/** 🪡 Closes the openings a coarse crown shows where the next finer scale is closed, in the body and in the drawing alike: in each named view the places inside the drawing of the coarse scale that no filled shape covers and that the finer drawing fills are found (pockets cut off from the paper around the tree, a quarter feature per cell); every foliage mass whose outline borders such a place gets one more corner at the deepest point of the place, at the depth of its own centre, and is faceted anew as the convex hull of its corners, so the lobes around the opening widen until they meet. The crown outlines of the scale are stated as `body` shapes over their masses again, for `flatten.ts` to write out. A coarser scale then shows nothing the finer one hides. Usage: bun close.ts <slug> --scale <d> --fine <d> --views elevation[,front,plan] --out <json> [--in <json>] [--rounds <n, default 6>] [--png <folder>: nothing; use draw.ts]
 * @see ./flatten.ts
 * @see ./typify.ts */
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { VOLUME_LIMITS, featureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";
import { Mask, project, type Viewpoint, type World } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { polyhedronFault } from "../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { catalogFile, hull, pointsOf, r5, read, softIdsOf, toLocal, worldOf, write, type Json, type V3 } from "./lib.ts";

const args = process.argv.slice(2);
const flag = (name: string): string | undefined => (args.includes(name) ? args[args.indexOf(name) + 1] : undefined);
const slug = args[0]!;
const { doc, indent } = read(flag("--in") ?? catalogFile(slug));
const asset = doc.asset as Json;
const [d, fineD, rounds] = [Number(flag("--scale")), Number(flag("--fine")), Number(flag("--rounds") ?? 6)];
const views = flag("--views")!.split(",") as Viewpoint[];
const feature = featureOf(d as never, VOLUME_LIMITS.minFeatureMm);
const cell = feature / 4;
const DEPTH = { elevation: 2, front: 0, plan: 1 } as const;
const PAPER = { elevation: [0, 1], front: [2, 1], plan: [0, 2] } as const;
const soft = softIdsOf(asset, d);
const body = asset.volumes[String(d)].body as Json[];
const geometry = asset.representations[String(d)].geometry as Record<string, Json[]>;
let restated = 0;
for (const shapes of Object.values(geometry))
  shapes.forEach((s, at) => {
    if (!String(s.id).startsWith("crown-") || s.kind !== "path") return;
    const of = body.filter((b) => soft.has(b.id) && b.bone === s.bone && b.material === s.material).map((b) => b.id as string);
    if (of.length === 0) throw new Error(`no masses for ${s.id}`);
    const { d: _d, kind: _kind, ...rest } = s;
    shapes[at] = { kind: "body", ...rest, of };
    restated++;
  });
type Item = { shape: { id: string; filled?: boolean }; rings: { x: number; y: number }[][]; closed: boolean };
const drawing = (scale: number, view: Viewpoint): Item[] => (evaluate(asset as never, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } } as never).shapes[view] as readonly Item[]).filter((i) => i.closed && i.shape.filled !== false);
const fine = Object.fromEntries(views.map((view) => [view, drawing(fineD, view)])) as Record<Viewpoint, Item[]>;
const widened = new Map<string, number>();
const places: string[] = [];
let left = 0;
for (let round = 0; round <= rounds; round++) {
  left = 0;
  let grown = 0;
  for (const view of views) {
    const coarse = drawing(d, view);
    const box = { minX: Infinity, minY: Infinity, maxX: -Infinity, maxY: -Infinity };
    for (const i of [...coarse, ...fine[view]]) for (const r of i.rings) for (const p of r) { box.minX = Math.min(box.minX, p.x); box.maxX = Math.max(box.maxX, p.x); box.minY = Math.min(box.minY, p.y); box.maxY = Math.max(box.maxY, p.y); }
    const frame = { minX: box.minX - 4 * cell, minY: box.minY - 4 * cell, maxX: box.maxX + 4 * cell, maxY: box.maxY + 4 * cell };
    const [a, b] = [new Mask(frame, cell), new Mask(frame, cell)];
    for (const i of coarse) a.fill(i.rings as never, true);
    for (const i of fine[view]) b.fill(i.rings as never, true);
    const [w, h] = [a.width, a.height];
    const outside = new Uint8Array(w * h);
    const stack: number[] = [];
    const push = (k: number): void => { if (!a.cells[k] && !outside[k]) { outside[k] = 1; stack.push(k); } };
    for (let i = 0; i < w; i++) { push(i); push((h - 1) * w + i); }
    for (let j = 0; j < h; j++) { push(j * w); push(j * w + w - 1); }
    while (stack.length > 0) { const k = stack.pop()!; const [i, j] = [k % w, Math.floor(k / w)]; if (i > 0) push(k - 1); if (i < w - 1) push(k + 1); if (j > 0) push(k - w); if (j < h - 1) push(k + w); }
    const open = new Uint8Array(w * h);
    for (let k = 0; k < w * h; k++) if (!a.cells[k] && !outside[k] && b.cells[k]) open[k] = 1;
    const seen = new Uint8Array(w * h);
    const { worlds, frames } = worldOf(asset, d);
    const masses = (worlds as readonly World[]).filter((x) => soft.has(x.id));
    for (let start = 0; start < w * h; start++) {
      if (!open[start] || seen[start]) continue;
      const cells: number[] = [];
      const todo = [start]; seen[start] = 1;
      while (todo.length > 0) { const k = todo.pop()!; cells.push(k); const [i, j] = [k % w, Math.floor(k / w)]; for (const q of [i > 0 ? k - 1 : -1, i < w - 1 ? k + 1 : -1, j > 0 ? k - w : -1, j < h - 1 ? k + w : -1]) if (q >= 0 && open[q] && !seen[q]) { seen[q] = 1; todo.push(q); } }
      const inner = (k: number): number => { let n = 0; for (let r = 1; r < 40; r++) { const [i, j] = [k % w, Math.floor(k / w)]; if (i - r < 0 || i + r >= w || j - r < 0 || j + r >= h || !open[k - r] || !open[k + r] || !open[k - r * w] || !open[k + r * w]) break; n = r; } return n; };
      const deep = cells.map((k) => ({ k, n: inner(k) })).sort((x, y) => y.n - x.n)[0]!;
      if (deep.n < 1) continue;
      left += cells.length;
      if (round === rounds) continue;
      const at = { x: frame.minX + ((deep.k % w) + 0.5) * cell, y: frame.minY + (Math.floor(deep.k / w) + 0.5) * cell };
      const mark = new Uint8Array(w * h);
      for (const k of cells) for (const q of [k, k - 1, k + 1, k - w, k + w, k - w - 1, k - w + 1, k + w - 1, k + w + 1]) mark[q] = 1;
      const names: string[] = [];
      for (const mass of masses) {
        const points = pointsOf(mass);
        const flat = points.map((p) => project(view, p[0], p[1], p[2]));
        const sorted = [...flat].sort((p, q) => p.x - q.x || p.y - q.y);
        const turn = (o: typeof at, p: typeof at, q: typeof at): number => (p.x - o.x) * (q.y - o.y) - (p.y - o.y) * (q.x - o.x);
        const half = (list: typeof flat): typeof flat => { const out: typeof flat = []; for (const p of list) { while (out.length >= 2 && turn(out[out.length - 2]!, out[out.length - 1]!, p) <= 0) out.pop(); out.push(p); } out.pop(); return out; };
        const ring = [...half(sorted), ...half([...sorted].reverse())];
        const m = new Mask(frame, cell); m.fill([ring] as never, true);
        if (!m.cells.some((v, k) => v && mark[k])) continue;
        const centre = [0, 1, 2].map((k) => points.reduce((s, p) => s + p[k]!, 0) / points.length) as V3;
        const corner = [0, 0, 0] as V3;
        corner[PAPER[view][0]] = at.x; corner[PAPER[view][1]] = at.y; corner[DEPTH[view]] = centre[DEPTH[view]];
        const way = Math.min(...flat.map((p) => Math.hypot(p.x - at.x, p.y - at.y)));
        const all = [...points, corner];
        const faces = hull(all, 1e-7);
        const used = [...new Set(faces.flat())].sort((p, q) => p - q);
        const solid = body.find((s) => s.id === mass.id)!;
        solid.vertices = used.map((k) => toLocal(frames[mass.bone!]!, all[k]!).map(r5));
        solid.triangles = faces.map((f) => f.map((k) => used.indexOf(k)));
        delete solid.transform;
        if (polyhedronFault(solid.vertices, solid.triangles) !== null) throw new Error(`${mass.id} is no valid polyhedron after widening`);
        widened.set(mass.id, Math.max(widened.get(mass.id) ?? 0, way));
        names.push(mass.id);
        grown++;
      }
      places.push(`round ${round} ${view} (${at.x.toFixed(2)}, ${at.y.toFixed(2)}) ${(cells.length * cell * cell).toFixed(3)} m2: ${names.join(", ")}`);
    }
  }
  if (grown === 0) break;
}
for (const line of places) console.log(`${slug} 1:${d} ${line}`);
const far = Math.max(0, ...widened.values());
const mm = (far * 1000).toFixed(0);
console.log(`${slug} 1:${d}: ${restated} crown outlines stated over their masses, ${widened.size} masses widened by at most ${mm} mm (${[...widened.keys()].join(", ")}), ${(left * cell * cell).toFixed(3)} m2 still open where 1:${fineD} is closed`);
if (left > 0) throw new Error(`still open after ${rounds} rounds`);
if (widened.size > 0) {
  const seenIn = views.join(", ");
  asset.volumes[String(d)].decisions.push({
    en: `Crown at 1:${d}, closed where 1:${fineD} is closed: in the ${seenIn} the typified masses left openings inside the crown through which the limbs showed, places that the crown of 1:${fineD} covers. The ${widened.size} masses around them (${[...widened.keys()].join(", ")}) each got one more corner in the opening, at most ${mm} mm beyond their old outline, and are the convex hull of their corners again, so the lobes meet and the coarser scale shows nothing that the finer one hides; the drawing is the projection of these masses.`,
    de: `Krone in 1:${d}, geschlossen, wo 1:${fineD} geschlossen ist: in ${seenIn === "elevation" ? "der Ansicht" : `den Ansichten ${seenIn}`} ließen die typisierten Massen Öffnungen in der Krone, durch die die Äste zu sehen waren, Stellen, die die Krone von 1:${fineD} deckt. Die ${widened.size} Massen um sie (${[...widened.keys()].join(", ")}) erhielten je eine weitere Ecke in der Öffnung, höchstens ${mm} mm über ihrem alten Umriss, und sind wieder die konvexe Hülle ihrer Ecken; so treffen sich die Lappen, und der gröbere Maßstab zeigt nichts, was der feinere verbirgt; die Zeichnung ist die Projektion dieser Massen.`,
  });
}
write(flag("--out")!, doc, indent);

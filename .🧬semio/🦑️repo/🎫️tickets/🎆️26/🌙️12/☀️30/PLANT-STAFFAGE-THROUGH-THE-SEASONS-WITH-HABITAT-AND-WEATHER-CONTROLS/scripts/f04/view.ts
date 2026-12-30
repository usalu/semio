/** 👁️ Fast stage sketch of a season file (about a second, no queue): `node view.ts <asset> <season.json> <scale> <out.svg> <stage> [progress 0..1] [elevation,front,plan] [zoom x0,y0,x1,y1 in metres of the first view]`. Draws every solid of the asset and of the parts the stage shows as the hull of its projected points (axes as strokes of true thickness), with shares, sizes and colours of the stage at the progress, depth-sorted. No hidden lines, no styles: the season preview stays the proof.
 * @see ../kit/🟦️.ts — the kit */
import { readFileSync, writeFileSync } from "node:fs";
import type { Look, Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, cross, dot, mul, readPlant, rnd, sub, turn, unit, world, type Scale, type Vec } from "../kit/🟦️.ts";

const [id, file, scaleText, out, stageId, progressText, viewText, zoomText] = process.argv.slice(2);
const scale = Number(scaleText) as Scale;
const t = Number(progressText ?? 0.5);
const plant = readPlant(id!);
const season = (JSON.parse(readFileSync(file!, "utf8")) as { season: Season }).season;
const stage = season.stages.find((s) => s.stage === stageId) ?? season.stages[0]!;
const hex = new Map<string, string>([...Object.entries(season.colours), ...season.materials.map((m) => [m.id, (m as { colour?: string }).colour ?? "#888888"] as [string, string])]);
const rgb = (h: string): number[] => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
const colourOf = (material: string): string => hex.get(material) ?? (/leaf/.test(material) ? "#5f8a45" : /bark|wood/.test(material) ? "#8a857c" : "#888888");
const at = (c: number | readonly number[]): number => { if (typeof c === "number") return c; const x = t * (c.length - 1); const i = Math.min(c.length - 2, Math.floor(x)); return c[i]! + (c[i + 1]! - c[i]!) * (x - i); };
const dress = (look: Look, own: string): string => {
  if (look.material === undefined) return colourOf(own);
  if (typeof look.material === "string") return colourOf(look.material);
  const [a, b] = [rgb(colourOf(look.material[0]!)), rgb(colourOf(look.material[1]!))];
  return `#${a.map((v, i) => Math.round(v + (b[i]! - v) * t).toString(16).padStart(2, "0")).join("")}`;
};
const spin = (q: readonly number[], v: Vec): Vec => { const u: Vec = [q[0]!, q[1]!, q[2]!]; const c = mul(cross(u, v), 2); return add(add(v, mul(c, q[3]!)), cross(u, c)); };
type Any = Record<string, any>;
const sphere: Vec[] = []; for (let i = 0; i < 6; i++) for (let j = 0; j < 12; j++) { const a = ((i + 0.5) / 6) * Math.PI, b = (j / 12) * 2 * Math.PI; sphere.push([Math.cos(a), Math.sin(a) * Math.cos(b), Math.sin(a) * Math.sin(b)]); }
function own(solid: Any): { points: Vec[]; axis?: { path: Vec[]; radii: number[] } } {
  switch (solid.kind) {
    case "loft": return { points: [], axis: { path: solid.sections.map((s: Any) => s.at), radii: solid.sections.map((s: Any) => Math.max(s.rx, s.ry)) } };
    case "capsule": return { points: [], axis: { path: [solid.p0, solid.p1], radii: [solid.r0, solid.r1] } };
    case "polyhedron": return { points: solid.vertices };
    case "ellipsoid": return { points: sphere.map((p) => [p[0] * solid.radii[0], p[1] * solid.radii[1], p[2] * solid.radii[2]] as Vec) };
    case "box": return { points: [-1, 1].flatMap((a) => [-1, 1].flatMap((b) => [-1, 1].map((c) => [(a * solid.size[0]) / 2, (b * solid.size[1]) / 2, (c * solid.size[2]) / 2] as Vec))) };
    case "extrude": return { points: [solid.from, solid.to].flatMap((d: number) => solid.profile.map(([a, b]: number[]) => (solid.plane === "xy" ? [a, b, d] : solid.plane === "yz" ? [d, a, b] : [b, d, a]) as Vec)) };
    case "revolve": { const axis = unit(solid.axis); const side = unit(cross(axis, Math.abs(axis[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0])); return { points: solid.profile.flatMap(([a, r]: number[]) => [0, 1, 2, 3, 4, 5, 6, 7].map((k) => add(add(solid.origin, mul(axis, a)), mul(turn(side, axis, (k * Math.PI) / 4), r)))) }; }
    default: return { points: [] };
  }
}
const names = (viewText ?? "elevation,front,plan").split(",");
const projections: Record<string, (p: Vec) => [number, number, number]> = { elevation: (p) => [p[0], -p[1], p[2]], front: (p) => [p[2], -p[1], -p[0]], plan: (p) => [p[0], -p[2], p[1]] };
const dims = plant.asset.dimensions as Any;
const half = Math.max(dims.widthM, dims.depthM) * 0.6;
const height = dims.heightM + 1;
const k = 70;
function hull(points: [number, number][]): [number, number][] {
  const p = [...points].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const turnOf = (o: number[], a: number[], b: number[]): number => (a[0]! - o[0]!) * (b[1]! - o[1]!) - (a[1]! - o[1]!) * (b[0]! - o[0]!);
  const lower: [number, number][] = []; for (const q of p) { while (lower.length >= 2 && turnOf(lower[lower.length - 2]!, lower[lower.length - 1]!, q) <= 0) lower.pop(); lower.push(q); }
  const upper: [number, number][] = []; for (const q of p.reverse()) { while (upper.length >= 2 && turnOf(upper[upper.length - 2]!, upper[upper.length - 1]!, q) <= 0) upper.pop(); upper.push(q); }
  return [...lower.slice(0, -1), ...upper.slice(0, -1)];
}
const marks: { depth: number; text: string }[] = [];
let shown = 0;
function draw(solid: Any, look: Look, pivot: "centre" | "base", key: string): void {
  if (rnd(`${key}/${solid.id}`) >= at(look.share)) return;
  shown++;
  const frame = plant.frames[solid.bone]!;
  const size = at(look.size);
  const fill = dress(look, solid.material);
  const geometry = own(solid);
  const tr = solid.transform ?? {};
  const s = tr.scale ?? [1, 1, 1];
  const place = (p: Vec): Vec => { const q: Vec = [p[0] * s[0], p[1] * s[1], p[2] * s[2]]; return add(tr.rotation ? spin(tr.rotation, q) : q, tr.translation ?? [0, 0, 0]); };
  const copies: ((p: Vec) => Vec)[] = [(p) => p];
  if (solid.repeat) { const r = solid.repeat; for (let i = 1; i < r.count; i++) copies.push((p) => add(add(r.origin ?? [0, 0, 0], turn(sub(p, r.origin ?? [0, 0, 0]), unit(r.rotationAxis ?? [0, 1, 0]), (r.rotationRad ?? 0) * i)), mul(r.translation ?? [0, 0, 0], i))); }
  const base = geometry.axis ? geometry.axis.path.map(place) : geometry.points.map(place);
  if (base.length === 0) return;
  const pivotPoint = pivot === "base" ? base[0]! : mul(base.reduce((a, b) => add(a, b), [0, 0, 0] as Vec), 1 / base.length);
  const sized = (p: Vec): Vec => add(pivotPoint, mul(sub(p, pivotPoint), size));
  names.forEach((name, column) => {
    const project = projections[name]!;
    const to = (p: Vec): [number, number, number] => { const [x, y, d] = project(world(frame, p)); return [(x + half + column * 2 * half) * k, (y + (name === "plan" ? height / 2 : height)) * k, d]; };
    for (const copy of copies) {
      const pts = base.map((p) => to(copy(sized(p))));
      const depth = pts.reduce((a, p) => a + p[2], 0) / pts.length;
      if (geometry.axis) { const radii = geometry.axis.radii.map((r) => r * size * Math.max(...s)); marks.push({ depth, text: pts.slice(1).map((p, i) => `<path d="M${pts[i]![0].toFixed(1)},${pts[i]![1].toFixed(1)}L${p[0].toFixed(1)},${p[1].toFixed(1)}" stroke="${fill}" stroke-width="${Math.max(0.35, (radii[i]! + radii[i + 1]!) * k).toFixed(2)}" stroke-linecap="round" fill="none"/>`).join("") }); }
      else { const h = hull(pts.map((p) => [p[0], p[1]])); marks.push({ depth, text: `<path d="M${h.map((p) => `${p[0].toFixed(1)},${p[1].toFixed(1)}`).join("L")}Z" fill="${fill}" stroke="#00000030" stroke-width="0.4"/>` }); }
    }
  });
}
const volume = (plant.asset.volumes as Any)[`${scale}`];
const full: Look = { share: 1, size: 1 };
for (const solid of volume.body as Any[]) {
  const tissue = season.tissues.find((x) => x.materials.includes(solid.material) && (x.ids === undefined || x.ids.some((prefix) => (prefix.endsWith("$") ? solid.id === prefix.slice(0, -1) : solid.id.startsWith(prefix)))));
  draw(solid, tissue ? (stage.tissues[tissue.id] ?? full) : full, tissue?.pivot ?? "centre", tissue?.id ?? "asset");
}
for (const part of season.parts) { const look = stage.parts[part.id]; if (look) for (const solid of part.scales[`${scale}`].body as Any[]) draw(solid, look, part.pivot, part.id); }
marks.sort((a, b) => a.depth - b.depth);
let [x0, y0, w, h] = [0, 0, names.length * 2 * half * k, (height + 0.5) * k];
if (zoomText) { const z = zoomText.split(",").map(Number); x0 = (z[0]! + half) * k; y0 = (height - z[3]!) * k; w = (z[2]! - z[0]!) * k; h = (z[3]! - z[1]!) * k; }
const side = Math.max(w, h);
writeFileSync(out!, `<svg xmlns="http://www.w3.org/2000/svg" width="${side}" height="${side}" viewBox="${x0 + (w - side) / 2} ${y0 + (h - side) / 2} ${side} ${side}"><rect x="${x0 + (w - side) / 2}" y="${y0 + (h - side) / 2}" width="${side}" height="${side}" fill="#f5f2e4"/>${marks.map((m) => m.text).join("")}</svg>`);
console.log(out, shown, "solids", stage.stage, t);

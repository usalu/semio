/** 👁️ Fast look at one stage of a season file, all solids as flat shaded outlines: `node look.ts <asset> <season.json> <scale> <stage:progress,…> <elevation|front|plan|axo,…> <out.svg> [snow|drought|frost] [zoom x,y,halfwidth]` lays the stages out as columns and the views as rows.
 * A painter's sketch (hulls of polyhedra and ellipsoids, strokes for axes, leaf sheets by their outline, repeats expanded), sorted by depth; shares drop solids by a hash of their id. No substitute for the season preview, which is the truth.
 * @see ../kit/🟦️.ts — the kit */
import { readFileSync, writeFileSync } from "node:fs";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, cross, dot, mul, readPlant, rnd, sub, turn, unit, world, type Frame, type Scale, type Vec } from "../kit/🟦️.ts";

const [id, file, scaleText, stagesText, viewsText = "elevation", out, weather = "", zoomText = ""] = process.argv.slice(2);
const scale = Number(scaleText) as Scale;
const plant = readPlant(id!, id === "london-plane-pollarded" ? { wood: ["plane-bark", "plane-bark-scarred"] } : {});
const season = (JSON.parse(readFileSync(file!, "utf8")) as { season: Season }).season;
let t = 0;
let viewText = "elevation";
const hex = new Map<string, string>([...Object.entries(season.colours), ...season.materials.map((m) => [m.id, m.colour ?? "#888888"] as [string, string])]);
const rgb = (h: string): number[] => [0, 1, 2].map((i) => parseInt(h.slice(1 + 2 * i, 3 + 2 * i), 16));
const blend = (a: number[], b: number[], k: number): number[] => a.map((x, i) => x + (b[i]! - x) * k);
const at = (c: number | readonly [number, number]): number => (typeof c === "number" ? c : c[0] + (c[1] - c[0]) * t);
const colourOf = (own: string, material?: string | readonly [string, string]): number[] => material === undefined ? rgb(hex.get(own) ?? "#888888") : typeof material === "string" ? rgb(hex.get(material) ?? "#ff00ff") : blend(rgb(hex.get(material[0]) ?? "#ff00ff"), rgb(hex.get(material[1]) ?? "#ff00ff"), t);
const spin = (q: readonly number[], v: Vec): Vec => { const u: Vec = [q[0]!, q[1]!, q[2]!]; const c = mul(cross(u, v), 2); return add(add(v, mul(c, q[3]!)), cross(u, c)); };
const project = (p: Vec): [number, number, number] => viewText === "front" ? [p[2], p[1], -p[0]] : viewText === "plan" ? [p[0], p[2], p[1]] : viewText === "axo" ? [(p[0] - p[2]) * 0.7071, p[1] * 0.8165 + (p[0] + p[2]) * 0.4082, -(p[0] + p[2]) * 0.57 + p[1] * 0.57] : [p[0], p[1], p[2]];
const light = unit([0.4, 0.8, 0.45]);
type Mark = { depth: number; text: string };
let marks: Mark[] = [];
const hull = (pts: [number, number][]): [number, number][] => {
  const s = [...pts].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const turnOf = (o: number[], a: number[], b: number[]) => (a[0]! - o[0]!) * (b[1]! - o[1]!) - (a[1]! - o[1]!) * (b[0]! - o[0]!);
  const half = (list: [number, number][]) => { const h: [number, number][] = []; for (const p of list) { while (h.length >= 2 && turnOf(h[h.length - 2]!, h[h.length - 1]!, p) <= 0) h.pop(); h.push(p); } h.pop(); return h; };
  return [...half(s), ...half(s.reverse())];
};
const K = 100;
const slim = (v: Vec[]): { p: Vec; r: number }[] | undefined => {
  const span = [0, 1, 2].map((i) => Math.max(...v.map((p) => p[i]!)) - Math.min(...v.map((p) => p[i]!)));
  const k = span.indexOf(Math.max(...span));
  const lo = Math.min(...v.map((p) => p[k]!));
  const centres: { p: Vec; r: number }[] = [];
  for (let i = 0; i < 8; i++) {
    const slice = v.filter((p) => p[k]! >= lo + (span[k]! * i) / 8 - 1e-6 && p[k]! <= lo + (span[k]! * (i + 1)) / 8 + 1e-6);
    if (slice.length < 3) continue;
    const c = mul(slice.reduce((a, p) => add(a, p), [0, 0, 0] as Vec), 1 / slice.length);
    const spread = [0, 1, 2].filter((j) => j !== k).map((j) => Math.max(...slice.map((p) => p[j]!)) - Math.min(...slice.map((p) => p[j]!)));
    centres.push({ p: c, r: Math.min(...spread) / 2 });
  }
  return centres.length >= 3 && span[k]! > 14 * Math.max(...centres.map((c) => c.r)) ? centres : undefined;
};
const css = (c: number[], k = 1): string => `rgb(${c.map((x) => Math.round(Math.max(0, Math.min(255, x * k)))).join(",")})`;
function draw(solid: VolumeSolid, share: number, size: number, fill: number[], faces = false): void {
  if (rnd(`share/${solid.id}`) >= share) return;
  const frame: Frame = plant.frames[solid.bone]!;
  const tr = solid.transform;
  const s = tr?.scale ?? [1, 1, 1];
  const own = (p: Vec): Vec => { const q: Vec = [p[0] * s[0]! * size, p[1] * s[1]! * size, p[2] * s[2]! * size]; return add(tr?.rotation ? spin(tr.rotation, q) : q, (tr?.translation ?? [0, 0, 0]) as Vec); };
  const copies = solid.repeat?.count ?? 1;
  for (let k = 0; k < copies; k++) {
    const rep = (p: Vec): Vec => { if (solid.repeat === undefined || k === 0) return p; const r = solid.repeat; const o = (r.origin ?? [0, 0, 0]) as Vec; return add(add(o, turn(sub(p, o), unit(r.rotationAxis as Vec), (r.rotationRad ?? 0) * k)), mul((r.translation ?? [0, 0, 0]) as Vec, k)); };
    const w = (p: Vec): Vec => world(frame, rep(own(p)));
    const path = (pr: number[][]): string => `M${pr.map((p) => `${(p[0]! * K).toFixed(1)},${(-p[1]! * K).toFixed(1)}`).join("L")}`;
    const poly = (pts: Vec[], normal: Vec): void => {
      const pr = pts.map((p) => project(w(p)));
      const shade = 0.8 + 0.25 * Math.abs(dot(unit(sub(w(normal), w([0, 0, 0]))), light));
      marks.push({ depth: pr.reduce((a, p) => a + p[2], 0) / pr.length, text: `<path d="${path(pr)}Z" fill="${css(fill, shade)}" stroke="${css(fill, 0.62)}" stroke-width="0.5"/>` });
    };
    const hulled = (pts: Vec[]): void => {
      const pr = pts.map((p) => project(w(p)));
      marks.push({ depth: pr.reduce((a, p) => a + p[2], 0) / pr.length, text: `<path d="${path(hull(pr.map((p) => [p[0], p[1]])))}Z" fill="${css(fill, 0.92 + 0.16 * rnd(`tone/${solid.id}`))}" stroke="${css(fill, 0.6)}" stroke-width="0.6"/>` });
    };
    const stroke = (a: Vec, b: Vec, ra: number, rb: number): void => {
      const [pa, pb] = [project(w(a)), project(w(b))];
      marks.push({ depth: (pa[2] + pb[2]) / 2, text: `<path d="${path([pa, pb])}" stroke="${css(fill, 0.9)}" stroke-width="${Math.max((ra + rb) * size * K, 0.35).toFixed(2)}" stroke-linecap="round" fill="none"/>` });
    };
    if (solid.kind === "loft") solid.sections.slice(1).forEach((sec, i) => stroke(solid.sections[i]!.at as Vec, sec.at as Vec, solid.sections[i]!.rx, sec.rx));
    else if (solid.kind === "capsule") stroke(solid.p0 as Vec, solid.p1 as Vec, solid.r0, solid.r1);
    else if (solid.kind === "polyhedron" && faces && slim(solid.vertices as unknown as Vec[]) !== undefined) { const axis = slim(solid.vertices as unknown as Vec[])!; axis.slice(1).forEach((c, i) => stroke(axis[i]!.p, c.p, axis[i]!.r, c.r)); }
    else if (solid.kind === "polyhedron") hulled(solid.vertices as unknown as Vec[]);
    else if (solid.kind === "ellipsoid") { const pts: Vec[] = []; for (let i = 0; i < 12; i++) for (let j = 0; j <= 6; j++) { const [a, b] = [(i * Math.PI) / 6, (j * Math.PI) / 6]; pts.push([solid.radii[0] * Math.sin(b) * Math.cos(a), solid.radii[1] * Math.sin(b) * Math.sin(a), solid.radii[2] * Math.cos(b)]); } hulled(pts); }
    else if (solid.kind === "extrude") poly(solid.profile.map(([a, b]) => (solid.plane === "xy" ? [a, b, 0] : solid.plane === "yz" ? [0, a, b] : [b, 0, a]) as Vec), solid.plane === "xy" ? [0, 0, 1] : solid.plane === "yz" ? [1, 0, 0] : [0, 1, 0]);
    else if (solid.kind === "revolve") { const axis = unit(solid.axis as Vec); const side = unit(cross(axis, Math.abs(axis[0]) < 0.9 ? [1, 0, 0] : [0, 0, 1])); const pts: Vec[] = []; for (const [a, r] of solid.profile) for (let i = 0; i < 10; i++) pts.push(add(add(solid.origin as Vec, mul(axis, a)), mul(turn(side, axis, (i * Math.PI) / 5), r))); hulled(pts); }
    else if (solid.kind === "box") hulled([-1, 1].flatMap((a) => [-1, 1].flatMap((b) => [-1, 1].map((c) => [(a * solid.size[0]) / 2, (b * solid.size[1]) / 2, (c * solid.size[2]) / 2] as Vec))));
  }
}
const wx = weather === "snow" ? season.weather.snow : weather === "drought" ? season.weather.drought : weather === "frost" ? season.weather.frost : undefined;
const volume = plant.asset.volumes[`${scale}`];
const H = plant.asset.dimensions.heightM;
const zoom = zoomText === "" ? undefined : zoomText.split(",").map(Number);
const tiles: string[] = [];
const views = viewsText.split(",");
const stages = stagesText!.split(",").map((x) => x.split(":"));
const W = 1000;
views.forEach((view, row) => stages.forEach(([stageId, progress], column) => {
  const stage = season.stages.find((s) => s.stage === stageId);
  if (stage === undefined) throw new Error(`no stage ${stageId}: ${season.stages.map((s) => s.stage).join(",")}`);
  [t, viewText, marks] = [Number(progress ?? 0.5), view, []];
  for (const solid of volume.status === "authored" ? volume.body : []) {
    const tissue = season.tissues.find((x) => x.materials.includes(solid.material) && (x.ids === undefined || x.ids.some((p) => solid.id.startsWith(p))));
    const lk = tissue === undefined ? undefined : stage.tissues[tissue.id];
    const wt = tissue === undefined ? undefined : wx?.tissues[tissue.id];
    const base = colourOf(solid.material, lk?.material);
    draw(solid, (lk === undefined ? 1 : at(lk.share)) * (wt?.share ?? 1), (lk === undefined ? 1 : at(lk.size)) * (wt?.size ?? 1), wt?.material === undefined ? base : blend(base, rgb(hex.get(wt.material)!), 0.85), tissue === undefined);
  }
  for (const part of season.parts) {
    const lk = stage.parts[part.id] ?? (wx?.parts.includes(part.id) ? { share: 1, size: 1 } : undefined);
    if (lk !== undefined) for (const solid of part.scales[`${scale}`].body) draw(solid, at(lk.share), at(lk.size), colourOf(solid.material, lk.material));
  }
  marks.sort((a, b) => a.depth - b.depth);
  const half = Math.max(plant.asset.dimensions.widthM, plant.asset.dimensions.depthM, view === "plan" ? 0 : H) * 0.56;
  const [cx, cy, hw] = zoom ?? [0, view === "plan" ? 0 : view === "axo" ? H * 0.42 : H / 2, half];
  tiles.push(`<svg x="${column * W}" y="${row * W}" width="${W}" height="${W}" viewBox="${(cx! - hw!) * K} ${(-cy! - hw!) * K} ${2 * hw! * K} ${2 * hw! * K}"><rect x="${(cx! - hw!) * K}" y="${(-cy! - hw!) * K}" width="${2 * hw! * K}" height="${2 * hw! * K}" fill="#f6f4ec" stroke="#999" stroke-width="${hw! * K * 0.004}"/>${marks.map((m) => m.text).join("")}<text x="${(cx! - hw! * 0.96) * K}" y="${(-cy! - hw! * 0.9) * K}" font-size="${hw! * K * 0.06}" font-family="Helvetica" fill="#333">${stageId} ${t} ${view} 1:${scale} ${weather}</text></svg>`);
}));
writeFileSync(out!, `<svg xmlns="http://www.w3.org/2000/svg" width="${Math.max(stages.length, views.length) * W}" height="${Math.max(stages.length, views.length) * W}">${tiles.join("")}</svg>`);
console.log(out);

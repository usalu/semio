/** 👁️ The fast look of m06 with courses of any length (finisher f05): `node look.ts <asset> <season.json> <scale> <out.svg> <stage[@progress],…> [elevation|front|plan] [snow]` (env `CROP=x,y,size` in metres frames a detail of the first tile) draws one tile a stage: the asset solids its tissues keep and the part solids it shows, repeats expanded, in the blended daylight colours, sorted by depth. Shares drop solids by a hash of their id and sizes scale about the first point of a solid, which is near but not equal to what the engine does: it is for shaping, the season preview is the proof.
 * @see ../kit/🟦️.ts — the kit */
import { readFileSync, writeFileSync } from "node:fs";
import type { Look, Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, cross, mul, readPlant, rnd, square, sub, turn, unit, world, type Scale, type Vec } from "../kit/🟦️.ts";

const [id, file, scaleText, out, stagesText, viewText, weather] = process.argv.slice(2);
const scale = Number(scaleText) as Scale;
const plant = readPlant(id!);
const season = (JSON.parse(readFileSync(file!, "utf8")) as { season: Season }).season;
const colours = new Map<string, string>([...Object.entries(season.colours), ...season.materials.map((m) => [m.id, m.colour ?? "#888888"] as [string, string])]);
const rgb = (hex: string): number[] => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
const blend = (a: string, b: string, t: number): string => `#${rgb(a).map((x, i) => Math.round(x + (rgb(b)[i]! - x) * t).toString(16).padStart(2, "0")).join("")}`;
const at = (c: number | readonly number[], t: number): number => { if (typeof c === "number") return c; const f = Math.min(c.length - 1.000001, Math.max(0, t * (c.length - 1))); const i = Math.floor(f); return c[i]! + (c[i + 1]! - c[i]!) * (f - i); };
const view = viewText ?? "elevation";
const project = (p: Vec): [number, number, number] => (view === "plan" ? [p[0], -p[2], p[1]] : view === "front" ? [p[2], p[1], -p[0]] : [p[0], p[1], p[2]]);
const spin = (q: readonly number[], v: Vec): Vec => { const u: Vec = [q[0]!, q[1]!, q[2]!]; const t = mul(cross(u, v), 2); return add(add(v, mul(t, q[3]!)), cross(u, t)); };

type Mark = { depth: number; text: string };
function hull(points: [number, number][]): [number, number][] {
  const p = [...points].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const turnOf = (o: number[], a: number[], b: number[]): number => (a[0]! - o[0]!) * (b[1]! - o[1]!) - (a[1]! - o[1]!) * (b[0]! - o[0]!);
  const half = (list: [number, number][]): [number, number][] => { const h: [number, number][] = []; for (const q of list) { while (h.length >= 2 && turnOf(h[h.length - 2]!, h[h.length - 1]!, q) <= 0) h.pop(); h.push(q); } h.pop(); return h; };
  return [...half(p), ...half(p.reverse())];
}

function marks(solid: VolumeSolid, fill: string, size: number, k: number, px: (p: [number, number, number]) => string): Mark[] {
  const frame = plant.frames[solid.bone]!;
  const t = solid.transform;
  const own = (p: Vec): Vec => { const s = t?.scale ?? [1, 1, 1]; const q: Vec = [p[0] * s[0], p[1] * s[1], p[2] * s[2]]; return add(t?.rotation ? spin(t.rotation, q) : q, t?.translation ?? [0, 0, 0]); };
  const copies = solid.repeat === undefined ? [(p: Vec) => p] : Array.from({ length: solid.repeat.count }, (_, i) => (p: Vec): Vec => add(add(solid.repeat!.origin ?? [0, 0, 0], turn(sub(p, solid.repeat!.origin ?? [0, 0, 0]), unit(solid.repeat!.rotationAxis ?? [0, 1, 0]), (solid.repeat!.rotationRad ?? 0) * i)), mul(solid.repeat!.translation ?? [0, 0, 0], i)));
  const result: Mark[] = [];
  let pivot: Vec | undefined;
  for (const copy of copies) {
    const place = (p: Vec): [number, number, number] => { const q = copy(own(p)); pivot ??= q; return project(world(frame, add(pivot, mul(sub(q, pivot), size)))); };
    const stroke = (a: Vec, b: Vec, ra: number, rb: number): void => { const [p, q] = [place(a), place(b)]; result.push({ depth: (p[2] + q[2]) / 2, text: `<path d="M${px(p)}L${px(q)}" stroke="${fill}" stroke-width="${Math.max(0.6, (ra + rb) * size * k).toFixed(2)}" stroke-linecap="round" fill="none"/>` }); };
    const area = (points: Vec[], opacity = 1): void => { const placed = points.map(place); const h = hull(placed.map((p) => [p[0], p[1]])); result.push({ depth: placed.reduce((s, p) => s + p[2], 0) / placed.length, text: `<path d="M${h.map((p) => px([p[0], p[1], 0])).join("L")}Z" fill="${fill}" fill-opacity="${opacity}" stroke="#00000030" stroke-width="0.4"/>` }); };
    if (solid.kind === "loft") { if (pivot === undefined) place(solid.sections[0]!.at); solid.sections.slice(1).forEach((s, i) => stroke(solid.sections[i]!.at, s.at, solid.sections[i]!.rx, s.rx)); }
    else if (solid.kind === "capsule") stroke(solid.p0, solid.p1, solid.r0, solid.r1);
    else if (solid.kind === "ellipsoid") { const pts: Vec[] = []; if (pivot === undefined && season.parts.some((p) => p.pivot === "base")) void 0; for (let i = 0; i < 26; i++) { const z = 1 - (2 * (i + 0.5)) / 26; const r = Math.sqrt(1 - z * z); pts.push([solid.radii[0] * r * Math.cos(i * 2.4), solid.radii[1] * r * Math.sin(i * 2.4), solid.radii[2] * z]); } area(pts, 0.92); }
    else if (solid.kind === "polyhedron") area([...solid.vertices], 0.9);
    else if (solid.kind === "extrude") area([solid.from, solid.to].flatMap((d) => solid.profile.map(([a, b]) => (solid.plane === "xy" ? [a, b, d] : solid.plane === "yz" ? [d, a, b] : [b, d, a]) as Vec)));
    else if (solid.kind === "revolve") { const axis = unit(solid.axis); solid.profile.slice(1).forEach(([a, r], i) => stroke(add(solid.origin, mul(axis, solid.profile[i]![0])), add(solid.origin, mul(axis, a)), solid.profile[i]![1], r)); }
    else if (solid.kind === "box") area([-1, 1].flatMap((a) => [-1, 1].flatMap((b) => [-1, 1].map((c) => [(a * solid.size[0]) / 2, (b * solid.size[1]) / 2, (c * solid.size[2]) / 2] as Vec))));
  }
  return result;
}

const stages = (stagesText || season.stages.map((s) => s.stage).join(",")).split(",").map((s) => { const [stage, p] = s.split("@"); return { stage: stage!, progress: Number(p ?? 0.5) }; });
const height = plant.asset.dimensions.heightM;
const half = Math.max(plant.asset.dimensions.widthM, plant.asset.dimensions.depthM) * 0.6 + 0.4;
const tileW = 2 * half;
const tileH = view === "plan" ? 2 * half : height + 1;
const columns = Math.min(stages.length, 4);
const k = Math.min(1500 / tileW, 1500 / tileH, 5200 / (columns * tileW));
const volume = plant.asset.volumes[`${scale}`];
const body: readonly VolumeSolid[] = volume.status === "authored" ? volume.body : [];
const tissueOf = (solid: VolumeSolid) => season.tissues.find((t) => t.materials.includes(solid.material) && (t.ids === undefined || t.ids.some((prefix) => (prefix.endsWith("$") ? solid.id === prefix.slice(0, -1) : solid.id.startsWith(prefix)))));
const tiles = stages.map(({ stage, progress }, n) => {
  const stageBody = season.stages.find((s) => s.stage === stage)!;
  const [ox, oy] = [(n % columns) * tileW, Math.floor(n / columns) * tileH];
  const px = (p: [number, number, number]): string => `${((p[0] + half + ox) * k).toFixed(1)},${((oy + (view === "plan" ? half - p[1] : height + 0.5 - p[1])) * k).toFixed(1)}`;
  const dressed = (solid: VolumeSolid, look: Look | undefined, salt: string): Mark[] => {
    if (look === undefined) return marks(solid, colours.get(solid.material) ?? "#888888", 1, k, px);
    if (rnd(`${salt}/${solid.id.replace(/^[a-z]+-/u, "")}`) >= at(look.share, progress)) return [];
    const material = look.material === undefined ? colours.get(solid.material) ?? "#888888" : typeof look.material === "string" ? colours.get(look.material)! : blend(colours.get(look.material[0])!, colours.get(look.material[1])!, progress);
    return marks(solid, weather === "snow" && season.weather.snow?.tissues[salt]?.material !== undefined ? blend(material, colours.get(season.weather.snow.tissues[salt]!.material!)!, 0.8) : material, at(look.size, progress), k, px);
  };
  const all = [...body.flatMap((solid) => { const tissue = tissueOf(solid); return dressed(solid, tissue === undefined ? undefined : stageBody.tissues[tissue.id], tissue?.id ?? ""); }), ...season.parts.flatMap((part) => { const look = stageBody.parts[part.id] ?? (weather === "snow" && season.weather.snow?.parts.includes(part.id) ? { share: 1, size: 1 } : undefined); return look === undefined ? [] : part.scales[`${scale}`].body.flatMap((solid) => dressed(solid, look, part.id)); })];
  all.sort((a, b) => a.depth - b.depth);
  return `<g>${all.map((m) => m.text).join("")}<text x="${(ox + 0.2) * k}" y="${(oy + 0.6) * k}" font-size="${0.4 * k}" font-family="Helvetica" fill="#444">${stage} ${progress}</text></g>`;
});
const rows = Math.ceil(stages.length / columns);
const [w, h] = [columns * tileW * k, rows * tileH * k];
const side = Math.max(w, h);
const crop = process.env.CROP?.split(",").map(Number);
writeFileSync(out!, `<svg xmlns="http://www.w3.org/2000/svg" width="${side}" height="${side}" viewBox="${crop ? `${(crop[0]! + half - crop[2]! / 2) * k} ${(height + 0.5 - crop[1]! - crop[2]! / 2) * k} ${crop[2]! * k} ${crop[2]! * k}` : `${(w - side) / 2} ${(h - side) / 2} ${side} ${side}`}"><rect x="-99999" y="-99999" width="999999" height="999999" fill="#f5f2e4"/>${tiles.join("")}</svg>`);
console.log(out);

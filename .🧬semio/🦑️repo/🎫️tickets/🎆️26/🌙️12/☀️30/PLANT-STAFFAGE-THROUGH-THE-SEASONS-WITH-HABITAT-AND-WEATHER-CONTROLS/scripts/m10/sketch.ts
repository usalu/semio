/** ✏️ Quick true-depth sketch of the organs of a season on the crown masses: `node sketch.ts <asset> <scale> <stage> <out.svg> [elevation|front|plan] [x0,y0,x1,y1] [snow]`. Every foliage triangle and every part solid is painted back to front by its own depth, so an organ on the visible face of a mass shows, as in the 3D model. No substitute for the season preview: no wood, no line work, sizes at the end of the stage.
 *
 * @see ./conifer.ts — the meshes
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, mul, readPlant, turn, unit, world, type Scale, type Vec } from "../kit/🟦️.ts";
import { between, skins } from "./conifer.ts";

const [id, scaleText, stageId, out, view = "elevation", windowText, weather] = process.argv.slice(2);
const scale = Number(scaleText) as Scale;
const plant = readPlant(id!);
const season = (JSON.parse(readFileSync(join(plant.folder, "🍂️season/🔣️.json"), "utf8")) as { season: Season }).season;
const stage = season.stages.find((s) => s.stage === stageId)!;
const colourOf = new Map<string, string>([...Object.entries(season.colours), ...season.materials.map((m) => [m.id, m.colour ?? "#888888"] as [string, string])]);
const last = <T,>(x: T | readonly T[]): T => (Array.isArray(x) ? x[x.length - 1] : x) as T;
const flat = (p: Vec): [number, number, number] => (view === "plan" ? [p[0], p[2], p[1]] : view === "front" ? [-p[2], -p[1], p[0]] : [p[0], -p[1], p[2]]);
type Mark = { depth: number; svg: string };
const marks: Mark[] = [];
const px = (n: number): string => (n * 1000).toFixed(1);
for (const skin of skins(plant, scale)) {
  const tissue = season.tissues.find((t) => t.materials.includes(skin.solid.material));
  const material = (tissue && last(stage.tissues[tissue.id]?.material)) ?? skin.solid.material;
  const base = colourOf.get(material) ?? "#557755";
  for (const [a, b, c] of skin.triangles) {
    const [fa, fb, fc] = [flat(a), flat(b), flat(c)];
    const n = (fb[0] - fa[0]) * (fc[1] - fa[1]) - (fb[1] - fa[1]) * (fc[0] - fa[0]);
    const up = ((b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2])) / (Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]) * Math.hypot(c[0] - a[0], c[1] - a[1], c[2] - a[2]) + 1e-9);
    const fill = between(base, up > 0 ? "#ffffff" : "#000000", Math.min(0.22, Math.abs(up) * 0.25));
    void n;
    marks.push({ depth: (fa[2] + fb[2] + fc[2]) / 3, svg: `<path d="M${px(fa[0])} ${px(fa[1])}L${px(fb[0])} ${px(fb[1])}L${px(fc[0])} ${px(fc[1])}Z" fill="${fill}" stroke="${fill}" stroke-width="2"/>` });
  }
}
const shown = new Map(Object.entries(stage.parts));
if (weather === "snow") for (const part of season.weather.snow?.parts ?? []) shown.set(part, { share: 1, size: 1 });
for (const part of season.parts) {
  const look = shown.get(part.id);
  if (look === undefined || last(look.share) <= 0) continue;
  const size = last(look.size);
  const solids = part.scales[`${scale}`].body;
  solids.forEach((solid, i) => {
    if ((i * 0.618034) % 1 >= last(look.share)) return;
    const frame = plant.frames[solid.bone]!;
    const fill = colourOf.get(last(look.material) ?? solid.material) ?? "#ff00ff";
    const line = (p0: Vec, p1: Vec, r: number): void => {
      const mid = mul(add(p0, p1), 0.5);
      const [a, b] = [flat(add(mid, mul(add(p0, mul(mid, -1)), size))), flat(add(mid, mul(add(p1, mul(mid, -1)), size)))];
      marks.push({ depth: Math.max(a[2], b[2]) + r, svg: `<path d="M${px(a[0])} ${px(a[1])}L${px(b[0])} ${px(b[1])}" stroke="#20201c" stroke-width="${px(2 * r * size + 0.004)}" stroke-linecap="round"/><path d="M${px(a[0])} ${px(a[1])}L${px(b[0])} ${px(b[1])}" stroke="${fill}" stroke-width="${px(2 * r * size)}" stroke-linecap="round"/>` });
    };
    if (solid.kind === "capsule") line(world(frame, solid.p0), world(frame, solid.p1), Math.max(solid.r0, solid.r1));
    else if (solid.kind === "loft") line(world(frame, solid.sections[0]!.at), world(frame, solid.sections[solid.sections.length - 1]!.at), Math.max(...solid.sections.map((s) => s.rx)));
    else if (solid.kind === "revolve") { const o = world(frame, solid.origin as Vec); const length = solid.profile[solid.profile.length - 1]![0]; const r = Math.max(...solid.profile.map((q) => q[1])); const axis = solid.axis as Vec; const tip = world(frame, add(solid.origin as Vec, mul(axis, length))); line(add(o, mul(add(tip, mul(o, -1)), r / length)), add(tip, mul(add(o, mul(tip, -1)), r / length)), r); }
    else if (solid.kind === "ellipsoid") for (let copy = 0; copy < (solid.repeat?.count ?? 1); copy++) { const at = (solid.transform?.translation ?? [0, 0, 0]) as Vec; const rp = solid.repeat; const moved = rp === undefined ? at : add(rp.origin as Vec, turn(add(at, mul(rp.origin as Vec, -1)), unit(rp.rotationAxis as Vec), (rp.rotationRad ?? 0) * copy)); const c = flat(world(frame, moved)); const r = [...solid.radii].sort((a, b) => b - a); marks.push({ depth: c[2] + r[1]!, svg: `<ellipse cx="${px(c[0])}" cy="${px(c[1])}" rx="${px(Math.sqrt(r[0]! * r[1]!) * size)}" ry="${px(Math.sqrt(r[1]! * r[2]! + r[1]! * r[1]!) * 0.7 * size)}" fill="${fill}" stroke="#20201c" stroke-width="2"/>` }); }
  });
}
marks.sort((a, b) => a.depth - b.depth);
const h = plant.asset.dimensions.heightM;
const w = Math.max(plant.asset.dimensions.widthM, 3) * 1.15;
const [x0, y0, x1, y1] = windowText && windowText !== "-" ? windowText.split(",").map(Number) as [number, number, number, number] : view === "plan" ? [-w / 2, -w / 2, w / 2, w / 2] : [-w / 2, -h - 0.3, w / 2, 0.2];
writeFileSync(out!, `<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="${Math.round((1600 * (y1 - y0)) / (x1 - x0))}" viewBox="${px(x0)} ${px(y0)} ${px(x1 - x0)} ${px(y1 - y0)}"><rect x="${px(x0)}" y="${px(y0)}" width="${px(x1 - x0)}" height="${px(y1 - y0)}" fill="#f4f1e2"/>${marks.map((m) => m.svg).join("")}</svg>`);
console.log(out, marks.length);

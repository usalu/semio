/** ✏️ Quick sketch for shaping wood and organs before the real sheets: `node sketch.ts <asset> <season.json> <scale> <out.svg> [part,part…|none] [elevation|front|plan|all] [masses]` draws the asset wood no tissue hides (polyhedron tubes as their axes), the axis solids and ellipsoids of the named parts, any other part solid as a dot of its size, and with `masses` the crown masses as faint ellipses.
 * @see ../kit/sketch.ts — the kit's sketcher for loft wood */
import { readFileSync, writeFileSync } from "node:fs";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { world, type Scale, type Vec } from "../kit/🟦️.ts";
import { readTubes } from "./lib.ts";

const [id, file, scaleText, out, partsText, viewText, massText] = process.argv.slice(2);
const scale = Number(scaleText) as Scale;
const plant = readTubes(id!);
const season = (JSON.parse(readFileSync(file!, "utf8")) as { season: Season }).season;
const colour = new Map<string, string>([...Object.entries(season.colours), ...season.materials.map((m) => [m.id, m.colour ?? "#888888"] as [string, string])]);
const hidden = (solid: { id: string; material: string }): boolean => season.tissues.some((t) => t.materials.includes(solid.material) && (t.ids === undefined || t.ids.some((prefix) => solid.id.startsWith(prefix))));
const wanted = (partsText ?? "twigs,buds").split(",");
const height = plant.asset.dimensions.heightM;
const half = Math.max(plant.asset.dimensions.widthM, plant.asset.dimensions.depthM) * 0.62;
const k = Math.min(60, 1500 / (height + 1));
const views = ([[(p: Vec) => [p[0], height - p[1]], "elevation"], [(p: Vec) => [p[2], height - p[1]], "front"], [(p: Vec) => [p[0], height / 2 - p[2]], "plan"]] as [(p: Vec) => [number, number], string][]).filter(([, name]) => viewText === undefined || viewText === "all" || name === viewText);
const marks: { depth: number; text: string }[] = [];
const xy = (project: (p: Vec) => [number, number], column: number, p: Vec): [number, number] => { const [x, y] = project(p); return [(x + half + column * 2 * half) * k, (y + 0.5) * k]; };
const line = (project: (p: Vec) => [number, number], column: number, a: Vec, b: Vec, ra: number, rb: number, fill: string): void => { const [x0, y0] = xy(project, column, a); const [x1, y1] = xy(project, column, b); marks.push({ depth: -(ra + rb), text: `<path d="M${x0.toFixed(1)},${y0.toFixed(1)}L${x1.toFixed(1)},${y1.toFixed(1)}" stroke="${fill}" stroke-width="${Math.max((ra + rb) * k, 0.35).toFixed(2)}" stroke-linecap="round"/>` }); };
views.forEach(([project], column) => {
  if (massText === "masses") for (const m of plant.levels[scale].masses) { const [x, y] = xy(project, column, m.centre); marks.push({ depth: -99, text: `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="${(Math.max(...m.radii) * 0.8 * k).toFixed(1)}" fill="#7a9a5a" fill-opacity="0.13"/>` }); }
  for (const w of plant.levels[scale].wood) if (!hidden(w)) w.path.slice(1).forEach((p, i) => line(project, column, w.path[i]!, p, w.radii[i]!, w.radii[i + 1]!, colour.get(w.material) ?? "#777777"));
  for (const part of season.parts.filter((p) => wanted.includes(p.id))) for (const solid of part.scales[`${scale}`].body as VolumeSolid[]) {
    const frame = plant.frames[solid.bone]!;
    const fill = colour.get(solid.material) ?? "#888888";
    if (solid.kind === "loft") solid.sections.slice(1).forEach((s, i) => line(project, column, world(frame, solid.sections[i]!.at), world(frame, s.at), solid.sections[i]!.rx, s.rx, fill));
    else if (solid.kind === "capsule") line(project, column, world(frame, solid.p0), world(frame, solid.p1), solid.r0, solid.r1, fill);
    else {
      const at = world(frame, (solid.transform?.translation ?? [0, 0, 0]) as Vec);
      const [x, y] = xy(project, column, at);
      const r = solid.kind === "ellipsoid" ? Math.max(...solid.radii) : solid.kind === "polyhedron" ? Math.max(...solid.vertices.map((v) => Math.hypot(v[0], v[1], v[2]))) / 2 : 0.02;
      marks.push({ depth: 0, text: `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="${Math.max(r * k, 0.6).toFixed(2)}" fill="${fill}"/>` });
    }
  }
});
marks.sort((a, b) => a.depth - b.depth);
const [w, h] = [views.length * 2 * half * k, (height + 1) * k];
const side = Math.max(w, h);
writeFileSync(out!, `<svg xmlns="http://www.w3.org/2000/svg" width="${side}" height="${side}" viewBox="${(w - side) / 2} ${(h - side) / 2} ${side} ${side}"><rect x="${(w - side) / 2}" y="${(h - side) / 2}" width="${side}" height="${side}" fill="#f5f2e4"/><g fill="none">${marks.map((m) => m.text).join("")}</g></svg>`);
console.log(out, marks.length, "marks");

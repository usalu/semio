/** ✏️ Sketch of the wood of a draft season with the limbs of the asset read as centre lines (the kit sketcher skips polyhedra): `node sketch.ts <asset> <season.json> <scale> <out.svg> [part,…] [elevation|front|plan] [zoom x0,y0,x1,y1 in metres]`. Axes are strokes of their true thickness, ellipsoids dots, sheets (polyhedra of parts) small marks.
 * @see ../kit/sketch.ts — the kit sketcher */
import { readFileSync, writeFileSync } from "node:fs";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { readPlant, world, type Scale, type Vec } from "../kit/🟦️.ts";
import { tubed } from "./lib.ts";

const [id, file, scaleText, out, partsText, view = "elevation", zoomText] = process.argv.slice(2);
const scale = Number(scaleText) as Scale;
const plant = tubed(readPlant(id!));
const season = (JSON.parse(readFileSync(file!, "utf8")) as { season: Season }).season;
const colour = new Map<string, string>([...Object.entries(season.colours), ...season.materials.map((m) => [m.id, m.colour ?? "#888888"] as [string, string])]);
const hidden = (w: { id: string; material: string }): boolean => season.tissues.some((t) => t.materials.includes(w.material) && (t.ids === undefined || t.ids.some((prefix) => w.id.startsWith(prefix))));
const height = plant.asset.dimensions.heightM;
const half = Math.max(plant.asset.dimensions.widthM, plant.asset.dimensions.depthM) * 0.56;
const box = zoomText ? zoomText.split(",").map(Number) : view === "plan" ? [-half, -half, half, half] : [-Math.max(half, height / 2 + 0.5), -0.5, Math.max(half, height / 2 + 0.5), Math.max(height + 0.5, 2 * half - 0.5)];
const k = 2000 / (box[2]! - box[0]!);
const project = (p: Vec): [number, number] => (view === "plan" ? [p[0], -p[2]] : view === "front" ? [p[2], p[1]] : [p[0], p[1]]);
const at = (p: Vec): string => { const [x, y] = project(p); return `${((x - box[0]!) * k).toFixed(1)},${((box[3]! - y) * k).toFixed(1)}`; };
const marks: { depth: number; text: string }[] = [];
const stroke = (a: Vec, b: Vec, r: number, fill: string) => marks.push({ depth: -r, text: `<path d="M${at(a)}L${at(b)}" stroke="${fill}" stroke-width="${Math.max(2 * r * k, 0.5).toFixed(2)}" stroke-linecap="round"/>` });
for (const w of plant.levels[scale].wood.filter((x) => !hidden(x))) w.path.slice(1).forEach((p, i) => stroke(w.path[i]!, p, (w.radii[i]! + w.radii[i + 1]!) / 2, "#6d6a66"));
for (const p of season.parts.filter((x) => (partsText ?? "twigs,buds").split(",").includes(x.id))) for (const solid of p.scales[`${scale}`].body) {
  const frame = plant.frames[solid.bone]!;
  const fill = colour.get(solid.material) ?? "#888888";
  const t = solid.transform?.translation ?? [0, 0, 0];
  if (solid.kind === "loft") solid.sections.slice(1).forEach((s, i) => stroke(world(frame, solid.sections[i]!.at), world(frame, s.at), (solid.sections[i]!.rx + s.rx) / 2, fill));
  else if (solid.kind === "capsule") stroke(world(frame, solid.p0), world(frame, solid.p1), (solid.r0 + solid.r1) / 2, fill);
  else marks.push({ depth: 1, text: `<circle cx="${at(world(frame, t as Vec)).split(",")[0]}" cy="${at(world(frame, t as Vec)).split(",")[1]}" r="${Math.max((solid.kind === "ellipsoid" ? Math.max(...solid.radii) : 0.02) * k, 1.2).toFixed(2)}" fill="${fill}"/>` });
}
marks.sort((a, b) => a.depth - b.depth);
const h = (box[3]! - box[1]!) * k;
writeFileSync(out!, `<svg xmlns="http://www.w3.org/2000/svg" width="2000" height="${h.toFixed(0)}" viewBox="0 0 2000 ${h.toFixed(0)}"><rect width="2000" height="${h.toFixed(0)}" fill="#f5f2e4"/><g fill="none">${marks.map((m) => m.text).join("")}</g></svg>`);
console.log(out, marks.length, "marks");

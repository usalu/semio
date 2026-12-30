/** ✏️ Four-up sketch of the wood of a season file in a second: `node sketch.ts <asset> <season.json> <scale> <out.svg> [part,part…]` draws side elevation, front elevation, plan and the upper outer quarter of the elevation at twice the size, from the asset wood no tissue hides and the axis solids and ellipsoids of the named parts, every axis as a stroke of its true thickness. No leaves, no repeats, no hidden lines: for shaping the branching before the real sheets.
 * @see ../kit/sketch.ts — the single-row sketcher of the kit */
import { readFileSync, writeFileSync } from "node:fs";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { readPlant, world, type Scale, type Vec } from "../kit/🟦️.ts";

const [id, file, scaleText, out, partsText] = process.argv.slice(2);
const scale = Number(scaleText) as Scale;
const plant = readPlant(id!);
const season = (JSON.parse(readFileSync(file!, "utf8")) as { season: Season }).season;
const colour = new Map<string, string>([...Object.entries(season.colours), ...season.materials.map((m) => [m.id, m.colour ?? "#888888"] as [string, string])]);
const hidden = (solid: VolumeSolid): boolean => season.tissues.some((t) => t.materials.includes(solid.material) && (t.ids === undefined || t.ids.some((prefix) => solid.id.startsWith(prefix))));
const volume = plant.asset.volumes[`${scale}`];
const solids: VolumeSolid[] = [...(volume.status === "authored" ? volume.body.filter((s) => !hidden(s)) : []), ...season.parts.filter((p) => (partsText ?? "twigs,buds").split(",").includes(p.id)).flatMap((p) => p.scales[`${scale}`].body)];
const height = plant.asset.dimensions.heightM + 0.4;
const half = Math.max(plant.asset.dimensions.widthM, plant.asset.dimensions.depthM, height) * 0.54;
const k = 1000 / (2 * half);
type View = { readonly project: (p: Vec) => [number, number]; readonly dx: number; readonly dy: number; readonly zoom: number; readonly ox: number; readonly oy: number };
const views: View[] = [
  { project: (p) => [p[0] + half, half + height / 2 - p[1]], dx: 0, dy: 0, zoom: 1, ox: 0, oy: 0 },
  { project: (p) => [p[2] + half, half + height / 2 - p[1]], dx: 1000, dy: 0, zoom: 1, ox: 0, oy: 0 },
  { project: (p) => [p[0] + half, half - p[2]], dx: 0, dy: 1000, zoom: 1, ox: 0, oy: 0 },
  { project: (p) => [p[0] + half, half + height / 2 - p[1]], dx: 1000, dy: 1000, zoom: 2.6, ox: half * 1.05, oy: half + height / 2 - plant.crown.top - 0.1 },
];
const cells = views.map(() => [] as { depth: number; text: string }[]);
for (const solid of solids) {
  const frame = plant.frames[solid.bone]!;
  const fill = colour.get(solid.material) ?? "#888888";
  views.forEach((view, i) => {
    const at = (p: Vec): string => { const [x, y] = view.project(world(frame, p)); return `${((x - view.ox) * k * view.zoom).toFixed(1)},${((y - view.oy) * k * view.zoom).toFixed(1)}`; };
    const w = k * view.zoom;
    if (solid.kind === "loft") solid.sections.slice(1).forEach((s, j) => cells[i]!.push({ depth: -s.rx, text: `<path d="M${at(solid.sections[j]!.at)}L${at(s.at)}" stroke="${fill}" stroke-width="${((solid.sections[j]!.rx + s.rx) * w).toFixed(2)}" stroke-linecap="round"/>` }));
    else if (solid.kind === "capsule") cells[i]!.push({ depth: -solid.r0, text: `<path d="M${at(solid.p0)}L${at(solid.p1)}" stroke="${fill}" stroke-width="${((solid.r0 + solid.r1) * w).toFixed(2)}" stroke-linecap="round"/>` });
    else if (solid.kind === "ellipsoid") { const [x, y] = at(solid.transform?.translation ?? [0, 0, 0]).split(","); cells[i]!.push({ depth: 0, text: `<circle cx="${x}" cy="${y}" r="${(Math.max(...solid.radii) * w).toFixed(2)}" fill="${fill}"/>` }); }
  });
}
const body = views.map((view, i) => `<svg x="${view.dx}" y="${view.dy}" width="1000" height="1000" viewBox="0 0 1000 1000"><rect width="1000" height="1000" fill="#f5f2e4" stroke="#bbb"/><g fill="none">${cells[i]!.sort((a, b) => a.depth - b.depth).map((m) => m.text).join("")}</g></svg>`).join("");
writeFileSync(out!, `<svg xmlns="http://www.w3.org/2000/svg" width="2000" height="2000" viewBox="0 0 2000 2000">${body}</svg>`);
console.log(out, solids.length, "solids");

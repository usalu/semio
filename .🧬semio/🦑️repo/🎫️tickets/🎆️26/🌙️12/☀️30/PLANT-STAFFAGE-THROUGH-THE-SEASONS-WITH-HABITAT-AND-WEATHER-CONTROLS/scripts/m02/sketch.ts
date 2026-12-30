/** ✏️ The kit sketcher with the wood the asset authored as polyhedra drawn too (their faces, filled). Quick sketch of the wood of a season file in under a second, for shaping the branching before the real sheets: `node sketch.ts <asset> <season.json> <scale> <out.svg> [part,part…] [elevation|front|plan|all]` draws side elevation, front elevation and plan of the asset wood no tissue hides and of the axis solids (lofts, capsules) and ellipsoids of the named parts (default `twigs,buds`), every axis as a stroke of its true thickness. It is no substitute for the season preview: no leaves, no repeats, no hidden lines.
 * @see ./🟦️.ts — the kit */
import { readFileSync, writeFileSync } from "node:fs";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { readPlant, world, type Scale, type Vec } from "../kit/🟦️.ts";

const [id, file, scaleText, out, partsText, viewText] = process.argv.slice(2);
const scale = Number(scaleText) as Scale;
const plant = readPlant(id!);
const season = (JSON.parse(readFileSync(file!, "utf8")) as { season: Season }).season;
const colour = new Map<string, string>([...Object.entries(season.colours), ...season.materials.map((m) => [m.id, m.colour ?? "#888888"] as [string, string])]);
const hidden = (solid: VolumeSolid): boolean => season.tissues.some((t) => t.materials.includes(solid.material) && (t.ids === undefined || t.ids.some((prefix) => solid.id.startsWith(prefix))));
const volume = plant.asset.volumes[`${scale}`];
const solids: VolumeSolid[] = [...(volume.status === "authored" ? volume.body.filter((s) => !hidden(s)) : []), ...season.parts.filter((p) => (partsText ?? "twigs,buds").split(",").includes(p.id)).flatMap((p) => p.scales[`${scale}`].body)];
const height = plant.asset.dimensions.heightM;
const half = Math.max(plant.asset.dimensions.widthM, plant.asset.dimensions.depthM) * 0.62;
const k = 60;
const views: readonly [(p: Vec) => [number, number], number][] = [[(p) => [p[0], height - p[1]], 0], [(p) => [p[2], height - p[1]], 1], [(p) => [p[0], height / 2 - p[2]], 2]].filter((_, i) => viewText === undefined || viewText === "all" || ["elevation", "front", "plan"][i] === viewText).map(([project], i) => [project, i] as [(p: Vec) => [number, number], number]);
const marks: { depth: number; text: string }[] = [];
for (const solid of solids) {
  const frame = plant.frames[solid.bone]!;
  const fill = colour.get(solid.material) ?? "#888888";
  for (const [project, column] of views) {
    const at = (p: Vec): string => { const [x, y] = project(world(frame, p)); return `${((x + half + column * 2 * half) * k).toFixed(1)},${((y + 0.5) * k).toFixed(1)}`; };
    if (solid.kind === "loft") solid.sections.slice(1).forEach((s, i) => marks.push({ depth: -s.rx, text: `<path d="M${at(solid.sections[i]!.at)}L${at(s.at)}" stroke="${fill}" stroke-width="${((solid.sections[i]!.rx + s.rx) * k).toFixed(2)}" stroke-linecap="round"/>` }));
    else if (solid.kind === "capsule") marks.push({ depth: -solid.r0, text: `<path d="M${at(solid.p0)}L${at(solid.p1)}" stroke="${fill}" stroke-width="${((solid.r0 + solid.r1) * k).toFixed(2)}" stroke-linecap="round"/>` });
    else if (solid.kind === "polyhedron" && !solid.material.includes("leaf")) marks.push({ depth: -1, text: `<path d="${solid.triangles.map((t) => `M${t.map((i) => at(solid.vertices[i]!)).join("L")}Z`).join("")}" fill="${fill}" stroke="${fill}" stroke-width="0.4"/>` });
    else if (solid.kind === "ellipsoid") { const [x, y] = at(solid.transform?.translation ?? [0, 0, 0]).split(","); marks.push({ depth: 0, text: `<circle cx="${x}" cy="${y}" r="${(Math.max(...solid.radii) * k).toFixed(2)}" fill="${fill}"/>` }); }
  }
}
marks.sort((a, b) => a.depth - b.depth);
const [w, h] = [views.length * 2 * half * k, (height + 1) * k];
const side = Math.max(w, h);
writeFileSync(out!, `<svg xmlns="http://www.w3.org/2000/svg" width="${side}" height="${side}" viewBox="${(w - side) / 2} ${(h - side) / 2} ${side} ${side}"><rect x="${(w - side) / 2}" y="${(h - side) / 2}" width="${side}" height="${side}" fill="#f5f2e4"/><g fill="none">${marks.map((m) => m.text).join("")}</g></svg>`);
console.log(out, solids.length, "solids");

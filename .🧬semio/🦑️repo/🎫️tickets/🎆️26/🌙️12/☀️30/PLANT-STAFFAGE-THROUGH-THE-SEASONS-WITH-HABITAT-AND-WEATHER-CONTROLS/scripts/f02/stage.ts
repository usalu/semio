/** 🔭️ (f02: m07's rough stage picture with courses of any length and the blend at the eighth) Rough picture of stages of a season file in a second, while the render queue is busy: `node stage.ts <asset> <season.json> <scale> <out.svg> <stage,stage…> [progress]` draws per stage the side elevation and the plan: crown masses and authored fruit as ellipses, axes as strokes of their true thickness, ellipsoids with their repeats as discs, each thinned to its share (by a hash of the id, not the engine's rank), sized and coloured as the stage says at `progress` (default 0.5). No hidden lines, no outlines, no poses: it shows amount, place and colour, not the drawing.
 * @see ../m07/stage.ts — the original */
import { readFileSync, writeFileSync } from "node:fs";
import type { Course, Look, Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, extentAlong, mul, readPlant, rnd, sub, turn, world, type Scale, type Vec } from "../kit/🟦️.ts";
import { authored } from "../m07/lib.ts";

const [id, file, scaleText, out, stagesText, progressText] = process.argv.slice(2);
const scale = Number(scaleText) as Scale;
const t = Number(progressText ?? 0.5);
const season = (JSON.parse(readFileSync(file!, "utf8")) as { season: Season }).season;
const plant = readPlant(id!, { foliage: season.tissues.flatMap((tissue) => tissue.materials).filter((m) => /leaf|needle/u.test(m)) });
const hex = new Map<string, string>([...Object.entries(season.colours), ...season.materials.map((m) => [m.id, m.colour ?? "#888888"] as [string, string])]);
const at = (c: Course): number => { if (typeof c === "number") return c; const x = t * (c.length - 1); const i = Math.min(c.length - 2, Math.floor(x)); return c[i]! + (c[i + 1]! - c[i]!) * (x - i); };
const blend = (a: string, b: string): string => `#${[1, 3, 5].map((i) => Math.round(parseInt(a.slice(i, i + 2), 16) * (1 - t) + parseInt(b.slice(i, i + 2), 16) * t).toString(16).padStart(2, "0")).join("")}`;
const paint = (look: Look, own: string): string => (look.material === undefined ? (hex.get(own) ?? "#888888") : typeof look.material === "string" ? (hex.get(look.material) ?? "#888888") : blend(hex.get(look.material[0]) ?? "#888888", hex.get(look.material[1]) ?? "#888888"));
const height = plant.asset.dimensions.heightM + 0.4;
const half = Math.max(plant.asset.dimensions.widthM, plant.asset.dimensions.depthM, height) * 0.54;
const k = 1000 / (2 * half);
const volume = plant.asset.volumes[`${scale}`];
const body: readonly VolumeSolid[] = volume.status === "authored" ? volume.body : [];
const stages = stagesText!.split(",");
const cells: string[] = [];
stages.forEach((stageId, column) => {
  const stage = season.stages.find((s) => s.stage === stageId)!;
  const marks: [{ depth: number; text: string }[], { depth: number; text: string }[]] = [[], []];
  const put = (p: Vec, r: Vec | number, fill: string, stroke = false, q?: Vec, width = 0): void => {
    const views: readonly [number, number, number][] = [[p[0] + half, half + height / 2 - p[1], p[2]], [p[0] + half, half - p[2], p[1]]];
    views.forEach(([x, y, depth], v) => {
      if (stroke && q !== undefined) { const [x2, y2] = v === 0 ? [q[0] + half, half + height / 2 - q[1]] : [q[0] + half, half - q[2]]; marks[v]!.push({ depth, text: `<path d="M${(x * k).toFixed(1)},${(y * k).toFixed(1)}L${(x2 * k).toFixed(1)},${(y2 * k).toFixed(1)}" stroke="${fill}" stroke-width="${(width * k).toFixed(2)}" stroke-linecap="round"/>` }); return; }
      const [rx, ry] = typeof r === "number" ? [r, r] : v === 0 ? [r[0], r[1]] : [r[0], r[2]];
      marks[v]!.push({ depth, text: `<ellipse cx="${(x * k).toFixed(1)}" cy="${(y * k).toFixed(1)}" rx="${(rx * k).toFixed(2)}" ry="${(ry * k).toFixed(2)}" fill="${fill}" stroke="#00000055" stroke-width="0.4"/>` });
    });
  };
  const draw = (solid: VolumeSolid, look: Look | undefined): void => {
    if (look !== undefined && rnd(`${solid.id}/share`) >= at(look.share)) return;
    const size = look === undefined ? 1 : at(look.size);
    const fill = look === undefined ? (hex.get(solid.material) ?? "#888888") : paint(look, solid.material);
    const frame = plant.frames[solid.bone]!;
    if (solid.role === "ground" && solid.repeat === undefined) return;
    const copies = solid.repeat === undefined ? 1 : solid.repeat.count;
    const copy = (p: Vec, n: number): Vec => {
      if (solid.repeat === undefined || n === 0) return p;
      const o = solid.repeat.origin as unknown as Vec;
      return add(add(o, turn(sub(p, o), solid.repeat.rotationAxis as unknown as Vec, solid.repeat.rotationRad * n)), mul((solid.repeat.translation ?? [0, 0, 0]) as unknown as Vec, n));
    };
    for (let n = 0; n < copies; n++) {
      if (solid.kind === "loft") solid.sections.slice(1).forEach((s, i) => put(world(frame, copy(solid.sections[i]!.at as unknown as Vec, n)), 0, fill, true, world(frame, copy(s.at as unknown as Vec, n)), solid.sections[i]!.rx + s.rx));
      else if (solid.kind === "capsule") put(world(frame, copy(solid.p0 as unknown as Vec, n)), 0, fill, true, world(frame, copy(solid.p1 as unknown as Vec, n)), solid.r0 + solid.r1);
      else if (solid.kind === "ellipsoid") { const r = [...solid.radii].sort((a, b) => b - a); put(world(frame, copy((solid.transform?.translation ?? [0, 0, 0]) as unknown as Vec, n)), ((r[0]! + r[1]!) / 2) * size, fill); }
      else if (solid.kind === "extrude") put(world(frame, copy((solid.transform?.translation ?? [0, 0, 0]) as unknown as Vec, n)), 0.05 * size, fill);
    }
  };
  const tissueOf = (solid: VolumeSolid) => season.tissues.find((tissue) => tissue.materials.includes(solid.material) && (tissue.ids === undefined || tissue.ids.some((prefix) => (prefix.endsWith("$") ? solid.id === prefix.slice(0, -1) : solid.id.startsWith(prefix)))));
  const masses = new Map(plant.levels[scale].masses.map((m) => [m.id, m]));
  const fruits = new Map(season.tissues.flatMap((tissue) => tissue.materials).flatMap((m) => authored(plant, scale, m)).map((site) => [site.key, site]));
  for (const solid of body) {
    const tissue = tissueOf(solid);
    const look = tissue === undefined ? undefined : stage.tissues[tissue.id];
    const mass = masses.get(solid.id);
    if (solid.kind !== "polyhedron") { draw(solid, look); continue; }
    if (look !== undefined && rnd(`${solid.id}/share`) >= at(look.share)) continue;
    const size = look === undefined ? 1 : at(look.size);
    const fill = look === undefined ? (hex.get(solid.material) ?? "#888888") : paint(look, solid.material);
    if (mass !== undefined) put(mass.centre, [extentAlong(mass, [1, 0, 0]) * size, extentAlong(mass, [0, 1, 0]) * size, extentAlong(mass, [0, 0, 1]) * size], fill);
    else { const site = fruits.get(solid.id); if (site !== undefined) put(site.p, site.r * 0.8 * size, fill); }
  }
  for (const part of season.parts) { const look = stage.parts[part.id]; if (look !== undefined) for (const solid of part.scales[`${scale}`].body) draw(solid, look); }
  marks.forEach((cell, v) => cells.push(`<svg x="${column * 1000}" y="${v * 1000}" width="1000" height="1000" viewBox="0 0 1000 1000"><rect width="1000" height="1000" fill="#f5f2e4" stroke="#bbb"/><g fill="none">${cell.sort((a, b) => a.depth - b.depth).map((m) => m.text).join("")}</g><text x="20" y="40" font-size="30" font-family="sans-serif" fill="#333">${stageId} ${t}</text></svg>`));
});
const side = Math.max(stages.length, 2) * 1000;
writeFileSync(out!, `<svg xmlns="http://www.w3.org/2000/svg" width="${side}" height="${side}" viewBox="0 0 ${side} ${side}">${cells.join("")}</svg>`);
console.log(out);

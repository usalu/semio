/** ✏️ sketch.ts <asset> <part,part…> <out.svg> [scale]: the lofts and capsules of parts of the written season file as round-capped strokes in side elevation (ahead to the right, up up), 60 px a metre; a look at the data without the engine.
 * @see ../kit/🟦️.ts — the kit */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { readPlant, world, type Vec } from "../kit/🟦️.ts";
const [id, names, out, scale = "50"] = process.argv.slice(2) as [string, string, string, string?];
const plant = readPlant(id);
const season = JSON.parse(readFileSync(join(plant.folder, "🍂️season/🔣️.json"), "utf8")).season as { parts: { id: string; scales: Record<string, { body: { id: string; bone: string; kind: string; sections?: { at: Vec; rx: number }[]; p0?: Vec; p1?: Vec; r0?: number; r1?: number }[] }> }[] };
const k = 60;
const lines: string[] = [];
for (const part of season.parts.filter((p) => names.split(",").includes(p.id))) for (const solid of part.scales[scale]!.body) {
  const stations = solid.kind === "loft" ? solid.sections!.map((s) => ({ p: world(plant.frames[solid.bone]!, s.at), r: s.rx })) : solid.kind === "capsule" ? [{ p: world(plant.frames[solid.bone]!, solid.p0!), r: solid.r0! }, { p: world(plant.frames[solid.bone]!, solid.p1!), r: solid.r1! }] : [];
  for (let i = 1; i < stations.length; i++) lines.push(`<line x1="${(stations[i - 1]!.p[0] * k).toFixed(1)}" y1="${(-stations[i - 1]!.p[1] * k).toFixed(1)}" x2="${(stations[i]!.p[0] * k).toFixed(1)}" y2="${(-stations[i]!.p[1] * k).toFixed(1)}" stroke-width="${((stations[i - 1]!.r + stations[i]!.r) * k).toFixed(1)}"/>`);
}
const { heightM, widthM } = plant.asset.dimensions;
writeFileSync(out, `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${-widthM * 0.6 * k} ${-heightM * 1.05 * k} ${widthM * 1.2 * k} ${heightM * 1.1 * k}" width="${widthM * 1.2 * k}" height="${heightM * 1.1 * k}"><rect x="-9999" y="-9999" width="29999" height="29999" fill="#f7f3e3"/><g stroke="#6f6a60" stroke-linecap="round">${lines.join("")}</g></svg>`);

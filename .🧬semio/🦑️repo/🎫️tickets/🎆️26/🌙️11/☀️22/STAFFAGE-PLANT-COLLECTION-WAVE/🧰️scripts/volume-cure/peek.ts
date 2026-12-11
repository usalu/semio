/** 🔎 What a scale of a plant holds, in short: per body solid group (id stem, kind, bone count, material) the count, the thermal solids with a shape of their own (outlets) with their world box, the structure solids by part, and per view the drawing shapes by role, kind, material and region list. Usage: bun peek.ts <slug>|--file <json> <scale>...
 * @see ./lib.ts */
import { readFileSync } from "node:fs";
import { catalogFile, pointsOf, worldOf, type Json } from "./lib.ts";

const args = process.argv.slice(2);
const file = args[0] === "--file" ? (args.shift(), args.shift()!) : catalogFile(args.shift()!);
const asset = JSON.parse(readFileSync(file, "utf8")).asset as Json;
const tally = (rows: string[]): string => [...rows.reduce((m, r) => m.set(r, (m.get(r) ?? 0) + 1), new Map<string, number>())].map(([k, n]) => `${n}x ${k}`).join("; ");
const stem = (id: string): string => id.replace(/\d+/g, "#");
const box = (pts: number[][]): string => [0, 1, 2].map((k) => `${Math.min(...pts.map((p) => p[k]!)).toFixed(3)}..${Math.max(...pts.map((p) => p[k]!)).toFixed(3)}`).join(" ");
console.log(`regions: ${(asset.thermal.regions as Json[]).map((r) => `${r.id}(${r.kind},${r.areaBasis ?? "-"},${r.areaM2})`).join(" ")}`);
for (const d of args.map(Number)) {
  const v = asset.volumes[String(d)];
  console.log(`== 1:${d} body ${v.body.length}: ${tally((v.body as Json[]).map((s) => `${stem(s.id)} ${s.kind} ${s.material}`))}`);
  const all = worldOf(asset, d).worlds.flatMap((w) => pointsOf(w));
  console.log(`   body box ${box(all)}`);
  const own = (v.thermal as Json[]).filter((s) => s.of === undefined);
  const worlds = worldOf(asset, d, "thermal").worlds;
  console.log(`   thermal ${v.thermal.length}, own shape ${own.length}: ${tally(own.map((s) => `${stem(s.id)} ${s.kind} ${s.region} ${(s.tags ?? []).join("+")}`))}`);
  for (const s of own.slice(0, Number(process.env.OUTLETS ?? 4))) { const w = worlds.find((x) => x.id === s.id); console.log(`     ${s.id} bone ${s.bone} ${JSON.stringify({ ...s, vertices: undefined, triangles: undefined }).slice(0, 300)} box ${w === undefined ? "?" : box(pointsOf(w))}`); }
  console.log(`   structure ${v.structure.length}: ${tally((v.structure as Json[]).map((s) => `${stem(s.id)} ${s.kind ?? `of`} ${s.part}`))}`);
  for (const [view, shapes] of Object.entries(asset.representations[String(d)].geometry as Record<string, Json[]>)) console.log(`   ${view} ${shapes.length}: ${tally(shapes.map((s) => `${s.kind} ${s.role}${s.filled === false ? " unfilled" : ""} ${s.material ?? "-"} r=${s.region ?? ""}${s.regions === undefined ? "" : `[${s.regions.join(",")}]`}`))}`);
}

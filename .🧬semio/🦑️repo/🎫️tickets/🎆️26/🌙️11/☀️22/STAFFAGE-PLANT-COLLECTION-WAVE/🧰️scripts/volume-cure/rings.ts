/** 💍 The rings of ring tubes in the world: per named solid (`body:<id>`, `structure:<id>`, `thermal:<id>`) of a scale the centre and the least and greatest radius of every ring, for polyhedra built as rings of n points with two cap points, and the bounding box for any other solid. Usage: bun rings.ts <slug>|--file <json> <scale> <list:id>...
 * @see ./lib.ts */
import { readFileSync } from "node:fs";
import { catalogFile, len, pointsOf, sub, worldOf, type Json, type V3 } from "./lib.ts";

const args = process.argv.slice(2);
const file = args[0] === "--file" ? (args.shift(), args.shift()!) : catalogFile(args.shift()!);
const d = Number(args.shift());
const asset = JSON.parse(readFileSync(file, "utf8")).asset as Json;
for (const name of args) {
  const [list, id] = name.split(":") as ["body" | "structure" | "thermal", string];
  const solid = (asset.volumes[String(d)][list] as Json[]).find((s) => s.id === id);
  const world = worldOf(asset, d, list).worlds.find((w) => w.id === id);
  if (solid === undefined || world === undefined) { console.log(`${name}: not at 1:${d}`); continue; }
  const points = pointsOf(world);
  const n = solid.kind === "polyhedron" ? solid.triangles[0][2] - solid.triangles[0][0] : 0;
  const k = n > 0 ? (points.length - 2) / n : 0;
  if (n < 3 || !Number.isInteger(k)) { console.log(`${name} (${solid.kind}, bone ${solid.bone}): box ${[0, 1, 2].map((a) => `${Math.min(...points.map((p) => p[a]!)).toFixed(3)}..${Math.max(...points.map((p) => p[a]!)).toFixed(3)}`).join(" ")}`); continue; }
  console.log(`${name} (bone ${solid.bone}, ${k} rings of ${n})`);
  for (let i = 0; i < k; i++) {
    const ring = points.slice(i * n, (i + 1) * n);
    const c = [0, 1, 2].map((a) => ring.reduce((s, p) => s + p[a]!, 0) / n) as V3;
    const radii = ring.map((p) => len(sub(p, c)));
    console.log(`  ring ${i}: centre (${c.map((x) => x.toFixed(3)).join(", ")}) radius ${(Math.min(...radii) * 1000).toFixed(0)}..${(Math.max(...radii) * 1000).toFixed(0)} mm`);
  }
}

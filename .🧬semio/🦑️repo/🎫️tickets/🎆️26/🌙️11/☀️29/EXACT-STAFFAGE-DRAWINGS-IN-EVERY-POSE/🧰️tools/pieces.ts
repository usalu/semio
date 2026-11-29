/** 🧩️ Where a point of one solid is lost between its triangles and its outline: pieces.ts <file.json> <scale> <pose> <view> <solid> <x> <y> prints the triangles of the posed solid that hold the point (with their projected area), the rings `projectedOutline` casts (points, area, whether they hold the point) and the rings of their union. */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { project, worldSolids } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { unionPolygons } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🔺️polygon/🟦️.ts";
import { meshTopology, projectedOutline } from "../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";

const [file, scale, pose, view, solidId, xs, ys] = process.argv.slice(2) as string[];
const [x, y] = [Number(xs), Number(ys)];
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const state: any = evaluate(asset, { kind: "pose", pose: pose! }, { kind: "scale", scale: { denominator: Number(scale) } } as never);
const solid = (worldSolids(asset, state.bones, Number(scale)) as any[]).find((s) => s.id === solidId);
const topology = meshTopology(solid.positions, solid.indices);
const [a, b, c] = [project(view as never, 1, 0, 0), project(view as never, 0, 1, 0), project(view as never, 0, 0, 1)];
const at = (v: number) => project(view as never, solid.positions[3 * v], solid.positions[3 * v + 1], solid.positions[3 * v + 2]);
type P = { x: number; y: number };
const inside = (ring: P[]): boolean => { let odd = false; for (let i = 0, k = ring.length - 1; i < ring.length; k = i++) { const [p, q] = [ring[k]!, ring[i]!]; if (p.y > y !== q.y > y && x < ((q.x - p.x) * (y - p.y)) / (q.y - p.y) + p.x) odd = !odd; } return odd; };
const areaOf = (ring: P[]): number => ring.reduce((sum, p, i) => sum + p.x * ring[(i + 1) % ring.length]!.y - ring[(i + 1) % ring.length]!.x * p.y, 0) / 2;
console.log(`closed ${topology.closed}, ${topology.triangles} triangles`);
for (let t = 0; t < topology.triangles; t++) { const ring = [0, 1, 2].map((k) => at(solid.indices[3 * t + k])); if (inside(ring)) console.log(`triangle ${t}: area ${(areaOf(ring) * 1e6).toFixed(3)} mm² ${ring.map((p) => `${p.x.toFixed(5)},${p.y.toFixed(5)}`).join(" ")}`); }
const rings = projectedOutline(topology, solid.positions, [a.x, b.x, c.x, 0, a.y, b.y, c.y, 0]).map((ring) => Array.from({ length: ring.length / 2 }, (_, i) => ({ x: ring[2 * i]!, y: ring[2 * i + 1]! })));
console.log(`cast: ${rings.map((ring) => `${ring.length} points ${(areaOf(ring) * 1e6).toFixed(1)} mm²${inside(ring) ? " HOLDS" : ""}`).join(" | ")}`);
console.log(`union: ${unionPolygons(rings).map((ring) => `${ring.length} points ${(areaOf(ring) * 1e6).toFixed(1)} mm²${inside(ring) ? " HOLDS" : ""}`).join(" | ")}`);
if (process.argv[9] === "--json") console.log(JSON.stringify(rings.map((ring) => ring.map((p) => [p.x, p.y]))));

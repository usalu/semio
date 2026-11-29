/** 🔬️ Whether a body shape is the projection of its solids: lattice.ts <file.json> <scale> <pose> <view> <shape> [n] compares, on a lattice of n by n points (default 400) over the box of the shape, "inside the evaluated rings" with "inside a projected triangle of a named solid as the silhouette guard poses it", and prints the points that differ. */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { project, worldSolids } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const [file, scale, pose, view, id, ns] = process.argv.slice(2) as string[];
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const state: any = evaluate(asset, { kind: "pose", pose: pose! }, { kind: "scale", scale: { denominator: Number(scale) } } as never);
const evaluated = state.shapes[view!].find((s: any) => s.shape.id === id);
const rings = evaluated.rings as { x: number; y: number }[][];
const triangles: { x: number; y: number }[][] = [];
const from: string[] = [];
for (const solid of worldSolids(asset, state.bones, Number(scale)) as any[]) {
  if (!evaluated.shape.of.includes(solid.id)) continue;
  for (let t = 0; t < solid.indices.length; t += 3) { triangles.push([0, 1, 2].map((k) => project(view as never, solid.positions[3 * solid.indices[t + k]], solid.positions[3 * solid.indices[t + k] + 1], solid.positions[3 * solid.indices[t + k] + 2]))); from.push(`${solid.id}#${t / 3}`); }
}
const side = (a: any, b: any, x: number, y: number): number => (b.x - a.x) * (y - a.y) - (b.y - a.y) * (x - a.x);
const held = (x: number, y: number): number => triangles.findIndex(([a, b, c]) => { const [p, q, r] = [side(a, b, x, y), side(b, c, x, y), side(c, a, x, y)]; return (p > 0 && q > 0 && r > 0) || (p < 0 && q < 0 && r < 0); });
const painted = (x: number, y: number): boolean => { let odd = false; for (const ring of rings) for (let i = 0, k = ring.length - 1; i < ring.length; k = i++) { const [a, b] = [ring[k]!, ring[i]!]; if (a.y > y !== b.y > y && x < ((b.x - a.x) * (y - a.y)) / (b.y - a.y) + a.x) odd = !odd; } return odd; };
const all = triangles.flat();
const [x0, x1, y0, y1] = [Math.min(...all.map((p) => p.x)), Math.max(...all.map((p) => p.x)), Math.min(...all.map((p) => p.y)), Math.max(...all.map((p) => p.y))];
const n = Number(ns ?? 400);
let apart = 0;
for (let i = 0; i < n; i++) for (let j = 0; j < n; j++) {
  const [x, y] = [x0 + ((i + 0.37) / n) * (x1 - x0), y0 + ((j + 0.61) / n) * (y1 - y0)];
  const t = held(x, y);
  if (painted(x, y) !== t >= 0 && apart++ < 12) console.log(`apart at ${x.toFixed(4)} ${y.toFixed(4)}: painted ${painted(x, y)}, triangle ${t < 0 ? "none" : from[t]}`);
}
console.log(`${id} ${pose} ${view}: ${triangles.length} triangles, ${rings.length} rings, ${apart} of ${n * n} lattice points apart`);

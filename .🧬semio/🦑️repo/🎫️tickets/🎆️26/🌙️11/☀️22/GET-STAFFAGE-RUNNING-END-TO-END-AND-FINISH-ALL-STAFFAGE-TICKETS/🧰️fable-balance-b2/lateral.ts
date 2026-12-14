/** ↔️ A diagnosis, never a write: `bun lateral.ts <file.json> <scale> <clip id> <time s> [count]` evaluates one instant of a clip at a scale and prints the shapes that reach farthest to either side in the front view (x) and in the plan (y), so the shape behind a `sync-lateral` finding of the gate can be named.
 * @see ../🧰️matrix/MR/gate.ts — the gate that reports the finding */
import { readFileSync } from "node:fs";
import { evaluate } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const [file, scale, clip, time, count] = process.argv.slice(2) as string[];
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const state = evaluate(asset, { kind: "clip", clip, timeS: Number(time) } as any, { scale: { denominator: Number(scale) } } as any) as any;
for (const [view, axis] of [["front", "x"], ["plan", "y"]] as const) {
  const rows = (state.shapes[view] as any[]).map((e) => {
    const values = e.rings.flat().map((p: any) => p[axis]);
    return { id: e.shape.id, kind: e.shape.kind, bone: e.shape.bone, role: e.shape.role, min: Math.min(...values), max: Math.max(...values) };
  }).filter((r) => Number.isFinite(r.min) && r.role !== "ground");
  const n = Number(count ?? 5);
  console.log(`${view} ${axis}: ${Math.min(...rows.map((r) => r.min)).toFixed(4)} to ${Math.max(...rows.map((r) => r.max)).toFixed(4)}`);
  console.log(`  least: ${[...rows].sort((a, b) => a.min - b.min).slice(0, n).map((r) => `${r.id}@${r.bone} ${r.kind} ${r.min.toFixed(4)}`).join("; ")}`);
  console.log(`  most: ${[...rows].sort((a, b) => b.max - a.max).slice(0, n).map((r) => `${r.id}@${r.bone} ${r.kind} ${r.max.toFixed(4)}`).join("; ")}`);
}

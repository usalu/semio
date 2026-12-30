/** 🔬️ Prints the plan x and z ranges of every evaluated shape of one scale of the candidate, to compare the drawing with the solids by numbers. */
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { readFileSync } from "node:fs";

const asset = JSON.parse(readFileSync(`${import.meta.dir}/🔣️.json`, "utf8")).asset;
const scale = Number(process.argv[2] ?? 50);
const state = evaluate(asset as never, { kind: "pose", pose: "stored" } as never, { kind: "scale", scale: { denominator: scale } } as never) as never as Record<string, unknown>;
const all = state.shapes as Record<string, unknown>;
console.log("[DEBUG]", Array.isArray(all) ? "array" : Object.keys(all));
const shapes = (Array.isArray(all) ? all : (all.plan ?? all[Object.keys(all)[0]!])) as Record<string, unknown>[];
console.log("[DEBUG]", JSON.stringify(shapes[0]).slice(0, 500));
for (const entry of shapes as never as { shape: { id: string }; rings: { x: number; y: number }[][] }[]) {
  const points = entry.rings.flat();
  const xs = points.map((p) => p.x), ys = points.map((p) => p.y);
  console.log("[DEBUG]", entry.shape.id, Math.min(...xs).toFixed(3), Math.max(...xs).toFixed(3), Math.min(...ys).toFixed(3), Math.max(...ys).toFixed(3));
}

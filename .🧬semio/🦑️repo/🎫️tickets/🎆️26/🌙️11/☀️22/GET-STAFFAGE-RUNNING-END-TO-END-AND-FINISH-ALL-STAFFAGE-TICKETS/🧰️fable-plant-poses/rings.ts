/** 🔬 The evaluated outline of shapes of one view: id, kind, z, number of rings and box in metres, in paint order: bun rings.ts <asset json> <scale> <pose> <view> [id prefix] */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { depthOrder } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🧊️depth/🟦️.ts";

const [file, scale, pose, view, prefix = ""] = process.argv.slice(2) as [string, string, string, "elevation" | "front" | "plan", string?];
const asset = JSON.parse(readFileSync(file, "utf8")).asset;
const state = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: Number(scale) } } as never);
const items = state.shapes[view];
for (const index of depthOrder(state, view, items)) {
  const { shape, rings } = items[index]! as { shape: { id: string; kind: string; z: number; bone: string }; rings: { x: number; y: number }[][] };
  if (!shape.id.startsWith(prefix)) continue;
  const points = rings.flat();
  console.log(`${index} ${shape.id} ${shape.kind} ${shape.bone} z ${shape.z} rings ${rings.length} box ${[Math.min(...points.map((p) => p.x)), Math.min(...points.map((p) => p.y)), Math.max(...points.map((p) => p.x)), Math.max(...points.map((p) => p.y))].map((x) => x.toFixed(3)).join(" ")}`);
}

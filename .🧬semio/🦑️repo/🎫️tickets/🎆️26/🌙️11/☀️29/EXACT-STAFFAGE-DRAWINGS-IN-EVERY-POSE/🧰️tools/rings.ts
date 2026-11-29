/** 💍️ The rings of one evaluated shape in one pose and view: rings.ts <file.json> <scale> <pose> <view> <shape> [x y reach] prints per ring its points, signed area, perimeter and mean width (2 · area / perimeter), and, with a point, the edges of the rings within `reach` metres of it. */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const [file, scale, pose, view, id, xs, ys, rs] = process.argv.slice(2) as string[];
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const state: any = evaluate(asset, { kind: "pose", pose: pose! }, { kind: "scale", scale: { denominator: Number(scale) } } as never);
const shape = state.shapes[view!].find((s: any) => s.shape.id === id);
(shape.rings as { x: number; y: number }[][]).forEach((ring, i) => {
  let [twice, length] = [0, 0];
  ring.forEach((p, k) => { const q = ring[(k + 1) % ring.length]!; twice += p.x * q.y - q.x * p.y; length += Math.hypot(q.x - p.x, q.y - p.y); });
  console.log(`ring ${i}: ${ring.length} points, area ${(twice / 2 * 1e6).toFixed(1)} mm², perimeter ${(length * 1000).toFixed(1)} mm, mean width ${((Math.abs(twice) / length) * 1000).toFixed(3)} mm`);
  if (xs !== undefined) ring.forEach((p, k) => { const q = ring[(k + 1) % ring.length]!; if (Math.hypot(p.x - Number(xs), p.y - Number(ys)) < Number(rs)) console.log(`   ${k}: ${p.x.toFixed(5)} ${p.y.toFixed(5)} -> ${q.x.toFixed(5)} ${q.y.toFixed(5)}`); });
});

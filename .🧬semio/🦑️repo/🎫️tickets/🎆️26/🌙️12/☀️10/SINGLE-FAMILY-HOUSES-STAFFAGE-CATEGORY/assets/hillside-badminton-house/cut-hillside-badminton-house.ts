/** 🔪️ Names the drawn cut shapes of a section of the candidate next to this file that lie farthest from the cut of the volume: `bun cut-hillside-badminton-house.ts <scale> <drawing>`.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🏛️drawing/📏️agreement/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { distanceToRegion, measureCutAgreement, volumeCut } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🏛️drawing/📏️agreement/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const [scale, id] = [Number(process.argv[2]), process.argv[3]!];
const groups = volumeCut(asset, scale, id as never);
const drawing = asset.representations[String(scale)].drawings.find((d: { id: string }) => d.id === id);
const house = asset.rig.bones.find((b: { id: string }) => b.id === "house");
const rows: [number, string][] = [];
for (const shape of drawing.geometry.filter((s: { cut?: boolean }) => s.cut)) {
  const points: number[][] = shape.kind === "rect" ? [[shape.x, shape.y], [shape.x + shape.w, shape.y], [shape.x + shape.w, shape.y + shape.h], [shape.x, shape.y + shape.h]] : shape.points ?? [...String(shape.d).matchAll(/(-?[\d.]+) (-?[\d.]+)/g)].map((m) => [Number(m[1]), Number(m[2])]);
  const dense = points.flatMap((q, i) => { const r = points[(i + 1) % points.length]!; const n = Math.max(1, Math.ceil(Math.hypot(r[0]! - q[0]!, r[1]! - q[1]!) / 0.02)); return Array.from({ length: n }, (_, k) => [q[0]! + ((r[0]! - q[0]!) * k) / n, q[1]! + ((r[1]! - q[1]!) * k) / n]); });
  const far = dense.map((p) => [distanceToRegion({ x: p[0]! + (shape.bone === "site" ? 0 : house.x), y: p[1]! + (shape.bone === "site" ? 0 : house.y) } as never, groups), p] as const).sort((x, y) => y[0] - x[0])[0]!;
  rows.push([far[0], `${shape.id} ${shape.bone} ${far[0].toFixed(3)} at ${JSON.stringify(far[1])}`]);
}
for (const [, line] of rows.sort((x, y) => y[0] - x[0]).slice(0, 8)) console.log(line);
console.log(JSON.stringify(measureCutAgreement(asset, scale, id as never)).slice(0, 600));

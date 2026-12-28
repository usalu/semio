/** 🌓️ Locates where a standard view of the candidate next to this file and the projection of its body differ: `bun differ-hillside-badminton-house.ts <scale> <view> [cell m] [other scale]` prints the boxes of the differing areas in view metres; with another scale it compares the bodies of the two scales.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { drawnFor, measureView, referenceOf, worldSolids } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

type P = { x: number; y: number };
const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const [scale, view, cell] = [Number(process.argv[2]), process.argv[3]!, Number(process.argv[4] ?? 0.02)];
const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } } as never);
const solids = worldSolids(asset, state.bones as never, scale).filter((w) => w.texture !== true);
const m = measureView(asset, state as never, solids, view as never, scale, undefined, 0.2 * scale / 1000) as unknown as { filled: P[][][]; reference: P[][][]; visible: P[][][]; outlines: unknown[] };
const other = process.argv[5] === undefined ? undefined : Number(process.argv[5]);
if (other !== undefined) {
  const st = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: other } } as never);
  const so = worldSolids(asset, st.bones as never, other).filter((w) => w.texture !== true);
  m.filled = referenceOf(view as never, so, undefined, drawnFor(asset, st as never, view as never, other)).cut as never;
  m.reference = referenceOf(view as never, solids, undefined, drawnFor(asset, state as never, view as never, scale)).cut as never;
}
const all = [...m.filled, ...m.reference].flat(2);
const [x0, y0] = [Math.min(...all.map((p) => p.x)) - 4 * cell, Math.min(...all.map((p) => p.y)) - 4 * cell];
const [w, h] = [Math.ceil((Math.max(...all.map((p) => p.x)) - x0) / cell) + 4, Math.ceil((Math.max(...all.map((p) => p.y)) - y0) / cell) + 4];
const raster = (groups: P[][][]): Uint8Array => {
  const mask = new Uint8Array(w * h);
  for (const rings of groups.flatMap((g) => (g.length > 1 && !process.env.EVENODD ? g.map((r) => [r]) : [g]))) for (let j = 0; j < h; j++) {
    const y = y0 + (j + 0.5) * cell; const xs: number[] = [];
    for (const ring of rings) for (let i = 0, k = ring.length - 1; i < ring.length; k = i++) { const [a, b] = [ring[k]!, ring[i]!]; if ((a.y > y) !== (b.y > y)) xs.push(a.x + ((y - a.y) / (b.y - a.y)) * (b.x - a.x)); }
    xs.sort((p, q) => p - q);
    for (let i = 0; i + 1 < xs.length; i += 2) for (let c = Math.max(0, Math.ceil((xs[i]! - x0) / cell - 0.5)); c <= Math.min(w - 1, Math.floor((xs[i + 1]! - x0) / cell - 0.5)); c++) mask[j * w + c] = 1;
  }
  return mask;
};
const [drawn, body] = [raster(m.filled), raster(m.reference)];
const seen = new Uint8Array(w * h); const boxes: { kind: string; n: number; box: number[] }[] = [];
for (let s = 0; s < w * h; s++) {
  if (seen[s] || drawn[s] === body[s]) continue;
  const kind = drawn[s] ? "drawn only" : "body only"; const stack = [s]; seen[s] = 1; let n = 0; const b = [Infinity, Infinity, -Infinity, -Infinity];
  while (stack.length) { const q = stack.pop()!; n++; const [i, j] = [q % w, Math.floor(q / w)]; b[0] = Math.min(b[0]!, i); b[1] = Math.min(b[1]!, j); b[2] = Math.max(b[2]!, i); b[3] = Math.max(b[3]!, j);
    for (const t of [q - 1, q + 1, q - w, q + w]) if (t >= 0 && t < w * h && !seen[t] && drawn[t] !== body[t] && !!drawn[t] === !!drawn[s]) { seen[t] = 1; stack.push(t); } }
  boxes.push({ kind, n, box: [x0 + b[0]! * cell, y0 + b[1]! * cell, x0 + (b[2]! + 1) * cell, y0 + (b[3]! + 1) * cell].map((v) => Math.round(v * 100) / 100) });
}
for (const b of boxes.sort((p, q) => q.n - p.n).slice(0, 25)) console.log(b.kind, b.n, JSON.stringify(b.box));
console.log(`${boxes.length} areas, filled ${m.filled.length}, reference ${m.reference.length}, outlines ${m.outlines.length}`);

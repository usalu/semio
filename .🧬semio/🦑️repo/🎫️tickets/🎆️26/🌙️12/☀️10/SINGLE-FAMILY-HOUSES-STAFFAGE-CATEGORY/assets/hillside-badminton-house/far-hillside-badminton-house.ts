/** 📏️ Locates where the outlines of the bodies of two scales lie far apart in a view, as the cross-scale rule measures it: `bun far-hillside-badminton-house.ts <coarse> <fine> <view> [far m]` prints the boxes of the boundary cells farther than `far` from the outline of the other scale.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { Mask, agreedPockets, boundaryOf, distanceField, drawnFor, referenceOf, worldSolids } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const [coarse, fine, view, far] = [Number(process.argv[2]), Number(process.argv[3]), process.argv[4]!, Number(process.argv[5] ?? 0.2)];
const groupsOf = (scale: number) => {
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } } as never);
  const solids = worldSolids(asset, state.bones as never, scale).filter((w) => w.texture !== true);
  return referenceOf(view as never, solids, undefined, drawnFor(asset, state as never, view as never, scale)).cut;
};
const [ga, gb] = [groupsOf(coarse), groupsOf(fine)];
const all = [...ga, ...gb].flat(2); const cell = 0.02;
const box = { minX: Math.min(...all.map((p) => p.x)) - 4 * cell, minY: Math.min(...all.map((p) => p.y)) - 4 * cell, maxX: Math.max(...all.map((p) => p.x)) + 4 * cell, maxY: Math.max(...all.map((p) => p.y)) + 4 * cell };
const [a, b] = [new Mask(box, cell), new Mask(box, cell)];
for (const g of ga) a.fill(g, true);
for (const g of gb) b.fill(g, true);
a.seal(); b.seal();
const { width, height } = a;
const [fa, fb] = agreedPockets(a.cells, b.cells, width, height, 64);
const rims = [boundaryOf(fa, width, height), boundaryOf(fb, width, height)] as const;
let total = 0;
for (const [name, from, to] of [[`1:${coarse} only`, rims[0], rims[1]], [`1:${fine} only`, rims[1], rims[0]]] as const) {
  const field = distanceField(to, width, height); const seen = new Uint8Array(width * height); const boxes: { n: number; box: number[] }[] = [];
  const isFar = (k: number): boolean => from[k] === 1 && Math.sqrt(field[k]!) * cell > far;
  for (let k = 0; k < from.length; k++) if (from[k]) total++;
  for (let s = 0; s < width * height; s++) {
    if (seen[s] || !isFar(s)) continue;
    const stack = [s]; seen[s] = 1; let n = 0; const q = [Infinity, Infinity, -Infinity, -Infinity];
    while (stack.length) { const c = stack.pop()!; n++; const [i, j] = [c % width, Math.floor(c / width)]; q[0] = Math.min(q[0]!, i); q[1] = Math.min(q[1]!, j); q[2] = Math.max(q[2]!, i); q[3] = Math.max(q[3]!, j);
      for (let dj = -2; dj <= 2; dj++) for (let di = -2; di <= 2; di++) { const t = (j + dj) * width + i + di; if (i + di >= 0 && i + di < width && t >= 0 && t < width * height && !seen[t] && isFar(t)) { seen[t] = 1; stack.push(t); } } }
    boxes.push({ n, box: [box.minX + q[0]! * cell, box.minY + q[1]! * cell, box.minX + (q[2]! + 1) * cell, box.minY + (q[3]! + 1) * cell].map((v) => Math.round(v * 100) / 100) });
  }
  for (const x of boxes.sort((p, q) => q.n - p.n).slice(0, 14)) console.log(name, x.n, JSON.stringify(x.box));
}
console.log(`${total} boundary cells`);

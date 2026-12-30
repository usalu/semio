/** 🔎️ Where drawing and body differ: `bun diff.ts <candidate> <scale> <pose> <view>` lists the boxes of the differing regions; with no pose it runs the gate of prove-every-pose on the candidate. */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
const STAFFAGE = resolve(import.meta.dir, "../../../../../../../../..", "🎓️teaching/🏛️architecture/🧍️staffage");
const { Mask, measureAsset, VIEWPOINTS } = await import(join(STAFFAGE, "🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts"));
const { featureOf } = await import(join(STAFFAGE, "🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts"));
const asset = JSON.parse(readFileSync(process.argv[2]!, "utf8")).asset;
if (process.argv[3] === undefined) {
  let misses = 0;
  for (const scale of [50, 100, 200, 500]) for (const pose of asset.poses) {
    const f = featureOf(scale);
    const m = measureAsset(asset, scale, pose.id, undefined, f);
    for (const v of VIEWPOINTS) { const { iou, hausdorffM } = m.views[v]; const bad = iou < 0.92 || hausdorffM > 2 * f; if (bad) misses++; console.log(`${bad ? "MISS" : "ok  "} 1:${scale} ${pose.id} ${v}: IoU ${iou.toFixed(4)} H ${(hausdorffM * 1000).toFixed(1)} mm / ${2 * f * 1000}`); }
  }
  console.log(`${misses} misses`);
  process.exit(0);
}
const [scale, pose, view] = [Number(process.argv[3]), process.argv[4]!, process.argv[5]!];
const m = measureAsset(asset, scale, pose, undefined, featureOf(scale)).views[view];
const cell = 0.002;
const a = new Mask(m.box, cell), b = new Mask(m.box, cell);
for (const g of m.filled) a.fill(g);
for (const g of m.outlines) a.fill(g);
for (const g of m.reference) b.fill(g, true);
for (const g of m.visible ?? []) b.fill(g, true);
const [w, h] = [a.width, a.height];
const seen = new Uint8Array(w * h);
const out: string[] = [];
for (let k = 0; k < w * h; k++) {
  if (seen[k] || a.cells[k] === b.cells[k]) continue;
  const kind = a.cells[k] ? "2D only" : "3D only";
  let [x0, x1, y0, y1, n] = [Infinity, -Infinity, Infinity, -Infinity, 0];
  const stack = [k]; seen[k] = 1;
  while (stack.length) {
    const c = stack.pop()!; const [i, j] = [c % w, Math.floor(c / w)];
    n++; x0 = Math.min(x0, i); x1 = Math.max(x1, i); y0 = Math.min(y0, j); y1 = Math.max(y1, j);
    for (const [di, dj] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) { const [p, q] = [i + di!, j + dj!]; if (p < 0 || q < 0 || p >= w || q >= h) continue; const t = q * w + p; if (!seen[t] && a.cells[t] !== b.cells[t] && !!a.cells[t] === !!a.cells[k]) { seen[t] = 1; stack.push(t); } }
  }
  if (n >= 12) out.push(`${kind} ${n} cells x ${(m.box.minX + x0 * cell).toFixed(3)}..${(m.box.minX + (x1 + 1) * cell).toFixed(3)} y ${(m.box.minY + y0 * cell).toFixed(3)}..${(m.box.minY + (y1 + 1) * cell).toFixed(3)}`);
}
console.log(`1:${scale} ${pose} ${view}: IoU ${m.iou.toFixed(4)} H ${(m.hausdorffM * 1000).toFixed(1)} mm`);
console.log(out.join("\n"));

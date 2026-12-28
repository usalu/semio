/** 🔦️ Prints where the drawn standard view and the projected body of the candidate document differ by more than a tolerance (`bun where-silhouette-slope-cantilever-house.ts <scale> <view> [toleranceM]`): half-metre tiles with the count of outline cells of the drawing and of the body that have no outline of the other within the tolerance.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { featureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { measureAsset } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const [scaleText, view, toleranceText] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const measured = measureAsset(asset, Number(scaleText), asset.presentation.defaultPose, undefined, featureOf(Number(scaleText))).views[view as "elevation"];
const cell = 0.005;
const reach = Math.round(Number(toleranceText ?? 0.03) / cell);
const { minX, minY, maxX, maxY } = measured.box;
const [w, h] = [Math.ceil((maxX - minX) / cell) + 1, Math.ceil((maxY - minY) / cell) + 1];
const raster = (groups: readonly (readonly (readonly { x: number; y: number }[])[])[]): Uint8Array => {
  const mask = new Uint8Array(w * h);
  for (const rings of groups) {
    const own = new Uint8Array(w * h);
    for (let j = 0; j < h; j++) {
      const y = minY + (j + 0.5) * cell;
      const xs: number[] = [];
      for (const ring of rings) for (let k = 0; k < ring.length; k++) {
        const [a, b] = [ring[k]!, ring[(k + 1) % ring.length]!];
        if ((a.y > y) !== (b.y > y)) xs.push(a.x + ((y - a.y) / (b.y - a.y)) * (b.x - a.x));
      }
      xs.sort((p, q) => p - q);
      for (let k = 0; k + 1 < xs.length; k += 2) for (let i = Math.max(0, Math.ceil((xs[k]! - minX) / cell - 0.5)); i <= Math.min(w - 1, Math.floor((xs[k + 1]! - minX) / cell - 0.5)); i++) own[j * w + i] = 1;
    }
    for (let k = 0; k < mask.length; k++) mask[k] |= own[k]!;
  }
  return mask;
};
const [drawn, body] = [raster([...measured.filled, ...measured.outlines]), raster(measured.reference)];
const rim = (mask: Uint8Array): Uint8Array => mask.map((x, k) => (x === 1 && (k % w === 0 || k % w === w - 1 || k < w || k >= w * (h - 1) || !mask[k - 1] || !mask[k + 1] || !mask[k - w] || !mask[k + w]) ? 1 : 0));
const [rimDrawn, rimBody] = [rim(drawn), rim(body)];
const lonely = (other: Uint8Array, i: number, j: number): boolean => {
  for (let dj = -reach; dj <= reach; dj++) for (let di = -reach; di <= reach; di++) {
    const [p, q] = [i + di, j + dj];
    if (p >= 0 && q >= 0 && p < w && q < h && other[q * w + p]) return false;
  }
  return true;
};
const tiles = new Map<string, [number, number]>();
for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) {
  const k = j * w + i;
  for (const [side, own, other] of [[0, rimDrawn, rimBody], [1, rimBody, rimDrawn]] as const) {
    if (!own[k] || !lonely(other, i, j)) continue;
    const key = `${(Math.floor((minX + i * cell) * 2) / 2).toFixed(1)} ${(Math.floor((minY + j * cell) * 2) / 2).toFixed(1)}`;
    if (process.env.CELLS) console.log(side, (minX + i * cell).toFixed(3), (minY + j * cell).toFixed(3));
    const entry = tiles.get(key) ?? [0, 0];
    entry[side]++;
    tiles.set(key, entry);
  }
}
console.log(view, scaleText, "hausdorff", measured.hausdorffM, "box", minX, minY, maxX, maxY);
for (const [key, [onlyDrawn, onlyBody]] of tiles) console.log(key, "edge only drawn", onlyDrawn, "edge only body", onlyBody);

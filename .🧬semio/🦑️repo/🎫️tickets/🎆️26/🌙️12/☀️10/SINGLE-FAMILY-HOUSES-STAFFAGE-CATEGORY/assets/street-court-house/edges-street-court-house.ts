/** 🧭 Shows where the body and a standard view disagree: prints per 0.5 m tile of the view the boundary cells of the drawing and of the body that have none of the other within 5 cells, and writes a PNG (grey both, red only drawn, blue only body): `bun edges-street-court-house.ts <scale> <view> [cells] [finer scale]`; with a finer scale the body without its slender solids is compared with that of the finer scale instead of with the drawing (red only finer, blue only coarser). */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "../../../../../../../../../node_modules/sharp";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { featureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";
import { Mask, measureView, worldSolids } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const d = Number(process.argv[2]);
const view = process.argv[3] as "elevation";
const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: d } } as never);
const solids = worldSolids(asset, state.bones as never, d, "body").filter((w) => w.texture !== true);
const cells = Number(process.argv[4] ?? 6000);
const m = measureView(asset, state as never, solids, view, d, cells, undefined, 1e9);
console.log("iou", m.iou.toFixed(4), "p95", m.p95M.toFixed(4), "max", m.hausdorffM.toFixed(3), "cell", m.cell, "drawn", m.counts.drawn, "volume", m.counts.volume, "both", m.counts.both);
const raster = (groups: readonly (readonly (readonly { x: number; y: number }[])[])[]): Mask => {
  const mask = new Mask(m.box, m.cell);
  for (const g of groups) mask.fill(g as never, true);
  mask.seal();
  return mask;
};
const finer = process.argv[5] === undefined ? undefined : Number(process.argv[5]);
const stiff = (scale: number): never => worldSolids(asset, evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } } as never).bones as never, scale, "body").filter((x) => x.texture !== true) as never;
const [a, b] = [raster(finer === undefined ? ([...m.filled, ...m.outlines] as never) : (measureView(asset, state as never, stiff(finer), view, d, cells, undefined, 1e9).reference as never)), raster(finer === undefined ? (m.reference as never) : (measureView(asset, state as never, stiff(d), view, d, cells, undefined, 1e9).reference as never))] as unknown as { data?: Uint8Array; cells?: Uint8Array; width: number; height: number }[];
const bits = (k: { data?: Uint8Array; cells?: Uint8Array }): Uint8Array => (k.data ?? k.cells)!;
const [da, db, w, h] = [bits(a!), bits(b!), a!.width, a!.height];
const rgb = new Uint8Array(w * h * 3).fill(255);
for (let k = 0; k < w * h; k++) if (da[k] || db[k]) rgb.set(da[k] && db[k] ? [190, 190, 190] : da[k] ? [220, 0, 0] : [0, 0, 220], ((h - 1 - Math.floor(k / w)) * w + (k % w)) * 3);
await sharp(rgb, { raw: { width: w, height: h, channels: 3 } }).resize({ width: 3000 }).png().toFile(join(import.meta.dir, `../../perfection/🗑️generated/street-court-house/edges.s${d}.${view}.png`));
const boundary = (m: Uint8Array): Uint8Array => m.map((v, k) => (v && (!m[k - 1] || !m[k + 1] || !m[k - w] || !m[k + w]) ? 1 : 0));
const [ea, eb] = [boundary(da), boundary(db)];
const lonely = (from: Uint8Array, to: Uint8Array, reach: number): number[] => {
  const out: number[] = [];
  for (let j = reach; j < h - reach; j++) for (let i = reach; i < w - reach; i++) {
    if (!from[j * w + i]) continue;
    let near = false;
    for (let dj = -reach; dj <= reach && !near; dj++) for (let di = -reach; di <= reach; di++) if (to[(j + dj) * w + i + di]) { near = true; break; }
    if (!near) out.push(j * w + i);
  }
  return out;
};
const tiles = new Map<string, [number, number]>();
const tile = 0.5;
[lonely(ea, eb, Number(process.env.REACH ?? 5)), lonely(eb, ea, Number(process.env.REACH ?? 5))].forEach((cells, which) => {
  for (const k of cells) {
    const key = `${(Math.floor((m.box.minX + (k % w) * m.cell) / tile) * tile).toFixed(1)} ${(Math.floor((m.box.minY + Math.floor(k / w) * m.cell) / tile) * tile).toFixed(1)}`;
    const t = tiles.get(key) ?? [0, 0];
    t[which]++;
    tiles.set(key, t);
  }
});
console.log("boundary cells drawn", ea.reduce((x, y) => x + y, 0), "body", eb.reduce((x, y) => x + y, 0));
for (const [key, [drawn, body]] of [...tiles].sort((p, q) => q[1][0] + q[1][1] - p[1][0] - p[1][1]).slice(0, 30)) console.log(key, "lonely drawn edge", drawn, "lonely body edge", body);
const only = new Map<string, [number, number]>();
for (let k = 0; k < w * h; k++) if (da[k] !== db[k]) {
  const key = `${(Math.floor((m.box.minX + (k % w) * m.cell) * 4) / 4).toFixed(2)} ${(Math.floor((m.box.minY + Math.floor(k / w) * m.cell) * 4) / 4).toFixed(2)}`;
  const t = only.get(key) ?? [0, 0];
  t[da[k] ? 0 : 1]++;
  only.set(key, t);
}
for (const [key, [drawn, body]] of [...only].sort((p, q) => q[1][0] + q[1][1] - p[1][0] - p[1][1]).slice(0, 14)) console.log(key, "only drawn", drawn, "only body", body);
const far: [number, number, number, string][] = [];
for (let k = 0; k < w * h; k++) if (da[k] !== db[k]) {
  const other = da[k] ? db : da;
  const [i, j] = [k % w, Math.floor(k / w)];
  let best = 99;
  for (let dj = -8; dj <= 8; dj++) for (let di = -8; di <= 8; di++) if (other[(j + dj) * w + i + di]) best = Math.min(best, Math.hypot(di, dj));
  far.push([best * m.cell, m.box.minX + i * m.cell, m.box.minY + j * m.cell, da[k] ? "drawn" : "body"]);
}
for (const [dist, x, y, side] of far.sort((p, q) => q[0] - p[0]).slice(0, 8)) console.log("far", side, dist.toFixed(4), x.toFixed(3), y.toFixed(3));

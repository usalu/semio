/** 🎯 Where a measured view disagrees most: rasterises the drawing (filled shapes and member-width strokes) and the reference of the silhouette guard (the projected volume, for a section the cut faces and what stays visible) on the guard's grid and lists the boundary cells farthest from the other boundary, clustered, with the side they lie on and their position in metres.
 * Usage: `bun worst.ts <slug> <scale> <pose> <view> [--top 8] [--file <asset document json>] [--svg <out.svg> [--window x0,y0,x1,y1]]`; the SVG overlays the volume (blue) and the drawing (red) in the window (metres, default the whole view).
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts */
import { readFileSync, writeFileSync } from "node:fs";
import type { Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { Mask, agreedPockets, boundaryOf, boundsOf, comparisonCell, distanceField, measureAsset, type Group, type Viewpoint } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const args = process.argv.slice(2);
const option = (name: string): string | undefined => (args.includes(name) ? args[args.indexOf(name) + 1] : undefined);
const [slug, scaleText, pose, view] = args as [string, string, string, Viewpoint];
const file = option("--file");
const asset = file ? (JSON.parse(readFileSync(file, "utf8")).asset as Asset) : ((await readStreamedAsset((await assetPathsFromFiles()).find((e) => e.folder === slug)!)) as { asset: Asset }).asset;
const scale = Number(scaleText);
const feature = featureOf(scale);
const m = measureAsset(asset, scale, pose, undefined, feature).views[view];
const groups: readonly Group[] = [...m.reference, ...m.visible, ...m.filled, ...m.outlines];
const box = { minX: Infinity, minY: Infinity, maxX: -Infinity, maxY: -Infinity };
for (const g of groups) {
  const b = boundsOf(g);
  box.minX = Math.min(box.minX, b[0]);
  box.maxX = Math.max(box.maxX, b[1]);
  box.minY = Math.min(box.minY, b[2]);
  box.maxY = Math.max(box.maxY, b[3]);
}
const cell = comparisonCell(feature, Math.max(box.maxX - box.minX, box.maxY - box.minY));
const frame = { minX: box.minX - 2 * cell, minY: box.minY - 2 * cell, maxX: box.maxX + 2 * cell, maxY: box.maxY + 2 * cell };
const volume = new Mask(frame, cell);
for (const g of m.reference) volume.fill(g, true);
for (const g of m.section ? m.visible : []) volume.fill(g, true);
volume.seal();
const drawn = new Mask(frame, cell);
for (const g of [...m.filled, ...m.outlines]) drawn.fill(g);
const { width, height } = volume;
const [a, b] = agreedPockets(drawn.cells, volume.cells, width, height, (4 * feature / cell) ** 2);
const [ba, bb] = [boundaryOf(a, width, height), boundaryOf(b, width, height)];
const found: { side: string; d: number; x: number; y: number }[] = [];
for (const [side, from, to] of [["drawing", ba, bb], ["volume", bb, ba]] as const) {
  const field = distanceField(to, width, height);
  for (let k = 0; k < from.length; k++) if (from[k] && field[k]! > 0) found.push({ side, d: Math.sqrt(field[k]!) * cell, x: frame.minX + ((k % width) + 0.5) * cell, y: frame.minY + (Math.floor(k / width) + 0.5) * cell });
}
found.sort((p, q) => q.d - p.d);
const top = Number(option("--top") ?? 8);
const clusters: typeof found = [];
for (const p of found) {
  if (clusters.length >= top) break;
  if (clusters.some((c) => c.side === p.side && Math.hypot(c.x - p.x, c.y - p.y) < 6 * feature)) continue;
  clusters.push(p);
}
console.log(`${slug} 1:${scale} ${pose} ${view}: iou ${m.iou.toFixed(4)} recall ${m.recall.toFixed(3)} precision ${m.precision.toFixed(3)} hausdorff ${m.hausdorffM.toFixed(4)} bound ${(2 * feature).toFixed(4)} section ${m.section} cell ${cell.toFixed(5)}`);
for (const c of clusters) console.log(`  ${c.d > 2 * feature ? "MISS" : "ok  "} ${c.d.toFixed(4)} m: ${c.side} edge at x ${c.x.toFixed(4)} y ${c.y.toFixed(4)} has no ${c.side === "drawing" ? "volume" : "drawing"} edge near`);
const svg = option("--svg");
if (svg) {
  const [x0, y0, x1, y1] = (option("--window") ?? `${box.minX},${box.minY},${box.maxX},${box.maxY}`).split(",").map(Number) as [number, number, number, number];
  const path = (g: Group): string => g.map((ring) => `M ${ring.map((q) => `${q.x.toFixed(4)} ${(-q.y).toFixed(4)}`).join(" L ")} Z`).join(" ");
  const layer = (gs: readonly Group[], colour: string): string => `<g opacity="0.5">${gs.map((g) => `<path d="${path(g)}" fill="${colour}" fill-rule="evenodd"/>`).join("")}</g>`;
  writeFileSync(svg, `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${x0} ${-y1} ${x1 - x0} ${y1 - y0}" width="1400"><rect x="${x0}" y="${-y1}" width="${x1 - x0}" height="${y1 - y0}" fill="white"/>${layer([...m.reference, ...(m.section ? m.visible : [])], "#0044ff")}${layer([...m.filled, ...m.outlines], "#ff2200")}</svg>`);
}

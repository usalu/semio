/** 🔍️ Overlays the projected volume (blue) and the drawing (red) of measured views of one asset, finds where their boundaries are farthest apart and writes the whole view and a close-up of the worst spot as PNG: `bun overlay.ts <slug> "<scale> <pose> <view>"...`.
 * Output: `../🗑️generated/fable-silhouette/<slug>.s<scale>.<pose>.<view>[.zoom].png`; one line per view with IoU, Hausdorff distance and the worst spots (x, y in metres, which side lacks the other).
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts */
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import sharp from "../../../../../../../../node_modules/sharp";
import type { Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { Mask, boundaryOf, measureAsset, type Group, type Viewpoint } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const [slug, ...jobs] = process.argv.slice(2);
const out = join(import.meta.dir, "../🗑️generated/fable-silhouette");
mkdirSync(out, { recursive: true });
const entries = await assetPathsFromFiles();
const { asset } = (await readStreamedAsset(entries.find((e) => e.folder === slug)!)) as { asset: Asset };
const path = (groups: readonly Group[]): string => groups.map((g) => g.map((ring) => `M ${ring.map((p) => `${p.x.toFixed(5)} ${(-p.y).toFixed(5)}`).join(" L ")} Z`).join(" ")).join(" ");
const layer = (groups: readonly Group[], colour: string): string => `<g opacity="0.5">${groups.map((g) => `<path d="${path([g])}" fill="${colour}" fill-rule="evenodd"/>`).join("")}</g>`;
const measures = new Map<string, ReturnType<typeof measureAsset>>();
for (const job of jobs) {
  const [scaleText, pose, view] = job.split(" ") as [string, string, Viewpoint];
  const scale = Number(scaleText);
  const feature = featureOf(scale);
  const key = `${scale} ${pose}`;
  if (!measures.has(key)) measures.set(key, measureAsset(asset, scale, pose, undefined, feature));
  const m = measures.get(key)!.views[view];
  const [volume, drawn] = [new Mask(m.box, m.cell), new Mask(m.box, m.cell)];
  for (const g of m.reference) volume.fill(g);
  for (const g of [...m.filled, ...m.outlines]) drawn.fill(g);
  const { width, height } = volume;
  const spots: { x: number; y: number; d: number; lacks: string }[] = [];
  for (const [from, to, lacks] of [[drawn, volume, "volume"], [volume, drawn, "drawing"]] as const) {
    const [a, b] = [boundaryOf(from.cells, width, height), boundaryOf(to.cells, width, height)];
    const target: number[] = [];
    for (let k = 0; k < b.length; k++) if (b[k]) target.push(k);
    for (let k = 0; k < a.length; k++) {
      if (!a[k]) continue;
      const [i, j] = [k % width, Math.floor(k / width)];
      let best = Infinity;
      for (const t of target) {
        const d = (t % width - i) ** 2 + (Math.floor(t / width) - j) ** 2;
        if (d < best) best = d;
      }
      const d = Math.sqrt(best) * m.cell;
      if (d > feature) spots.push({ x: m.box.minX + (i + 0.5) * m.cell, y: m.box.minY + (j + 0.5) * m.cell, d, lacks });
    }
  }
  spots.sort((p, q) => q.d - p.d);
  const clusters: typeof spots = [];
  for (const s of spots) if (!clusters.some((c) => Math.hypot(c.x - s.x, c.y - s.y) < 6 * feature)) clusters.push(s);
  const marks = clusters.slice(0, 8).map((c) => `<circle cx="${c.x}" cy="${-c.y}" r="${3 * feature}" fill="none" stroke="${c.lacks === "volume" ? "#ff2200" : "#0044ff"}" stroke-width="${feature / 4}"/>`).join("");
  const body = `${layer(m.reference, "#0044ff")}${layer([...m.filled, ...m.outlines], "#ff2200")}${marks}`;
  const { minX, minY, maxX, maxY } = m.box;
  const write = async (x: number, y: number, w: number, h: number, name: string): Promise<void> => {
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${x} ${y} ${w} ${h}" width="200mm" height="${(200 * h) / w}mm"><rect x="${x}" y="${y}" width="${w}" height="${h}" fill="white"/>${body}</svg>`;
    await sharp(Buffer.from(svg), { density: 254 }).resize(2000, 1500, { fit: "inside" }).png().toFile(join(out, name));
  };
  const stem = `${slug}.s${scale}.${pose}.${view}`;
  await write(minX, -maxY, maxX - minX, maxY - minY, `${stem}.png`);
  const worst = clusters[0];
  if (worst !== undefined) await write(worst.x - 20 * feature, -worst.y - 15 * feature, 40 * feature, 30 * feature, `${stem}.zoom.png`);
  console.log(`${stem}: iou ${m.iou.toFixed(4)} hausdorff ${m.hausdorffM.toFixed(4)} limit ${(2 * feature).toFixed(4)} cell ${m.cell.toFixed(5)} box ${minX.toFixed(3)},${minY.toFixed(3)}..${maxX.toFixed(3)},${maxY.toFixed(3)} | ${clusters.slice(0, 8).map((c) => `(${c.x.toFixed(3)}, ${c.y.toFixed(3)}) ${c.d.toFixed(4)} lacks ${c.lacks}`).join("; ")}`);
}

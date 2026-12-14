/** 🔍️ Writes the overlay of one measured view as SVG: the projected volume in blue, the drawing (filled shapes and member-width strokes) in red, agreement in purple.
 * Usage: `repo tools exec bun -- diag.ts <slug> <scale> <pose> <view> <out.svg>` */
import { writeFileSync } from "node:fs";
import type { Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { measureAsset, type Group, type Viewpoint } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const [slug, scaleText, pose, view, out] = process.argv.slice(2) as [string, string, string, Viewpoint, string];
const entries = await assetPathsFromFiles();
const { asset } = (await readStreamedAsset(entries.find((e) => e.folder === slug)!)) as { asset: Asset };
const scale = Number(scaleText);
const m = measureAsset(asset, scale, pose, undefined, featureOf(scale)).views[view];
const path = (groups: readonly Group[]): string => groups.map((g) => g.map((ring) => `M ${ring.map((p) => `${p.x.toFixed(4)} ${(-p.y).toFixed(4)}`).join(" L ")} Z`).join(" ")).join(" ");
const { minX, minY, maxX, maxY } = m.box;
const layer = (groups: readonly Group[], colour: string): string => `<g opacity="0.5">${groups.map((g) => `<path d="${path([g])}" fill="${colour}" fill-rule="evenodd"/>`).join("")}</g>`;
writeFileSync(out, `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${minX} ${-maxY} ${maxX - minX} ${maxY - minY}" width="1600"><rect x="${minX}" y="${-maxY}" width="${maxX - minX}" height="${maxY - minY}" fill="white"/>${layer(m.reference, "#0044ff")}${layer([...m.filled, ...m.outlines], "#ff2200")}</svg>`);
console.log(`${slug} 1:${scale} ${pose} ${view}: iou ${m.iou.toFixed(5)} recall ${m.recall.toFixed(3)} precision ${m.precision.toFixed(3)} hausdorff ${m.hausdorffM.toFixed(4)} section ${m.section} shapes ${m.shapes} open strokes ${m.openStrokes}`);

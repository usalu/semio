/** 🌓️ Worker manga-b: the rest silhouette of the styled body against the styled drawing, edge by edge in rig coordinates (for rigs whose rest pose is not grounded, where `look.ts` cannot compare the heights).
 *
 * Run: `<bun> b-sil.ts <category>/<slug>` (reads the catalog rendition).
 */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { evaluate } = await import(join(S, "🔨️modules/🧮️evaluation/🟦️.ts"));
const { restBounds } = await import(join(S, "🔨️modules/🧊️volume/📦️bounds/🟦️.ts"));
const path = process.argv[2]!;
const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", path, "🔣️.json"), "utf8")).asset;
const rendition = JSON.parse(readFileSync(join(S, "🗂️catalog", path, "🎭️styles/manga/🔣️.json"), "utf8")).rendition;
for (const scale of Object.keys(rendition.representations)) {
  const denominator = Number(scale);
  const derived = { ...asset, representations: { ...asset.representations, [scale]: { ...asset.representations[scale], geometry: rendition.representations[scale].geometry } } };
  const zero = { ...derived, poses: [...derived.poses, { ...derived.poses[0], id: "zero-rest", bones: {}, root: { x: 0, y: 0, angleDeg: 0 }, loads: [], ground: undefined, contacts: undefined }] };
  const state = evaluate(zero, { kind: "pose", pose: "zero-rest" }, { kind: "scale", scale: { denominator } });
  const box = (view: string): number[] => {
    const points = state.shapes[view].filter((s: any) => s.shape.role !== "ground").flatMap((s: any) => s.rings.flat());
    return [Math.min(...points.map((p: any) => p.x)), Math.max(...points.map((p: any) => p.x)), Math.min(...points.map((p: any) => p.y)), Math.max(...points.map((p: any) => p.y))];
  };
  const b = restBounds(asset, rendition.volumes[scale].body, denominator);
  const lift = box("elevation")[2]! - b.min[1];
  const worst = (two: number[], lo: number[], hi: number[]): string => (Math.max(Math.abs(two[0]! - lo[0]!) / (hi[0]! - lo[0]!), Math.abs(two[1]! - hi[0]!) / (hi[0]! - lo[0]!), Math.abs(two[2]! - lo[1]!) / (hi[1]! - lo[1]!), Math.abs(two[3]! - hi[1]!) / (hi[1]! - lo[1]!)) * 100).toFixed(1);
  console.log(`1:${scale} rest silhouette 3D vs 2D: elevation ${worst(box("elevation"), [b.min[2], b.min[1] + lift], [b.max[2], b.max[1] + lift])} %, front ${worst(box("front"), [b.min[0], b.min[1] + lift], [b.max[0], b.max[1] + lift])} %, plan ${worst(box("plan"), [b.min[2], b.min[0]], [b.max[2], b.max[0]])} %`);
}

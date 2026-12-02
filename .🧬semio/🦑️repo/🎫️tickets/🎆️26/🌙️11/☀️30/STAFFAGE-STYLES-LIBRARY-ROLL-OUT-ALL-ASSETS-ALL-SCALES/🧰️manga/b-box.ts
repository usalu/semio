/** 📏️ Worker manga-b: the box of every view of a draft rendition against the realistic one, edge by edge, at every scale of the draft, in the default pose or in every pose and at clip instants (`--poses`).
 *
 * Run: `<bun> b-box.ts <category>/<slug> [--poses]` (reads `../🗑️generated/manga/b-draft/<slug>.json`, or the catalog file with `--catalog`).
 */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { evaluate } = await import(join(S, "🔨️modules/🧮️evaluation/🟦️.ts"));
const path = process.argv[2]!;
const slug = path.split("/")[1]!;
const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", path, "🔣️.json"), "utf8")).asset;
const file = process.argv.includes("--catalog") ? join(S, "🗂️catalog", path, "🎭️styles/manga/🔣️.json") : join(HERE, "../🗑️generated/manga/b-draft", `${slug}.json`);
const rendition = JSON.parse(readFileSync(file, "utf8")).rendition;
const box = (state: any, view: string): number[] => {
  const points = state.shapes[view].filter((s: any) => s.shape.role !== "ground").flatMap((s: any) => s.rings.flat());
  return [Math.min(...points.map((p: any) => p.x)), Math.max(...points.map((p: any) => p.x)), Math.min(...points.map((p: any) => p.y)), Math.max(...points.map((p: any) => p.y))];
};
const queries: any[] = [{ kind: "pose", pose: asset.presentation.defaultPose }];
if (process.argv.includes("--poses")) {
  for (const pose of asset.poses.slice(0, 6)) if (pose.id !== asset.presentation.defaultPose) queries.push({ kind: "pose", pose: pose.id });
  for (const clip of asset.clips) queries.push({ kind: "clip", clip: clip.id, timeS: 0.4 });
}
for (const scale of Object.keys(rendition.representations)) {
  const denominator = Number(scale);
  const derived = { ...asset, representations: { ...asset.representations, [scale]: { ...asset.representations[scale], geometry: rendition.representations[scale].geometry } } };
  for (const query of queries) {
    const selector = { kind: "scale", scale: { denominator } };
    let line = `1:${scale} ${query.pose ?? `${query.clip}@${query.timeS}`}:`;
    try {
      const real = evaluate(asset, query, selector);
      const styled = evaluate(derived, query, selector);
      for (const view of ["elevation", "front", "plan"]) {
        const a = box(styled, view), b = box(real, view);
        const w = b[1]! - b[0]!, h = b[3]! - b[2]!;
        const d = [(a[0]! - b[0]!) / w, (a[1]! - b[1]!) / w, (a[2]! - b[2]!) / h, (a[3]! - b[3]!) / h].map((v) => (v * 100).toFixed(1));
        line += ` ${view} x0 ${d[0]} x1 ${d[1]} y0 ${d[2]} y1 ${d[3]} |`;
      }
    } catch (error) {
      line += ` ERROR ${(error as Error).message.slice(0, 200)}`;
    }
    console.log(line);
  }
}

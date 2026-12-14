/** 🩻️ Names what lies at a spot of a measured view: the volume solids whose projection covers or passes near the point and the drawn shapes that cover or pass near it: `bun probe.ts <slug> "<scale> <pose> <view> <x> <y> [radius]"...` (metres in the view, as `overlay.ts` prints them).
 * @see ./overlay.ts */
import type { Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { distanceToTriangle, project, worldSolids, type Point, type Viewpoint } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const [slug, ...jobs] = process.argv.slice(2);
const entries = await assetPathsFromFiles();
const { asset } = (await readStreamedAsset(entries.find((e) => e.folder === slug)!)) as { asset: Asset };
const inside = (p: Point, rings: readonly (readonly Point[])[]): boolean => {
  let odd = false;
  for (const ring of rings)
    for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
      const [a, b] = [ring[i]!, ring[j]!];
      if (a.y > p.y !== b.y > p.y && p.x < ((b.x - a.x) * (p.y - a.y)) / (b.y - a.y) + a.x) odd = !odd;
    }
  return odd;
};
const toSegment = (p: Point, a: Point, b: Point): number => {
  const [dx, dy] = [b.x - a.x, b.y - a.y];
  const t = Math.max(0, Math.min(1, ((p.x - a.x) * dx + (p.y - a.y) * dy) / (dx * dx + dy * dy || 1)));
  return Math.hypot(p.x - a.x - t * dx, p.y - a.y - t * dy);
};
for (const job of jobs) {
  const [scaleText, pose, view, xText, yText, radiusText] = job.split(" ") as [string, string, Viewpoint, string, string, string?];
  const [scale, p, radius] = [Number(scaleText), { x: Number(xText), y: Number(yText) }, Number(radiusText ?? 0.02)];
  const state = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: scale } });
  const lines: string[] = [];
  for (const w of worldSolids(asset, state.bones as never, scale)) {
    let best = Infinity;
    let [minX, minY, maxX, maxY] = [Infinity, Infinity, -Infinity, -Infinity];
    for (let t = 0; t < w.indices.length; t += 3) {
      const tri = [0, 1, 2].map((k) => project(view, w.positions[w.indices[t + k]! * 3]!, w.positions[w.indices[t + k]! * 3 + 1]!, w.positions[w.indices[t + k]! * 3 + 2]!)) as [Point, Point, Point];
      for (const q of tri) [minX, minY, maxX, maxY] = [Math.min(minX, q.x), Math.min(minY, q.y), Math.max(maxX, q.x), Math.max(maxY, q.y)];
      best = Math.min(best, distanceToTriangle(p, tri));
    }
    if (best <= radius) lines.push(`  volume  ${w.id} (bone ${w.bone}) ${best === 0 ? "covers" : `${best.toFixed(4)} away`}, box ${minX.toFixed(3)},${minY.toFixed(3)}..${maxX.toFixed(3)},${maxY.toFixed(3)}`);
  }
  for (const s of state.shapes[view] as readonly { shape: { id: string; kind: string; role: string; bone?: string }; rings: readonly (readonly Point[])[] }[]) {
    if (s.rings.length === 0) continue;
    let best = Infinity;
    let [minX, minY, maxX, maxY] = [Infinity, Infinity, -Infinity, -Infinity];
    for (const ring of s.rings)
      for (let i = 0; i < ring.length; i++) {
        const [a, b] = [ring[i]!, ring[(i + 1) % ring.length]!];
        [minX, minY, maxX, maxY] = [Math.min(minX, a.x), Math.min(minY, a.y), Math.max(maxX, a.x), Math.max(maxY, a.y)];
        best = Math.min(best, toSegment(p, a, b));
      }
    const covers = inside(p, s.rings);
    if (covers || best <= radius) lines.push(`  drawing ${s.shape.id} (${s.shape.kind}, ${s.shape.role}, bone ${s.shape.bone}) ${covers ? "covers, edge" : "edge"} ${best.toFixed(4)} away, box ${minX.toFixed(3)},${minY.toFixed(3)}..${maxX.toFixed(3)},${maxY.toFixed(3)}`);
  }
  console.log(`${slug} 1:${scale} ${pose} ${view} at (${p.x}, ${p.y}) within ${radius}:\n${lines.join("\n")}`);
}

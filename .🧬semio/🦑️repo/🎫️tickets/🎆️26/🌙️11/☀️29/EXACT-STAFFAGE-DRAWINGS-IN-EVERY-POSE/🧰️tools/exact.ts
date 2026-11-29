/** 🎯️ Whether every `body` shape of an asset is the projection of its solids in every pose: exact.ts <id | file.json> [--scales 50,100] [--n 96] compares, per authored scale, pose that is no key pose, view and body shape, on a lattice of n by n points over the box of the solids, "inside the evaluated rings (even-odd)" with "inside a projected triangle of a named solid as the silhouette guard poses it" and prints one `EXACT` line per scale with the points that differ (and the worst shapes). A point that differs while a point 20 micrometres beside it, on any of the four sides, agrees lies in a sliver thinner than 40 micrometres, below the 10 micrometres at which the polygon union joins outlines on either side; such points are counted apart as `slivers`. The rings are read row by row and the triangles from a grid of buckets, so the whole catalog entry is a matter of seconds. */
import { parseArgs } from "node:util";
import { readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { project, worldSolids } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const { values, positionals } = parseArgs({ allowPositionals: true, options: { scales: { type: "string" }, n: { type: "string" } } });
const n = Number(values.n ?? 96);
const GRID = 48;
const BESIDE = [[2e-5, 0], [-2e-5, 0], [0, 2e-5], [0, -2e-5]] as const;
const painted = (rings: readonly (readonly { x: number; y: number }[])[], x: number, y: number): boolean => {
  let odd = false;
  for (const ring of rings) for (let i = 0, k = ring.length - 1; i < ring.length; k = i++) { const [a, b] = [ring[k]!, ring[i]!]; if (a.y > y !== b.y > y && x < ((b.x - a.x) * (y - a.y)) / (b.y - a.y) + a.x) odd = !odd; }
  return odd;
};
for (const target of positionals) {
  const asset = readDoc(target).doc.asset;
  for (const scale of (values.scales ?? "50,100,200,500").split(",").map(Number)) {
    if (asset.representations[String(scale)]?.status !== "authored" || asset.volumes[String(scale)]?.status !== "authored") continue;
    let [apart, points, shapes, slivers] = [0, 0, 0, 0];
    const worst: { where: string; apart: number }[] = [];
    const started = performance.now();
    for (const pose of asset.poses.filter((p: { key?: boolean }) => p.key !== true)) {
      const state: any = evaluate(asset, { kind: "pose", pose: pose.id }, { kind: "scale", scale: { denominator: scale } } as never);
      const solids = new Map((worldSolids(asset, state.bones, scale) as any[]).map((solid) => [solid.id, solid]));
      for (const view of ["elevation", "front", "plan"] as const)
        for (const evaluated of state.shapes[view]) {
          if (evaluated.shape.kind !== "body") continue;
          shapes++;
          const triangles: number[] = [];
          for (const id of evaluated.shape.of) {
            const solid = solids.get(id)!;
            for (let t = 0; t < solid.indices.length; t++) { const p = project(view, solid.positions[3 * solid.indices[t]], solid.positions[3 * solid.indices[t] + 1], solid.positions[3 * solid.indices[t] + 2]); triangles.push(p.x, p.y); }
          }
          let [x0, x1, y0, y1] = [Infinity, -Infinity, Infinity, -Infinity];
          for (let i = 0; i < triangles.length; i += 2) { x0 = Math.min(x0, triangles[i]!); x1 = Math.max(x1, triangles[i]!); y0 = Math.min(y0, triangles[i + 1]!); y1 = Math.max(y1, triangles[i + 1]!); }
          const buckets: number[][] = Array.from({ length: GRID * GRID }, () => []);
          const cell = (v: number, lo: number, hi: number): number => Math.min(GRID - 1, Math.max(0, Math.floor(((v - lo) / (hi - lo || 1)) * GRID)));
          for (let t = 0; t < triangles.length; t += 6) {
            const [ax, ay, bx, by, cx, cy] = triangles.slice(t, t + 6) as [number, number, number, number, number, number];
            for (let i = cell(Math.min(ax, bx, cx), x0, x1); i <= cell(Math.max(ax, bx, cx), x0, x1); i++) for (let j = cell(Math.min(ay, by, cy), y0, y1); j <= cell(Math.max(ay, by, cy), y0, y1); j++) buckets[i * GRID + j]!.push(t);
          }
          const held = (x: number, y: number): boolean => buckets[cell(x, x0, x1) * GRID + cell(y, y0, y1)]!.some((t) => {
            const [ax, ay, bx, by, cx, cy] = [triangles[t]!, triangles[t + 1]!, triangles[t + 2]!, triangles[t + 3]!, triangles[t + 4]!, triangles[t + 5]!];
            const [p, q, r] = [(bx - ax) * (y - ay) - (by - ay) * (x - ax), (cx - bx) * (y - by) - (cy - by) * (x - bx), (ax - cx) * (y - cy) - (ay - cy) * (x - cx)];
            return (p > 0 && q > 0 && r > 0) || (p < 0 && q < 0 && r < 0);
          });
          let mine = 0;
          for (let j = 0; j < n; j++) {
            const y = y0 + ((j + 0.61) / n) * (y1 - y0);
            const crossings: number[] = [];
            for (const ring of evaluated.rings as { x: number; y: number }[][]) for (let i = 0, k = ring.length - 1; i < ring.length; k = i++) { const [a, b] = [ring[k]!, ring[i]!]; if (a.y > y !== b.y > y) crossings.push(((b.x - a.x) * (y - a.y)) / (b.y - a.y) + a.x); }
            crossings.sort((p, q) => p - q);
            for (let i = 0; i < n; i++) {
              const x = x0 + ((i + 0.37) / n) * (x1 - x0);
              let before = 0;
              while (before < crossings.length && crossings[before]! < x) before++;
              if ((before % 2 === 1) === held(x, y)) continue;
              if (BESIDE.some(([dx, dy]) => painted(evaluated.rings, x + dx, y + dy) === held(x + dx, y + dy))) slivers++;
              else mine++;
            }
          }
          points += n * n;
          apart += mine;
          if (mine > 0) worst.push({ where: `${pose.id} ${view} ${evaluated.shape.id}`, apart: mine });
        }
    }
    worst.sort((p, q) => q.apart - p.apart);
    console.log(`EXACT ${asset.id} 1:${scale}: ${apart} of ${points} lattice points apart (and ${slivers} in slivers thinner than 40 micrometres) over ${shapes} drawn body shapes (${((performance.now() - started) / 1000).toFixed(0)} s)${worst.length === 0 ? "" : `; worst ${worst.slice(0, 4).map((w) => `${w.where} ${w.apart}`).join(", ")}`}`);
  }
}

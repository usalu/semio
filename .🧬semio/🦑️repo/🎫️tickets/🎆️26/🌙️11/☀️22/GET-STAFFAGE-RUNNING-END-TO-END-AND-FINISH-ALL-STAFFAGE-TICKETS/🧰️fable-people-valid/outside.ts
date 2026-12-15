/** 🦴️ How far each structure solid lies outside the projected body in the default pose: `bun outside.ts <asset document json> <scale> <id pattern> [body pattern]` prints per matching solid and view the largest distance of its vertices from the body's projection (0 inside), in mm, and the vertex in the frame of the solid's bone; supports are left out as in the rule, `MIN=<mm>` hides smaller distances.
 * @see ../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { VIEWPOINTS, distanceToTriangle, project, worldSolids, type Point } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const [file, scaleText, pattern, bodyPattern] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const d = Number(scaleText);
const state = evaluate(asset, { kind: "pose", pose: process.env.POSE ?? asset.presentation.defaultPose }, asset.representations[`${d}`]?.status === "authored" ? { kind: "scale", scale: { denominator: d } } : undefined);
const body = worldSolids(asset, state.bones, d, "body");
const supports = new Set(asset.volumes[`${d}`].structure.filter((s: { part: string }) => s.part === "support").map((s: { id: string }) => s.id));
const members = worldSolids(asset, state.bones, d, "structure", body).filter((w) => new RegExp(pattern!).test(w.id) && !supports.has(w.id));
const CELL = 0.01;
const near = body.filter((w) => new RegExp(bodyPattern ?? ".").test(w.id));
for (const view of VIEWPOINTS) {
  const faces: (readonly [Point, Point, Point])[] = [];
  for (const w of near) for (let i = 0; i < w.indices.length; i += 3) faces.push([0, 1, 2].map((k) => { const n = w.indices[i + k]!; return project(view, w.positions[3 * n]!, w.positions[3 * n + 1]!, w.positions[3 * n + 2]!); }) as unknown as readonly [Point, Point, Point]);
  const grid = new Map<string, (readonly [Point, Point, Point])[]>();
  for (const t of faces) for (let i = Math.floor(Math.min(t[0].x, t[1].x, t[2].x) / CELL); i <= Math.floor(Math.max(t[0].x, t[1].x, t[2].x) / CELL); i++) for (let j = Math.floor(Math.min(t[0].y, t[1].y, t[2].y) / CELL); j <= Math.floor(Math.max(t[0].y, t[1].y, t[2].y) / CELL); j++) { const key = `${i}:${j}`; const cell = grid.get(key); if (cell) cell.push(t); else grid.set(key, [t]); }
  for (const w of members) {
    let worst = 0;
    let where = [0, 0, 0];
    for (let n = 0; n < w.positions.length / 3; n++) {
      const p = project(view, w.positions[3 * n]!, w.positions[3 * n + 1]!, w.positions[3 * n + 2]!);
      let best = Infinity;
      const [ci, cj] = [Math.floor(p.x / CELL), Math.floor(p.y / CELL)];
      for (let ring = 0; ring < 64 && best > (ring - 1) * CELL && best > 0; ring++) for (let i = ci - ring; i <= ci + ring; i++) for (let j = cj - ring; j <= cj + ring; j++) {
        if (Math.max(Math.abs(i - ci), Math.abs(j - cj)) !== ring) continue;
        for (const t of grid.get(`${i}:${j}`) ?? []) { best = Math.min(best, distanceToTriangle(p, t)); if (best === 0) break; }
      }
      if (best > worst) { worst = best; where = [w.positions[3 * n]!, w.positions[3 * n + 1]!, w.positions[3 * n + 2]!]; }
    }
    const frame = state.bones[w.bone!]?.frame as { o: { x: number; y: number; z: number }; u: { x: number; y: number; z: number }; v: { x: number; y: number; z: number }; w: { x: number; y: number; z: number } } | undefined;
    const local = frame === undefined ? where : (["u", "v", "w"] as const).map((k) => (where[0]! - frame.o.x) * frame[k].x + (where[1]! - frame.o.y) * frame[k].y + (where[2]! - frame.o.z) * frame[k].z);
    if (worst > Number(process.env.MIN ?? 0.5) / 1000) console.log(`${view} ${w.id}: ${(worst * 1000).toFixed(1)} mm at [${local.map((c) => c.toFixed(4)).join(", ")}] of ${w.bone}`);
  }
}

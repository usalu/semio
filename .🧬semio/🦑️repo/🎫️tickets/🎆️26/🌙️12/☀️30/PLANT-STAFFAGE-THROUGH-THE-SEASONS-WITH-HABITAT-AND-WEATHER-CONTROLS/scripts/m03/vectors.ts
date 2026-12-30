/** 🧫️ Language-agnostic vectors of m03's wood reading for `check.py`: `node vectors.ts <out.json>` writes, for wood solids of the lime (sliced tubes) and the horse chestnut (ring tubes), the world vertices and the axis `tubeAxis` reads from them.
 * @see ./check.py — the same axes from numpy */
import { writeFileSync } from "node:fs";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { readPlant, type Vec } from "../kit/🟦️.ts";
import { tubeAxis } from "./lib.ts";

const cases: unknown[] = [];
for (const [id, picks] of [["small-leaved-lime", ["ld2", "lw1a", "w1-b1", "w1-b2-t1", "fol-w1", "e1-b3"]], ["horse-chestnut", ["t1-1", "br-t2-1-1", "tw-011", "t4-2"]]] as const) {
  const plant = readPlant(id);
  const body = (plant.asset.volumes["50"] as { body: readonly VolumeSolid[] }).body;
  for (const pick of picks) {
    const solid = body.find((s) => s.id === pick)!;
    if (solid.kind !== "polyhedron") continue;
    const frame = plant.frames[solid.bone]!;
    const vertices = solid.vertices.map((v) => [0, 1, 2].map((k) => frame.o[k]! + frame.u[k]! * v[0] + frame.v[k]! * v[1] + frame.w[k]! * v[2]) as unknown as Vec);
    cases.push({ asset: id, solid: pick, vertices, axis: tubeAxis(solid, frame) });
  }
}
writeFileSync(process.argv[2]!, JSON.stringify({ cases }));
console.log(process.argv[2], cases.length, "cases");

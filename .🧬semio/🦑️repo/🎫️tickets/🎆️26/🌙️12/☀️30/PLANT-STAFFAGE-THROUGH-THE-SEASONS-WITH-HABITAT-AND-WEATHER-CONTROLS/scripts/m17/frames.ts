/** 🔭️ Prints the rest frames and the boxes of the solids of a plant at a scale in the world: `node frames.ts <asset> [scale] [id prefix]`. */
import { measureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧊️solids/🟦️.ts";
import { qualityOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import { readPlant, world, type Vec } from "../kit/🟦️.ts";
const [id, scale = "50", prefix = ""] = process.argv.slice(2);
const plant = readPlant(id!);
const f = (p: readonly number[]): string => p.map((x) => x.toFixed(3)).join(" ");
for (const [bone, frame] of Object.entries(plant.frames)) console.log("bone", bone.padEnd(16), "o", f(frame.o), "u", f(frame.u), "v", f(frame.v), "w", f(frame.w));
const volume = plant.asset.volumes[scale as "50"];
if (volume.status === "authored") for (const solid of volume.body.filter((s) => s.id.startsWith(prefix)).slice(0, 80)) {
  const m = measureOf(solid, qualityOf(plant.asset));
  const frame = plant.frames[solid.bone]!;
  const corners = [0, 1, 2, 3, 4, 5, 6, 7].map((k) => world(frame, [k & 1 ? m.hi[0] : m.lo[0], k & 2 ? m.hi[1] : m.lo[1], k & 4 ? m.hi[2] : m.lo[2]] as Vec));
  const lo = [0, 1, 2].map((d) => Math.min(...corners.map((c) => c[d]!)));
  const hi = [0, 1, 2].map((d) => Math.max(...corners.map((c) => c[d]!)));
  console.log("solid", solid.id.padEnd(18), solid.kind.padEnd(10), solid.bone.padEnd(14), solid.material.padEnd(16), "centre", f(world(frame, m.centre as Vec)), "base", f(world(frame, m.base as Vec)), "box", f(lo), "..", f(hi));
}

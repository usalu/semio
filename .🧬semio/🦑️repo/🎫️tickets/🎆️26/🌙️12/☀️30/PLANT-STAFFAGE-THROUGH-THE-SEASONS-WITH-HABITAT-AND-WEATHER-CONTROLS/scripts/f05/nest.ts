/** 🪆️ How the crown masses of a plant nest: `node nest.ts <asset> <scale> <core id pattern>` prints for every mass that is no core how deep its centre lies in the nearest core of its bone (0 centre, 1 surface) and how far the cores lie from the wood.
 * @see ../kit/🟦️.ts — the kit */
import { depthIn, len, readPlant, sub, type Scale } from "../kit/🟦️.ts";
const plant = readPlant(process.argv[2]!);
const level = plant.levels[Number(process.argv[3]) as Scale];
const core = new RegExp(process.argv[4]!, "u");
const cores = level.masses.filter((m) => core.test(m.id));
const depths = level.masses.filter((m) => !core.test(m.id)).map((m) => ({ id: m.id, depth: Math.min(...cores.filter((c) => c.bone === m.bone).map((c) => depthIn(c, m.centre)), 99) }));
console.log("cores", cores.length, "lobes", depths.length, "inside", depths.filter((d) => d.depth < 1).length, "worst", depths.sort((a, b) => b.depth - a.depth).slice(0, 8).map((d) => `${d.id} ${d.depth.toFixed(2)}`).join(", "));
for (const c of cores.slice(0, 400)) {
  let best = Infinity;
  for (const w of level.wood) for (let i = 0; i < w.path.length - 1; i++) for (let k = 0; k <= 10; k++) { const p = [0, 1, 2].map((d) => w.path[i]![d]! + ((w.path[i + 1]![d]! - w.path[i]![d]!) * k) / 10) as unknown as [number, number, number]; best = Math.min(best, depthIn(c, p)); }
  if (best > 0.5) console.log("core off wood", c.id, best.toFixed(2), len(sub(c.centre, [0, 0, 0])).toFixed(1));
}

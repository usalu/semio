/** 🔬️ Prints the true centre lines of the polyhedron wood of the Japanese maple: `node probe3.ts [scale]`. */
import { readPlant, type Scale } from "../kit/🟦️.ts";
import { tubed } from "../m01/lib.ts";
const plant = tubed(readPlant("japanese-maple"));
const s = Number(process.argv[2] ?? 50) as Scale;
const f = (v: readonly number[]) => v.map((x) => x.toFixed(2)).join(",");
for (const w of plant.levels[s].wood) console.log(w.id.padEnd(16), w.bone.padEnd(12), w.path.length, "r", w.radii[0]!.toFixed(3), "→", w.radii.at(-1)!.toFixed(3), "from", f(w.path[0]!), "to", f(w.path.at(-1)!));

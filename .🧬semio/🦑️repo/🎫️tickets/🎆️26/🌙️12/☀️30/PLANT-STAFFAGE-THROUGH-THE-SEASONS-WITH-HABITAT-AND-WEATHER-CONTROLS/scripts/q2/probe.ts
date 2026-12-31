/** 🔎️ probe.ts <asset> [scale]: wood axes and crown masses of a plant as the kit reads them (ids, bones, sizes, places).
 * @see ../kit/🟦️.ts — the kit */
import { readPlant, type Scale } from "../kit/🟦️.ts";
import { tubed } from "../m01/lib.ts";
const plant = tubed(readPlant(process.argv[2]!));
const scale = Number(process.argv[3] ?? 50) as Scale;
const level = plant.levels[scale];
const f = (n: number): string => n.toFixed(2);
console.log("crown", plant.crown.centre.map(f).join(" "), "radius", f(plant.crown.radius), "base", f(plant.crown.base), "top", f(plant.crown.top));
for (const w of level.wood) console.log("wood", w.id, w.bone, w.material, "from", w.path[0]!.map(f).join(","), "to", w.path.at(-1)!.map(f).join(","), "r", f(w.radii[0]!), f(w.radii.at(-1)!), "n", w.path.length);
for (const m of level.masses) console.log("mass", m.id, m.bone, m.material, "at", m.centre.map(f).join(","), "radii", m.radii.map(f).join(","));

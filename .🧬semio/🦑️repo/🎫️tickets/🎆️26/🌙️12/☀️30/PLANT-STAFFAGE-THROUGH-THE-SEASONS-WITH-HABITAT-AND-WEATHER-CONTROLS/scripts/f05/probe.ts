/** 🔎️ Lists the wood axes and crown masses of a plant at a scale: `node probe.ts <asset> [scale]`.
 * @see ../kit/🟦️.ts — the kit */
import { readPlant, type Scale } from "../kit/🟦️.ts";
const plant = readPlant(process.argv[2]!);
const level = plant.levels[Number(process.argv[3] ?? 50) as Scale];
const f = (n: number): string => n.toFixed(2);
console.log("crown", JSON.stringify(plant.crown));
for (const w of level.wood) console.log("wood", w.id, w.bone, w.material, w.path.length, `[${w.path[0]!.map(f)}] → [${w.path.at(-1)!.map(f)}]`, "r", f(w.radii[0]!), f(w.radii.at(-1)!));
for (const m of level.masses) console.log("mass", m.id, m.bone, m.material, `[${m.centre.map(f)}]`, "r", m.radii.map(f).join(" "));

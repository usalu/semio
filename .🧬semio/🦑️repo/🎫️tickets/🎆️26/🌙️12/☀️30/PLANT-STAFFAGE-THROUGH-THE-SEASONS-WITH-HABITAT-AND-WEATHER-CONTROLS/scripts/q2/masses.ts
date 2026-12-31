/** 🔎️ masses.ts <asset> [scale]: the wood axes and crown masses of a plant at one scale (id, bone, material, centre, radii), to plan a season by.
 * @see ../kit/🟦️.ts — the kit */
import { readPlant, type Scale } from "../kit/🟦️.ts";
const plant = readPlant(process.argv[2]!);
const scale = Number(process.argv[3] ?? 50) as Scale;
const f = (n: number) => n.toFixed(2);
console.log("crown", plant.crown.centre.map(f).join(" "), "r", f(plant.crown.radius), "base", f(plant.crown.base), "top", f(plant.crown.top));
for (const w of plant.levels[scale].wood) console.log("wood", w.id, w.bone, w.material, w.path.length, "from", w.path[0]!.map(f).join(" "), "to", w.path.at(-1)!.map(f).join(" "), "r", f(w.radii[0]!), f(w.radii.at(-1)!));
for (const m of plant.levels[scale].masses) console.log("mass", m.id, m.bone, m.material, "c", m.centre.map(f).join(" "), "r", m.radii.map(f).join(" "));
const kinds: Record<string, number> = {};
for (const s of (plant.asset.volumes as any)[scale].body) kinds[`${s.kind} ${s.material}`] = (kinds[`${s.kind} ${s.material}`] ?? 0) + 1;
console.log(kinds);

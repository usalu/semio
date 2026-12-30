/** 🔎️ Prints wood axes and crown masses of a plant at a scale: `node probe.ts <asset> [scale]`.
 * @see ../kit/🟦️.ts — the kit */
import { readPlant, type Scale } from "../kit/🟦️.ts";
const plant = readPlant(process.argv[2]!);
const scale = Number(process.argv[3] ?? 50) as Scale;
const f = (v: readonly number[]) => v.map((x) => x.toFixed(2)).join(",");
console.log("crown", JSON.stringify(plant.crown), "bones", Object.keys(plant.frames).length);
for (const w of plant.levels[scale].wood) console.log("W", w.id, w.bone, w.material, f(w.path[0]!), "→", f(w.path[w.path.length - 1]!), "r", f(w.radii.length > 2 ? [w.radii[0]!, w.radii[w.radii.length - 1]!] : w.radii), "n", w.path.length);
for (const m of plant.levels[scale].masses) console.log("M", m.id, m.bone, m.material, f(m.centre), "r", f(m.radii));
console.log("poses", (plant.asset.poses as any[]).map((p) => `${p.id}:${p.title.en}`).join("; "), "default", JSON.stringify((plant.asset as any).presentation?.defaultPose ?? (plant.asset as any).defaultPose));

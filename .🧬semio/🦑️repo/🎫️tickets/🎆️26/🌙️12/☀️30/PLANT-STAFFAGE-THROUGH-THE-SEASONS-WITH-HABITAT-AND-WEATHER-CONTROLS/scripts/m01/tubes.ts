/** 🔬️ Prints the centre lines read from the polyhedron wood of a plant: `node tubes.ts <asset> [scale] [id-prefix]`. */
import { readPlant, type Scale } from "../kit/🟦️.ts";
import { tubed } from "./lib.ts";
const p = tubed(readPlant(process.argv[2]!));
const s = Number(process.argv[3] ?? 50) as Scale;
const f = (v: readonly number[]) => v.map((x) => x.toFixed(1)).join(",");
const ws = p.levels[s].wood.filter((w) => w.id.startsWith(process.argv[4] ?? ""));
for (const w of ws.filter((_, i) => i % Math.ceil(ws.length / 45) === 0)) console.log(w.id.padEnd(22), w.bone.padEnd(12), "n", w.path.length, "r", w.radii[0]!.toFixed(3), "→", w.radii.at(-1)!.toFixed(3), "max", Math.max(...w.radii).toFixed(3), "from", f(w.path[0]!), "to", f(w.path.at(-1)!));

/** 🔎️ Prints the wood of a plant read as tubes: `node probe2.ts <asset> [scale]`. */
import { readTubes } from "./lib.ts";
import { readPlant, type Scale } from "../kit/🟦️.ts";
const s = Number(process.argv[3] ?? 50) as Scale;
const plant = readTubes(process.argv[2]!);
const raw = readPlant(process.argv[2]!);
for (const [i, w] of plant.levels[s].wood.entries()) console.log(w.id, w.bone, w.material, w === raw.levels[s].wood[i] ? "RAW" : "tube", "n", w.path.length, "r", w.radii[0]!.toFixed(3), "→", w.radii.at(-1)!.toFixed(3), "from", w.path[0]!.map((x) => x.toFixed(2)).join(","), "to", w.path.at(-1)!.map((x) => x.toFixed(2)).join(","));

/** 🔎️ probe.ts <asset>: the wood and the crown masses of a plant at 1:50, to decide tissues and sets. */
import { readPlant } from "../kit/🟦️.ts";
const plant = readPlant(process.argv[2]!);
const level = plant.levels[50];
console.log("crown", plant.crown, "wood", level.wood.length, "masses", level.masses.length);
console.log(level.wood.map((w) => `${w.id}(${w.material} r${w.radii[0]!.toFixed(2)}-${w.radii.at(-1)!.toFixed(3)})`).join(" "));
console.log(level.masses.map((m) => `${m.id}[${m.material} ${m.centre.map((c) => c.toFixed(1)).join(",")} r${m.radii.map((c) => c.toFixed(1)).join("/")}]`).join(" "));
for (const s of [100, 200, 500] as const) console.log(s, plant.levels[s].wood.length, plant.levels[s].masses.length, plant.levels[s].masses.slice(0, 12).map((m) => m.id).join(" "));

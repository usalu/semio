/** 🔎️ Prints the wood axes, crown masses and other solids of a plant at a scale as the kit reads them: `node probe.ts <asset> [scale] [wood,materials] [foliage,materials]`. */
import { readPlant, type Scale } from "../kit/🟦️.ts";
const [id, scaleText, wood, foliage] = process.argv.slice(2);
const plant = readPlant(id!, { ...(wood ? { wood: wood.split(",") } : {}), ...(foliage ? { foliage: foliage.split(",") } : {}) });
const scale = Number(scaleText ?? 50) as Scale;
const f = (n: number): string => n.toFixed(2);
console.log("crown", plant.crown);
const level = plant.levels[scale];
for (const w of level.wood) console.log("wood", w.id, w.bone, w.material, "n", w.path.length, "from", w.path[0]!.map(f).join(","), "to", w.path.at(-1)!.map(f).join(","), "r", w.radii[0]!.toFixed(3), w.radii.at(-1)!.toFixed(3));
for (const m of level.masses) console.log("mass", m.id, m.bone, m.material, "c", m.centre.map(f).join(","), "r", m.radii.map(f).join("x"));
const volume = plant.asset.volumes[`${scale}`];
if (volume.status === "authored") for (const s of volume.body.filter((b) => !level.wood.some((w) => w.id === b.id) && !level.masses.some((m) => m.id === b.id)).slice(0, 12)) console.log("other", JSON.stringify(s).slice(0, 420));

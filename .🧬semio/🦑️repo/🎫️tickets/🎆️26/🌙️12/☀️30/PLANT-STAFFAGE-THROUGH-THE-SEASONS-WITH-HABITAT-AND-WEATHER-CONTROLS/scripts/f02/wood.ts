/** 🪵️ Wood ends of a plant: `node wood.ts <asset> [scale]` prints every wood axis with its length, base and end radius and end point. */
import { readPlant, type Scale } from "../kit/🟦️.ts";
const plant = readPlant(process.argv[2]!);
for (const w of plant.levels[Number(process.argv[3] ?? 50) as Scale].wood) {
  const L = w.path.slice(1).reduce((s, p, i) => s + Math.hypot(p[0] - w.path[i]![0], p[1] - w.path[i]![1], p[2] - w.path[i]![2]), 0);
  console.log(w.id.padEnd(14), w.bone.padEnd(12), w.material.padEnd(18), "L", L.toFixed(2), "r", w.radii[0]!.toFixed(3), "→", w.radii.at(-1)!.toFixed(3), "end", w.path.at(-1)!.map((x) => x.toFixed(2)).join(","));
}

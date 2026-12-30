/** 🫧️ masses.ts <asset> [scale] [foliage materials, comma separated]: the crown masses of a plant as the kit reads them (id, material, world centre, radii), highest first. */
import { readPlant, type Scale } from "../kit/🟦️.ts";
const [id, scale = "50", foliage] = process.argv.slice(2) as [string, string?, string?];
const plant = readPlant(id, foliage === undefined ? {} : { foliage: foliage.split(",") });
console.log("crown", plant.crown);
for (const m of [...plant.levels[Number(scale) as Scale].masses].sort((a, b) => b.centre[1] - a.centre[1])) console.log(m.id, m.material, m.centre.map((v) => v.toFixed(2)).join(" "), m.radii.map((v) => v.toFixed(2)).join(" "));

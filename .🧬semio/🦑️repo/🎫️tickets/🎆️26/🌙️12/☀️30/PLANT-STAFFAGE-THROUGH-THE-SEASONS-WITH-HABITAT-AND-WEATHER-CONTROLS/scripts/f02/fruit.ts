/** 🍎️ The authored fruit of a plant: `node fruit.ts <asset> <material>` prints per scale how many fruit solids the asset has, their size, and how many lie proud of every crown mass (visible) or buried. */
import { depthIn, readPlant, SCALES } from "../kit/🟦️.ts";
import { authored } from "../m07/lib.ts";
const [id, material, ...groups] = process.argv.slice(2);
const plant = readPlant(id!, groups.length > 0 ? { foliage: groups } : {});
for (const s of SCALES) {
  const sites = authored(plant, s, material!);
  const depth = sites.map((site) => Math.min(...plant.levels[s].masses.map((m) => depthIn(m, site.p))));
  console.log(`1:${s}`, sites.length, "fruit, radius", sites[0]?.r.toFixed(3), "outside", depth.filter((d) => d >= 1).length, "skin", depth.filter((d) => d >= 0.85 && d < 1).length, "buried", depth.filter((d) => d < 0.85).length, "height", Math.min(...sites.map((x) => x.p[1])).toFixed(1), "to", Math.max(...sites.map((x) => x.p[1])).toFixed(1));
}

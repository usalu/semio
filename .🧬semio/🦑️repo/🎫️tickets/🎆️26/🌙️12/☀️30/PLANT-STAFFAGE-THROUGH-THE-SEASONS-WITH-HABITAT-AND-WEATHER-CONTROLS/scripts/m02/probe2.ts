/** 🔬️ Prints the id families of the crown masses of a plant with their height range and size: `node probe2.ts <asset>`. */
import { readPlant, SCALES } from "../kit/🟦️.ts";
const plant = readPlant(process.argv[2]!);
console.log(process.argv[2], "crown", JSON.stringify(plant.crown, (_, v) => (typeof v === "number" ? +v.toFixed(2) : v)), "poses", plant.asset.poses.map((p) => p.id).join(","), "default", plant.asset.presentation.defaultPose);
console.log("materials", plant.asset.materials.map((m) => m.id).join(","), "| regions", JSON.stringify((plant.asset.thermal as unknown as { regions: { id: string; kind: string; material?: string }[] }).regions.map((r) => `${r.id}:${r.kind}`)));
for (const s of SCALES) {
  const fam = new Map<string, { n: number; lo: number; hi: number; r: number; rad: number }>();
  for (const m of plant.levels[s].masses) {
    const k = `${m.material}:${m.id.replace(/-?[0-9]+$/, "")}`;
    const f = fam.get(k) ?? { n: 0, lo: 99, hi: -99, r: 0, rad: 0 };
    fam.set(k, { n: f.n + 1, lo: Math.min(f.lo, m.centre[1]), hi: Math.max(f.hi, m.centre[1]), r: f.r + Math.max(...m.radii), rad: f.rad + Math.hypot(m.centre[0], m.centre[2]) });
  }
  console.log(`1:${s}`, "wood", plant.levels[s].wood.length, [...fam].map(([k, f]) => `${k}×${f.n} y${f.lo.toFixed(1)}..${f.hi.toFixed(1)} size${(f.r / f.n).toFixed(2)} rad${(f.rad / f.n).toFixed(1)}`).join("\n     "));
}

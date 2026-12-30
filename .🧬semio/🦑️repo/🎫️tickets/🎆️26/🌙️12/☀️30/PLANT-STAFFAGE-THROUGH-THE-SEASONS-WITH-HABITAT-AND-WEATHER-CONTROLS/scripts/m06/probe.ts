/** 🔎️ Prints what a plant is made of: `node probe.ts <asset>`. */
import { readPlant, SCALES } from "../kit/🟦️.ts";
const plant = readPlant(process.argv[2]!);
const a = plant.asset as any;
console.log(a.summary ?? a.title, a.dimensions, "poses", Object.keys(a.poses ?? {}), "default", a.defaultPose);
console.log("materials", a.materials.map((m: any) => m.id).join(", "));
console.log("regions", a.thermal.regions.map((r: any) => `${r.id}:${r.kind}:${r.material}`).join(", "));
console.log("crown", plant.crown, "bones", Object.keys(plant.frames).length);
for (const s of SCALES) {
  const v = a.volumes[`${s}`];
  const body = v.status === "authored" ? v.body : [];
  const by: Record<string, number> = {};
  for (const b of body) { const k = `${b.material}/${b.kind}/${b.id.replace(/[-_]?\d+.*$/u, "")}/${b.role ?? ""}`; by[k] = (by[k] ?? 0) + 1; }
  console.log(`1:${s}`, v.status, body.length, by);
}
if (process.argv[3]) {
  const l = plant.levels[50];
  for (const w of l.wood) console.log("W", w.id, w.bone, w.path.length, w.path[0]!.map((x) => x.toFixed(2)).join(","), "→", w.path.at(-1)!.map((x) => x.toFixed(2)).join(","), "r", w.radii[0]!.toFixed(3), w.radii.at(-1)!.toFixed(3));
  for (const m of l.masses) console.log("M", m.id, m.bone, m.material, m.centre.map((x) => x.toFixed(2)).join(","), m.radii.map((x) => x.toFixed(2)).join(","));
}

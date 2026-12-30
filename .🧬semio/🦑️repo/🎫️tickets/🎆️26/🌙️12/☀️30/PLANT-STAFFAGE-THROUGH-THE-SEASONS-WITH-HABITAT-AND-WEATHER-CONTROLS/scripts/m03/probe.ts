/** 🔎️ Prints wood, masses, materials, poses and solid kinds of a plant per scale: `node probe.ts <asset>`. */
import { readPlant, SCALES } from "../kit/🟦️.ts";
const plant = readPlant(process.argv[2]!);
const a = plant.asset as any;
console.log(a.id, a.dimensions, "crown", plant.crown, "poses", Object.keys(a.poses ?? {}), "default", a.presentation?.defaultPose);
console.log("summary", JSON.stringify(a.summary ?? a.description ?? a.title));
console.log("materials", (a.materials ?? []).map((m: any) => m.id).join(", "));
console.log("bones", Object.keys(plant.frames).length);
for (const s of SCALES) {
  const v = a.volumes[`${s}`];
  const l = plant.levels[s];
  const by: Record<string, number> = {};
  for (const b of v.body ?? []) by[`${b.material}/${b.kind}/${b.id.replace(/[-0-9]+$/g, "").replace(/-[0-9]+-/g, "-")}`] = (by[`${b.material}/${b.kind}/${b.id.replace(/[-0-9]+$/g, "").replace(/-[0-9]+-/g, "-")}`] ?? 0) + 1;
  console.log(`--- 1:${s}`, v.status, "body", v.body?.length, "wood", l.wood.length, "masses", l.masses.length);
  console.log(by);
  if (s === 50 || process.argv[3]) {
    for (const w of l.wood) console.log("  W", w.id, w.bone, w.material, "n", w.path.length, "r", w.radii[0]!.toFixed(3), "→", w.radii.at(-1)!.toFixed(3), "from", w.path[0]!.map((x) => x.toFixed(2)).join(","), "to", w.path.at(-1)!.map((x) => x.toFixed(2)).join(","));
    const rs = l.masses.map((m) => Math.max(...m.radii)); rs.sort((x, y) => x - y);
    console.log("  mass maxR quantiles", [0, 0.25, 0.5, 0.75, 1].map((q) => rs[Math.min(rs.length - 1, Math.floor(q * rs.length))]?.toFixed(2)).join(" "));
    const mm: Record<string, number> = {}; for (const m of l.masses) mm[`${m.material}/${m.id.replace(/[-0-9]+$/g, "")}`] = (mm[`${m.material}/${m.id.replace(/[-0-9]+$/g, "")}`] ?? 0) + 1; console.log("  masses", mm);
  }
}

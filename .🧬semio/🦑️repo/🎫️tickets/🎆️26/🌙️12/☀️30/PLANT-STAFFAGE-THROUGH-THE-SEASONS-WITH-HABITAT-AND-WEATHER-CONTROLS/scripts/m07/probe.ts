/** 🔎️ Prints what a plant is made of: `node probe.ts <asset>`. */
import { readPlant, SCALES } from "../kit/🟦️.ts";
const plant = readPlant(process.argv[2]!);
const a = plant.asset as any;
console.log("keys", Object.keys(a));
console.log("summary", JSON.stringify(a.summary ?? a.title));
console.log("poses", JSON.stringify(Object.keys(a.poses ?? {})), "default", a.defaultPose ?? a.pose);
console.log("materials", (a.materials ?? []).map((m: any) => `${m.id}:${m.colour ?? ""}`).join(" "));
console.log("crown", JSON.stringify(plant.crown));
for (const s of SCALES) {
  const l = plant.levels[s];
  console.log(`1:${s} wood ${l.wood.length} masses ${l.masses.length} ids ${l.ids.size}`);
  if (s === 50) {
    for (const w of l.wood) console.log("  W", w.id, w.bone, w.material, w.path.length, w.path[0]!.map((x) => x.toFixed(2)).join(","), "→", w.path.at(-1)!.map((x) => x.toFixed(2)).join(","), "r", w.radii[0]!.toFixed(3), w.radii.at(-1)!.toFixed(3));
    const by: Record<string, number> = {};
    for (const m of l.masses) by[`${m.material} ${m.id.replace(/[-0-9]+$/, "")} r~${(Math.max(...m.radii)).toFixed(1)}`] = (by[`${m.material} ${m.id.replace(/[-0-9]+$/, "")} r~${(Math.max(...m.radii)).toFixed(1)}`] ?? 0) + 1;
    console.log(by);
  }
}

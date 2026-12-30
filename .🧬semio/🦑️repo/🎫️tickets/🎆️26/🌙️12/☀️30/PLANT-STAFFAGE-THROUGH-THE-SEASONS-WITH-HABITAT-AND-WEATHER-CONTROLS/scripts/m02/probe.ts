/** 🔎️ Prints wood, masses and crown of a plant per scale: `node probe.ts <asset>`. */
import { readPlant, SCALES } from "../kit/🟦️.ts";
const plant = readPlant(process.argv[2]!);
console.log("crown", JSON.stringify(plant.crown, (_, v) => (typeof v === "number" ? +v.toFixed(2) : v)));
for (const s of SCALES) {
  const l = plant.levels[s];
  const by = (xs: readonly { id: string; material: string }[]) => Object.entries(xs.reduce<Record<string, number>>((a, x) => ({ ...a, [`${x.material}:${x.id.replace(/[-0-9]+$/, "").replace(/-[0-9]+-?/g, "-")}`]: (a[`${x.material}:${x.id.replace(/[-0-9]+$/, "").replace(/-[0-9]+-?/g, "-")}`] ?? 0) + 1 }), {})).map(([k, n]) => `${k}×${n}`).join(" ");
  console.log(`1:${s} wood ${l.wood.length}: ${by(l.wood)}\n   masses ${l.masses.length}: ${by(l.masses)}`);
  if (s === 50 || s === 500) for (const w of l.wood) console.log("   ", w.id, w.bone, w.material, w.path.length, "r", w.radii[0]!.toFixed(3), "→", w.radii.at(-1)!.toFixed(3), "from", w.path[0]!.map((x) => x.toFixed(1)).join(","), "to", w.path.at(-1)!.map((x) => x.toFixed(1)).join(","));
  if (s === 50) console.log("   mass radii", l.masses.slice(0, 400).map((m) => `${m.id}:${m.radii.map((r) => r.toFixed(2)).join("/")}@${m.centre.map((x) => x.toFixed(1)).join(",")}`).join(" | ").slice(0, 3000));
}

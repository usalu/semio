/** 🎛️ Counts what a habit grows: `node tune.ts <asset> <scale> '<json habit overrides>'…` prints branches, total length and the share of crown masses that hold a branch end. */
import { depthIn, grow, readPlant, type Habit, type Scale } from "../kit/🟦️.ts";
const [id, scaleText, ...variants] = process.argv.slice(2);
const plant = readPlant(id!);
const base: Habit = { seed: id!, spacingM: 0.5, stepM: 0.17, killM: 0.4, light: 0.04, hostRadiusM: 0.125, tipRadiusM: 0.004, tip: "straight", lofts: 400, minLengthM: 0.3 };
for (const v of variants) {
  const habit = { ...base, ...(JSON.parse(v) as Partial<Habit>) };
  const t0 = Date.now();
  const twigs = grow(plant, Number(scaleText) as Scale, habit, { from: (w) => !w.id.startsWith("root") && w.id !== "knot" });
  const masses = plant.levels[Number(scaleText) as Scale].masses;
  const held = masses.filter((m) => twigs.some((t) => t.path.some((p) => depthIn(m, p) < 0.8))).length;
  console.log(v, "→", twigs.length, "twigs", twigs.reduce((s, t) => s + t.lengthM, 0).toFixed(0), "m", `masses held ${held}/${masses.length}`, "orders", [1, 2, 3, 4, 5].map((o) => twigs.filter((t) => t.order === o).length).join("/"), `${Date.now() - t0} ms`);
}

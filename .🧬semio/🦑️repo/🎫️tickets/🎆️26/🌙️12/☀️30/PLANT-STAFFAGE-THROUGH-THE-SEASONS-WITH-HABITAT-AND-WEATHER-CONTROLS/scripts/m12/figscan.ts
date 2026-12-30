/** 🔭️ Counts the branches the kit grows in the fig for a few habits per scale: `node figscan.ts`. */
import { grow, readPlant, type Habit, type Scale } from "../kit/🟦️.ts";
const plant = readPlant("fig-tree");
const base: Habit = { seed: "fig", spacingM: 0.56, stepM: 0.2, killM: 0.46, inertia: 0.72, light: 0.22, hostRadiusM: 0.09, tipRadiusM: 0.0065, maxLengthM: 2.4, reachM: 1.5, coneDeg: 70, slender: 22, lateralShare: 0.66, tip: "upturned", tipLift: 0.2, tipShare: 0.5, lofts: 400, minLengthM: 0.3 };
const tries: [Scale, Partial<Habit>][] = JSON.parse(process.argv[2]!);
for (const [scale, more] of tries) {
  const t = grow(plant, scale, { ...base, ...more });
  const reachX = Math.max(...t.flatMap((x) => x.path.map((p) => Math.hypot(p[0], p[2]))));
  const top = Math.max(...t.flatMap((x) => x.path.map((p) => p[1])));
  console.log(scale, JSON.stringify(more), "twigs", t.length, "orders", [1, 2, 3, 4].map((o) => t.filter((x) => x.order === o).length).join("/"), "reach", reachX.toFixed(2), "top", top.toFixed(2), "meanLen", (t.reduce((s, x) => s + x.lengthM, 0) / Math.max(1, t.length)).toFixed(2));
}

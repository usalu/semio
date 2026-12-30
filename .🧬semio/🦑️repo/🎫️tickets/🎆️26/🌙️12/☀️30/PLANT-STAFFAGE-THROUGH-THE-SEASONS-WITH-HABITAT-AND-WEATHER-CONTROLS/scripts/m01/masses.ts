/** 🍃️ Prints where the crown masses of a plant lie by id group: `node masses.ts <asset> [scale] [chars of the id that form a group]`. */
import { exposure, readPlant, type Scale } from "../kit/🟦️.ts";
const p = readPlant(process.argv[2]!);
const s = Number(process.argv[3] ?? 50) as Scale;
const n = Number(process.argv[4] ?? 6);
const groups = new Map<string, { y: number[]; r: number[]; e: number[]; mat: Set<string>; bones: Set<string> }>();
for (const m of p.levels[s].masses) {
  const g = groups.get(m.id.slice(0, n)) ?? { y: [], r: [], e: [], mat: new Set(), bones: new Set() };
  g.y.push(m.centre[1]); g.r.push(Math.hypot(m.centre[0] - p.crown.centre[0], m.centre[2] - p.crown.centre[2])); g.e.push(exposure(p, m.centre)); g.mat.add(m.material); g.bones.add(m.bone);
  groups.set(m.id.slice(0, n), g);
}
const mm = (v: number[]) => `${Math.min(...v).toFixed(1)}..${Math.max(...v).toFixed(1)}`;
for (const [k, g] of groups) console.log(k.padEnd(n + 2), String(g.y.length).padStart(4), "y", mm(g.y), "r", mm(g.r), "exposure", mm(g.e), [...g.mat].join(","), "bones", [...g.bones].slice(0, 6).join(","));

/** 🔎️ How the candles and sticks of the horse chestnut sit: distance of every candle foot to the nearest wood, of every stick end to the nearest mass centre. */
import { depthIn, len, sub, type Vec } from "../kit/🟦️.ts";
import { readTubes, tubeAxis } from "./lib.ts";
const plant = readTubes("horse-chestnut");
const l = plant.levels[50];
const body = (plant.asset.volumes["50"] as any).body as any[];
const near = (p: Vec): [number, string] => { let best: [number, string] = [9, ""]; for (const w of l.wood) for (let i = 1; i < w.path.length; i++) { const a = w.path[i - 1]!, b = w.path[i]!; const ab = sub(b, a); const t = Math.max(0, Math.min(1, ((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1] + (p[2] - a[2]) * ab[2]) / (len(ab) ** 2))); const d = len(sub(p, [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t])); if (d < best[0]) best = [d, w.id]; } return best; };
const ds: number[] = [];
for (const c of body.filter((b) => b.material === "chestnut-candle")) { const a = tubeAxis(c, plant.frames[c.bone]!)!; const [d, id] = near(a.path[0]!); ds.push(d); if (ds.length < 6) console.log(c.id, c.bone, "foot", a.path[0]!.map((x) => x.toFixed(2)), "top", a.path.at(-1)!.map((x) => x.toFixed(2)), "r", a.radii.map((r) => r.toFixed(3)).join(","), "nearest wood", d.toFixed(3), id); }
ds.sort((a, b) => a - b); console.log("candle foot to wood: median", ds[32]!.toFixed(3), "max", ds.at(-1)!.toFixed(3));
const es = l.wood.filter((w) => w.id.startsWith("tw-")).map((w) => Math.min(...l.masses.map((m) => depthIn(m, w.path.at(-1)!)))); es.sort((a, b) => a - b);
console.log("stick end depth in nearest mass (0 centre, 1 surface): q10", es[20]!.toFixed(2), "median", es[108]!.toFixed(2), "q90", es[195]!.toFixed(2));
const starts = l.wood.filter((w) => w.id.startsWith("tw-")).map((w) => near(w.path[0]!)); console.log("stick lengths", l.wood.filter((w) => w.id.startsWith("tw-")).slice(0, 8).map((w) => len(sub(w.path.at(-1)!, w.path[0]!)).toFixed(2)).join(" "));

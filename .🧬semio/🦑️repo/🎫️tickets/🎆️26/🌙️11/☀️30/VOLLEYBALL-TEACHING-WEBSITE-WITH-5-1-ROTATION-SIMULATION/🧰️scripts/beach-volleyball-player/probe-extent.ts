/** 🧪️ Probe: which shapes reach the extremes of each view of a pose at a scale. bun probe-extent.ts <asset.json> <pose> <scale> */
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
const [file, pose, scale] = process.argv.slice(2);
const a = (await Bun.file(file!).json()).asset;
const st: any = evaluate(a, { kind: "pose", pose } as any, { kind: "scale", scale: { denominator: Number(scale) } } as any);
for (const view of ["elevation", "front", "plan"]) for (const axis of ["x", "y"] as const) {
  const rows = st.shapes[view].filter((e: any) => e.shape.role !== "ground").map((e: any) => { const v = e.rings.flat().map((p: any) => p[axis]); return { id: e.shape.id, lo: Math.min(...v), hi: Math.max(...v) }; });
  const lo = [...rows].sort((p, q) => p.lo - q.lo).slice(0, 3), hi = [...rows].sort((p, q) => q.hi - p.hi).slice(0, 3);
  console.log(view, axis, "min", lo.map((x) => `${x.id} ${x.lo.toFixed(3)}`).join(", "), "| max", hi.map((x) => `${x.id} ${x.hi.toFixed(3)}`).join(", "));
}

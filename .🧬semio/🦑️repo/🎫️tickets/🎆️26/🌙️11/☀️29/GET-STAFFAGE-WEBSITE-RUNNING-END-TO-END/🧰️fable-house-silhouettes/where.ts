import { readFileSync } from "node:fs";
import { featureOf } from "__STAFFAGE__/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { evaluate } from "__STAFFAGE__/🔨️modules/🧮️evaluation/🟦️.ts";
import { VIEWPOINTS, measureView, worldSolids } from "./sil.ts";
const [file, ...rest] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const r = (v: number) => Math.round(v * 1000) / 1000;
const fraction = Number(process.env.FRACTION ?? 0.75);
for (const spec of rest) {
  const [scaleS, only] = spec.split(":");
  const scale = Number(scaleS);
  if (asset.volumes[scaleS!]?.status !== "authored" || asset.representations[scaleS!]?.status !== "authored") continue;
  const feature = featureOf(scale as never);
  const state = evaluate(asset, { kind: "pose", pose: process.env.POSE ?? asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } } as never);
  const solids = worldSolids(asset, state.bones as never, scale).filter((w: any) => w.texture !== true);
  for (const view of VIEWPOINTS) {
    if (only && only !== view) continue;
    (globalThis as any).__limit = fraction * 2 * feature;
    (globalThis as any).__far = [];
    (globalThis as any).__hits = [];
    (globalThis as any).__dump = undefined;
    if (process.env.DUMP) { const [x, y, h] = process.env.DUMP.split(",").map(Number); (globalThis as any).__dump = { x, y, h, view, out: process.env.DUMPOUT }; }
    const t = performance.now();
    const m = measureView(asset, state as never, solids, view, scale, undefined, feature);
    const pct = Math.round((m.hausdorffM / (2 * feature)) * 100);
    console.log(`${asset.id}${process.env.POSE ? ` ${process.env.POSE}` : ""} 1:${scale} ${view}: ${r(m.hausdorffM)} / ${2 * feature} = ${pct} % ${pct > 100 ? "FAIL" : pct > 75 ? "OVER75" : "ok"} iou ${m.iou.toFixed(5)} (${Math.round(performance.now() - t)} ms)`);
    const hits = ((globalThis as any).__hits as { x: number; y: number; d: number; dir: string; coarse: boolean }[]).filter((h) => !h.coarse);
    const clusters: { x0: number; x1: number; y0: number; y1: number; d: number; n: number; dir: string }[] = [];
    for (const h of hits) {
      const c = clusters.find((c) => c.dir === h.dir && h.x >= c.x0 - 0.15 && h.x <= c.x1 + 0.15 && h.y >= c.y0 - 0.15 && h.y <= c.y1 + 0.15);
      if (c) { c.x0 = Math.min(c.x0, h.x); c.x1 = Math.max(c.x1, h.x); c.y0 = Math.min(c.y0, h.y); c.y1 = Math.max(c.y1, h.y); c.d = Math.max(c.d, h.d); c.n++; }
      else clusters.push({ x0: h.x, x1: h.x, y0: h.y, y1: h.y, d: h.d, n: 1, dir: h.dir });
    }
    for (const c of clusters.sort((a, b) => b.d - a.d).slice(0, Number(process.env.TOP ?? 14))) console.log(`  ${c.dir === "drawn-edge-far-from-volume" ? "D" : "V"} x ${r(c.x0)}..${r(c.x1)} y ${r(c.y0)}..${r(c.y1)} d ${r(c.d)} n ${c.n}`);
  }
}

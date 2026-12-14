import { readFileSync } from "node:fs";
import { evaluate } from "__STAFFAGE__/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids, project } from "./sil.ts";
const [file, scaleS, view, idPrefix, x0S, x1S, nS, axis] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const scale = Number(scaleS);
const only = { ...asset, volumes: { ...asset.volumes, [scaleS!]: { ...asset.volumes[scaleS!], body: asset.volumes[scaleS!].body.filter((s: any) => s.id.startsWith(idPrefix!)) } } };
const worlds = worldSolids(only, evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }).bones, scale);
console.log("solids", worlds.map((w) => w.id).slice(0, 12).join(","), worlds.length);
const [x0, x1, n] = [Number(x0S), Number(x1S), Number(nS)];
const vertical = axis !== "h";
for (let k = 0; k <= n; k++) {
  const c = x0 + ((x1 - x0) * k) / n;
  let lo = Infinity, hi = -Infinity;
  for (const w of worlds) {
    const P = (i: number) => project(view as never, w.positions[i * 3]!, w.positions[i * 3 + 1]!, w.positions[i * 3 + 2]!);
    for (let t = 0; t < w.indices.length; t += 3) {
      const tri = [P(w.indices[t]!), P(w.indices[t + 1]!), P(w.indices[t + 2]!)];
      for (let e = 0; e < 3; e++) {
        const [a, b] = [tri[e]!, tri[(e + 1) % 3]!];
        const [au, av, bu, bv] = vertical ? [a.x, a.y, b.x, b.y] : [a.y, a.x, b.y, b.x];
        if ((au - c) * (bu - c) > 0 || au === bu) continue;
        const v = av + ((c - au) / (bu - au)) * (bv - av);
        lo = Math.min(lo, v); hi = Math.max(hi, v);
      }
    }
  }
  console.log(c.toFixed(4), lo.toFixed(4), hi.toFixed(4), (hi - lo).toFixed(4));
}

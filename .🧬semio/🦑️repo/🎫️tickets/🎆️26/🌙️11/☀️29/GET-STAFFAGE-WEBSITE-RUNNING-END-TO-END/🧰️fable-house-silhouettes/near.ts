import { readFileSync } from "node:fs";
import { evaluate } from "__STAFFAGE__/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids, project } from "./sil.ts";
const [file, scaleS, view, x0, x1, y0, y1] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const raw = new Map<string, any>(asset.volumes[scaleS!].body.map((s: any) => [s.id, s]));
const worlds = worldSolids(asset, evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }).bones, Number(scaleS));
for (const w of worlds) {
  let [ax, bx, ay, by, ad, bd] = [Infinity, -Infinity, Infinity, -Infinity, Infinity, -Infinity];
  const depth = view === "elevation" ? 2 : view === "front" ? 0 : 1;
  for (let i = 0; i < w.positions.length; i += 3) {
    const p = project(view as never, w.positions[i]!, w.positions[i + 1]!, w.positions[i + 2]!);
    ax = Math.min(ax, p.x); bx = Math.max(bx, p.x); ay = Math.min(ay, p.y); by = Math.max(by, p.y);
    ad = Math.min(ad, w.positions[i + depth]!); bd = Math.max(bd, w.positions[i + depth]!);
  }
  if (ax < Number(x1) && bx > Number(x0) && ay < Number(y1) && by > Number(y0)) {
    const s = raw.get(w.id) ?? {};
    console.log(w.id, s.kind, s.role, s.texture ? "TEXTURE" : "", s.material, "x", ax.toFixed(4), bx.toFixed(4), "y", ay.toFixed(4), by.toFixed(4), "depth", ad.toFixed(3), bd.toFixed(3));
  }
}

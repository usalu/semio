/** 🔎️ Modelling aid of worker futuristic-c: rest frames, default-pose frames and the realistic extents per bone and scale of one asset: bun 🔎️inspect-c.ts <category/slug> [--solids <scale>] [--frames] */
import fs from "node:fs";
import path from "node:path";
import { restFrames } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { restWorldMatrices, tessellateSolid, transformPoint } from "../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { skeletonOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🦴️skeleton/🟦️.ts";
import { solidOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🧊️solids/🟦️.ts";

const CATALOG = path.resolve(import.meta.dirname, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const folder = process.argv[2]!;
const asset = JSON.parse(fs.readFileSync(path.join(CATALOG, folder, "🔣️.json"), "utf8")).asset;
const f = (n: number) => (Math.round(n * 1000) / 1000).toFixed(3);
const rest = restFrames(asset.rig) as Record<string, { frame: { o: number[]; u: number[]; v: number[]; w: number[] } }>;
if (process.argv.includes("--json")) {
  const bounds: Record<string, unknown> = {};
  const worldOf = restWorldMatrices(skeletonOf(asset));
  for (const scale of ["50", "100", "200", "500"]) {
    const volume = asset.volumes[scale];
    if (volume?.status !== "authored") continue;
    const quality = { chordM: Math.min(0.05, Math.max(0.0005, (0.04 * Number(scale)) / 1000)), minSegments: 12, maxSegments: 64 };
    const all = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
    for (const solid of volume.body) {
      if (solid.role === "ground") continue;
      const weighted = (solid.weights ?? []).some((x: any) => x.weight > 0);
      const unit = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
      const geometry = tessellateSolid(solidOf(solid, "m"), quality, (weighted ? worldOf.get(solid.bone)! : unit) as never);
      const matrix = weighted ? unit : worldOf.get(solid.bone)!;
      for (let i = 0; i < geometry.positions.length; i += 3) {
        const n = transformPoint(matrix as never, [geometry.positions[i]!, geometry.positions[i + 1]!, geometry.positions[i + 2]!]);
        const q = [n[2]!, n[1]!, n[0]!];
        for (let a = 0; a < 3; a++) { all[a] = Math.min(all[a]!, q[a]!); all[a + 3] = Math.max(all[a + 3]!, q[a]!); }
      }
    }
    bounds[scale] = all;
  }
  console.log(JSON.stringify({ frames: Object.fromEntries(Object.entries(rest).map(([id, r]) => [id, r.frame])), bounds }));
  process.exit(0);
}
console.log("=====", folder, JSON.stringify(asset.dimensions), "default", asset.presentation.defaultPose);
const pose = asset.poses.find((p: any) => p.id === asset.presentation.defaultPose);
console.log("default pose", JSON.stringify(pose).slice(0, 1500));
if (process.argv.includes("--frames")) for (const b of asset.rig.bones) {
  const { o, u, v, w } = rest[b.id]!.frame;
  console.log(b.id.padEnd(22), "p", String(b.parent ?? "-").padEnd(14), "L", f(b.lengthM), "o", o.map(f).join(" "), "u", u.map(f).join(" "), "v", v.map(f).join(" "), "w", w.map(f).join(" "), b.joint?.type ?? "");
}
const world = restWorldMatrices(skeletonOf(asset));
const dot = (a: number[], b: number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
for (const scale of ["50", "100", "200", "500"]) {
  const volume = asset.volumes[scale];
  if (volume?.status !== "authored") { console.log("scale", scale, "no volume"); continue; }
  const denominator = Number(scale);
  const quality = { chordM: Math.min(0.05, Math.max(0.0005, (0.04 * denominator) / 1000)), minSegments: 12, maxSegments: 64 };
  const per: Record<string, { l: number[]; g: number[]; n: number; m: Set<string> }> = {};
  const all = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
  for (const solid of volume.body) {
    if (solid.role === "ground") continue;
    const weighted = (solid.weights ?? []).some((x: any) => x.weight > 0);
    const geometry = tessellateSolid(solidOf(solid, "m"), quality, weighted ? world.get(solid.bone)! : [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
    const matrix = weighted ? [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1] : world.get(solid.bone)!;
    const q = (per[solid.bone] ??= { l: [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity], g: [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity], n: 0, m: new Set() });
    q.n += 1; q.m.add(solid.material);
    const fr = rest[solid.bone]!.frame;
    const own = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
    for (let i = 0; i < geometry.positions.length; i += 3) {
      const n = transformPoint(matrix as never, [geometry.positions[i]!, geometry.positions[i + 1]!, geometry.positions[i + 2]!]);
      const p = [n[2]!, n[1]!, n[0]!];
      const d = [p[0]! - fr.o[0]!, p[1]! - fr.o[1]!, p[2]! - fr.o[2]!];
      const l = [dot(d, fr.u), dot(d, fr.v), dot(d, fr.w)];
      for (let a = 0; a < 3; a++) { q.l[a] = Math.min(q.l[a]!, l[a]!); q.l[a + 3] = Math.max(q.l[a + 3]!, l[a]!); q.g[a] = Math.min(q.g[a]!, p[a]!); q.g[a + 3] = Math.max(q.g[a + 3]!, p[a]!); all[a] = Math.min(all[a]!, p[a]!); all[a + 3] = Math.max(all[a + 3]!, p[a]!); own[a] = Math.min(own[a]!, l[a]!); own[a + 3] = Math.max(own[a + 3]!, l[a]!); }
    }
    if (process.argv.includes("--solids") && process.argv[process.argv.indexOf("--solids") + 1] === scale) console.log("   solid", solid.id.padEnd(28), solid.kind.padEnd(9), solid.bone.padEnd(14), solid.material.padEnd(16), solid.role.padEnd(7), "uvw", own.map(f).join(" "));
  }
  console.log("scale", scale, "solids", volume.body.length, "rest world [ahead up left] min", all.slice(0, 3).map(f).join(" "), "max", all.slice(3).map(f).join(" "), "valid", JSON.stringify(asset.representations[scale]?.validRange));
  for (const [id, q] of Object.entries(per)) console.log("  ", id.padEnd(20), String(q.n).padStart(3), "uvw min", q.l.slice(0, 3).map(f).join(" "), "max", q.l.slice(3).map(f).join(" "), "| world min", q.g.slice(0, 3).map(f).join(" "), "max", q.g.slice(3).map(f).join(" "), "|", [...q.m].join(","));
  if(asset.representations[scale]?.status !== "authored")continue;
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator } } as never);
  for (const view of ["elevation", "front", "plan"] as const) {
    let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
    for (const e of state.shapes[view]) { if (e.shape.role === "ground") continue; for (const ring of e.rings) for (const p of ring) { x0 = Math.min(x0, p.x); y0 = Math.min(y0, p.y); x1 = Math.max(x1, p.x); y1 = Math.max(y1, p.y); } }
    console.log("   2D", view, "bbox", f(x0), f(y0), f(x1), f(y1));
  }
}

/** 🧭️ Prints the rest frames of the bones of a plant and the world box of its solids per material and id family at 1:50. */
import { readFileSync } from "node:fs";
import { restFrames } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { worldMeshes } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧲️attachment/🟦️.ts";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const id = process.argv[2]!;
const scale = process.argv[3] ?? "50";
const a = JSON.parse(readFileSync(`${S}/🗂️catalog/🌳️vegetation/${id}/🔣️.json`, "utf8")).asset;
const f = restFrames(a.rig);
const r = (x: number[]) => x.map((n) => n.toFixed(3)).join(",");
if (process.argv[4] !== "quiet") for (const b of a.rig.bones) console.log(b.id.padEnd(12), "len", b.lengthM, "o", r(f[b.id].frame.o), "u", r(f[b.id].frame.u), "v", r(f[b.id].frame.v), "w", r(f[b.id].frame.w));
const groups = new Map<string, { lo: number[]; hi: number[]; n: number; verts: number }>();
for (const s of a.volumes[scale].body) {
  const k = `${s.material}|${s.id.replace(/[0-9]+/g, "#")}`;
  const g = groups.get(k) ?? { lo: [9, 9, 9], hi: [-9, -9, -9], n: 0, verts: 0 };
  for (const m of worldMeshes(a, s)) { for (let d = 0; d < 3; d++) { g.lo[d] = Math.min(g.lo[d]!, m.lo[d]!); g.hi[d] = Math.max(g.hi[d]!, m.hi[d]!); } g.verts += m.points.length; }
  g.n++; groups.set(k, g);
}
for (const [k, g] of groups) console.log(k.padEnd(40), g.n, "verts", g.verts, "lo", r(g.lo), "hi", r(g.hi));

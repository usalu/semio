/** 🔎️ The hedge: world boxes of its blocks and sprays per scale, bones, poses. */
import { readPlant, SCALES } from "../kit/🟦️.ts";
const plant = readPlant("hornbeam-hedge");
const a = plant.asset as any;
console.log("bones", Object.keys(plant.frames).join(" "), "root", a.rig.root);
console.log("poses", a.poses.map((p: any) => `${p.id}:${p.title.en}`).join(" | "), "default", a.presentation.defaultPose);
console.log("regions", JSON.stringify(a.thermal.regions.map((r: any) => [r.id, r.kind, r.material])));
for (const s of SCALES) {
  const l = plant.levels[s];
  const fam: Record<string, number> = {};
  for (const b of a.volumes[`${s}`].body) fam[`${b.material}/${b.kind}/${b.id.replace(/\d+/g, "#")}/${b.bone.replace(/\d+/g, "#")}${b.sheet ? "/sheet" : ""}`] = (fam[`${b.material}/${b.kind}/${b.id.replace(/\d+/g, "#")}/${b.bone.replace(/\d+/g, "#")}${b.sheet ? "/sheet" : ""}`] ?? 0) + 1;
  console.log(`1:${s}`, JSON.stringify(fam));
  for (const m of l.masses.filter((m) => m.id.startsWith("block")).slice(0, 6)) console.log("  ", m.id, m.bone, "centre", m.centre.map((x) => x.toFixed(2)).join(","), "half", m.radii.map((x) => x.toFixed(2)).join(","));
  const sp = l.masses.filter((m) => !m.id.startsWith("block"));
  if (sp.length) console.log("   sprays", sp.length, "y", Math.min(...sp.map((m) => m.centre[1])).toFixed(2), "..", Math.max(...sp.map((m) => m.centre[1])).toFixed(2), "z", Math.min(...sp.map((m) => m.centre[2])).toFixed(2), "..", Math.max(...sp.map((m) => m.centre[2])).toFixed(2), "e.g.", sp[0]!.id, sp[0]!.radii.map((x) => x.toFixed(3)).join(","), sp[1]!.id, sp[1]!.radii.map((x) => x.toFixed(3)).join(","));
}
const block = a.volumes["50"].body.find((b: any) => b.id.startsWith("block"));
const ys = [...new Set(block.vertices.map((v: number[]) => v[1].toFixed(2)))].sort(); console.log("block", block.id, "nv", block.vertices.length, "y levels", ys.slice(0, 12).join(" "), "…", ys.slice(-4).join(" "));
for (const y of [ys[0], ys[Math.floor(ys.length / 2)], ys.at(-1)]) { const ring = block.vertices.filter((v: number[]) => v[1].toFixed(2) === y); console.log("  y", y, "x", Math.min(...ring.map((v: number[]) => v[0])).toFixed(2), Math.max(...ring.map((v: number[]) => v[0])).toFixed(2), "z", Math.min(...ring.map((v: number[]) => v[2])).toFixed(2), Math.max(...ring.map((v: number[]) => v[2])).toFixed(2)); }

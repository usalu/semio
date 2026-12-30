// 🔬️ Prints the anatomy of a plant: bones, materials, solids per scale and material, shapes per view.
import { readFileSync } from "node:fs";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const id = process.argv[2];
const a = JSON.parse(readFileSync(`${S}/🗂️catalog/🌳️vegetation/${id}/🔣️.json`, "utf8")).asset;
console.log("keys", Object.keys(a).join(","));
console.log("materials", JSON.stringify(a.materials));
console.log("bones", a.rig.bones.length, JSON.stringify(a.rig.bones.slice(0, 6)));
console.log("bone ids", a.rig.bones.map((b) => b.id).join(" "));
console.log("regions", JSON.stringify(a.thermal.regions.map((r) => r.id)));
console.log("poses", JSON.stringify(Object.keys(a.poses ?? {})), "presentation", JSON.stringify(a.presentation));
const pre = (s) => s.replace(/[0-9]+/g, "#");
for (const d of ["500", "200", "100", "50"]) {
  const v = a.volumes[d];
  console.log(`== volume 1:${d}`, v.status, Object.keys(v).join(","));
  if (v.status !== "authored") continue;
  const groups = new Map();
  for (const s of v.body) {
    const k = `${s.material}|${s.kind}|${pre(s.id)}|${s.slender ? "slender" : ""}${s.sheet ? "sheet" : ""}${s.repeat ? "repeat" : ""}${s.weights ? "weights" : ""}`;
    const g = groups.get(k) ?? { n: 0, bones: new Set(), ex: s };
    g.n++; g.bones.add(s.bone); groups.set(k, g);
  }
  for (const [k, g] of groups) console.log("  ", k, g.n, "bones", g.bones.size, [...g.bones].slice(0, 5).join(","));
  if (d === "50" || process.argv[3] === d) for (const [k, g] of groups) console.log("   ex", k, JSON.stringify(g.ex).slice(0, 900));
  const r = a.representations[d];
  console.log(`== representation 1:${d}`, r.status, Object.keys(r).join(","));
  if (r.status !== "authored") continue;
  for (const [view, shapes] of Object.entries(r.geometry)) {
    const gs = new Map();
    for (const s of shapes) {
      const k = `${s.material ?? "-"}|${s.kind ?? s.type}|${s.role ?? ""}|${pre(s.id)}|${s.region ?? ""}`;
      const g = gs.get(k) ?? { n: 0, ex: s }; g.n++; gs.set(k, g);
    }
    console.log("  view", view, shapes.length);
    for (const [k, g] of gs) console.log("    ", k, g.n);
    if (d === "50" && view === "elevation") for (const [k, g] of gs) console.log("     ex", JSON.stringify(g.ex).slice(0, 500));
  }
}

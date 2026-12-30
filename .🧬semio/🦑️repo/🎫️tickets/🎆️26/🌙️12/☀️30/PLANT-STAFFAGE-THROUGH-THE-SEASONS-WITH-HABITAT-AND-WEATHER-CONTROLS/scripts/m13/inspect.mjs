/** 🔬️ Prints materials, bones and solids by material and bone of a plant at every scale. */
import { readFileSync } from "node:fs";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const a = JSON.parse(readFileSync(`${S}/🗂️catalog/🌳️vegetation/${process.argv[2]}/🔣️.json`, "utf8")).asset;
console.log(Object.keys(a).join(" "));
console.log("materials", a.materials.map((m) => `${m.id}${m.colour ? "=" + m.colour : ""}`).join(", "));
console.log("regions", a.thermal.regions.map((r) => r.id).join(", "));
console.log("poses", Object.keys(a.poses ?? {}).join(", "), "default", a.presentation.defaultPose);
console.log("bones", a.rig.bones.length);
for (const b of a.rig.bones.slice(0, Number(process.argv[3] ?? 400))) console.log("  ", b.id, "<", b.parent ?? "-", JSON.stringify(b).slice(0, 260));
for (const d of ["50", "100", "200", "500"]) {
  const v = a.volumes[d];
  if (v.status !== "authored") { console.log(d, v.status); continue; }
  const by = new Map();
  for (const s of v.body) { const k = `${s.material} ${s.kind}`; by.set(k, [...(by.get(k) ?? []), s]); }
  console.log(`1:${d} body ${v.body.length}`);
  for (const [k, l] of by) console.log("   ", k, l.length, "ids:", [...new Set(l.map((s) => s.id.replace(/\d+/g, "#")))].slice(0, 12).join(" "), "| bones:", [...new Set(l.map((s) => s.bone.replace(/\d+/g, "#")))].slice(0, 8).join(" "));
  const r = a.representations[d];
  if (r.status === "authored") for (const view of Object.keys(r.geometry)) {
    const sh = r.geometry[view]; const c = new Map();
    for (const s of sh) { const k = `${s.kind ?? s.type ?? "?"} mat=${s.material ?? "-"} ${s.id.replace(/\d+/g, "#")}`; c.set(k, (c.get(k) ?? 0) + 1); }
    console.log("   repr", view, sh.length, [...c].slice(0, 40).map(([k, n]) => `${k}×${n}`).join("; "));
  }
}

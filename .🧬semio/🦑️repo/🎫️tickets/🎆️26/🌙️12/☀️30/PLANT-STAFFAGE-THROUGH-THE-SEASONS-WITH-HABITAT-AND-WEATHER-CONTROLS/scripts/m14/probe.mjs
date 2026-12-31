// 🔬️ Lists materials, bones, solids and shapes of a plant.
import { readFileSync } from "node:fs";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const id = process.argv[2];
const a = JSON.parse(readFileSync(`${S}/🗂️catalog/🌳️vegetation/${id}/🔣️.json`, "utf8")).asset;
const pre = (s) => s.replace(/[-_]?\d+.*$/, "");
const count = (xs) => { const m = new Map(); for (const x of xs) m.set(x, (m.get(x) ?? 0) + 1); return [...m].map(([k, v]) => `${k}:${v}`).join(" "); };
console.log("keys", Object.keys(a).join(","));
console.log("materials"); for (const m of a.materials) console.log("  ", JSON.stringify(m));
console.log("bones", a.rig.bones.length, a.rig.bones.slice(0, 400).map((b) => `${b.id}<${b.parent ?? ""}`).join(" "));
console.log("regions", a.thermal.regions.map((r) => r.id).join(","));
console.log("poses", Object.keys(a.presentation), a.presentation.defaultPose);
for (const d of ["50", "100", "200", "500"]) {
  const v = a.volumes[d]; console.log("== volume", d, v.status, v.body?.length);
  if (v.status !== "authored") continue;
  console.log("  ", count(v.body.map((s) => `${s.material}/${s.kind}/${pre(s.id)}`)));
  const r = a.representations[d]; console.log("  rep", r.status, Object.keys(r.geometry ?? {}));
  for (const [view, shapes] of Object.entries(r.geometry ?? {})) console.log("   ", view, shapes.length, count(shapes.map((s) => `${s.kind}/${s.role}/${s.material ?? "-"}/${s.region ?? "-"}/${pre(s.id)}`)));
}
if (process.argv[3]) { const v = a.volumes[process.argv[3]]; for (const s of v.body.filter((s) => !process.argv[4] || s.id.startsWith(process.argv[4])).slice(0, Number(process.argv[5] ?? 5))) console.log(JSON.stringify(s).slice(0, 1500)); }

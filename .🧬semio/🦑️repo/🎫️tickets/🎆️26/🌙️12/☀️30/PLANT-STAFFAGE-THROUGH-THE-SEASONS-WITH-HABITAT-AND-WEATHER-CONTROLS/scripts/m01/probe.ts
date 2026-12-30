/** 🔎️ Prints wood, masses, poses and materials of a plant per scale: `node probe.ts <asset>`. */
import { readPlant, SCALES } from "../kit/🟦️.ts";
const p = readPlant(process.argv[2]!);
const a = p.asset as any;
console.log(p.crown, a.dimensions, a.summary, "default", a.presentation.defaultPose);
console.log("poses", a.poses.map((x: any) => `${x.id}: ${x.title.en}`).join(" | "));
console.log("materials", a.materials.map((m: any) => `${m.id} ${m.colour ?? ""}`).join(" | "));
console.log("regions", JSON.stringify((a.thermal?.regions ?? a.regions ?? []).map((r: any) => [r.id, r.kind, r.materials ?? r.material])));
for (const s of SCALES) {
  const l = p.levels[s];
  const v = a.volumes[`${s}`];
  const by: Record<string, number> = {};
  for (const b of v.body ?? []) by[`${b.material}/${b.kind}/${b.id.replace(/[-0-9]+$/, "")}`] = (by[`${b.material}/${b.kind}/${b.id.replace(/[-0-9]+$/, "")}`] ?? 0) + 1;
  console.log(`1:${s}`, "wood", l.wood.length, "masses", l.masses.length, JSON.stringify(by));
  if (process.argv[3]) {
    for (const w of l.wood) console.log("  ", w.id, w.bone, w.material, "len", w.path.length, "r", w.radii[0]!.toFixed(3), "→", w.radii.at(-1)!.toFixed(3), "from", w.path[0]!.map((x) => x.toFixed(1)).join(","), "to", w.path.at(-1)!.map((x) => x.toFixed(1)).join(","));
    const rs = l.masses.map((m) => Math.max(...m.radii)).sort((x, y) => x - y);
    console.log("  mass radii min/med/max", rs[0]?.toFixed(2), rs[rs.length >> 1]?.toFixed(2), rs.at(-1)?.toFixed(2), "by material", JSON.stringify(Object.fromEntries([...new Set(l.masses.map((m) => m.material))].map((k) => [k, l.masses.filter((m) => m.material === k).length]))));
  }
}

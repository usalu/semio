/** 🔍️ Prints what a plant is made of: materials, regions, bones, and per scale the wood axes and crown masses the kit reads. */
import { readPlant, SCALES } from "../kit/🟦️.ts";
for (const id of process.argv.slice(2)) {
  const p = readPlant(id);
  const a = p.asset;
  console.log(`=== ${id} h=${a.dimensions.heightM} w=${a.dimensions.widthM} crown`, JSON.stringify(p.crown, (k, v) => (typeof v === "number" ? +v.toFixed(2) : v)));
  console.log("materials", a.materials.map((m) => `${m.id}:${(m as { colour?: string }).colour ?? "-"}`).join(" "));
  console.log("regions", a.thermal.regions.map((r) => `${r.id}/${(r as { kind: string }).kind}/${(r as { material: string }).material}`).join(" "));
  console.log("bones", a.rig.bones.length, a.rig.bones.slice(0, 60).map((b) => b.id).join(" "));
  console.log("poses", Object.keys((a as unknown as { poses: object }).poses ?? {}).join(" "), "default", a.presentation.defaultPose);
  for (const s of SCALES) {
    const v = a.volumes[`${s}`];
    if (v.status !== "authored") { console.log(s, v.status); continue; }
    const kinds: Record<string, number> = {};
    for (const b of v.body) kinds[`${b.material}/${b.kind}/${b.role ?? "-"}`] = (kinds[`${b.material}/${b.kind}/${b.role ?? "-"}`] ?? 0) + 1;
    console.log(`-- 1:${s}`, JSON.stringify(kinds));
    const l = p.levels[s];
    for (const w of l.wood.slice(0, s === 50 ? 200 : 12)) console.log("  W", w.id, w.bone, w.material, w.path.map((q) => q.map((x) => x.toFixed(2)).join(",")).join(" > ").slice(0, 140), "r", w.radii[0]!.toFixed(3), w.radii[w.radii.length - 1]!.toFixed(3));
    for (const m of l.masses.slice(0, s === 50 ? 200 : 12)) console.log("  M", m.id, m.bone, m.material, m.centre.map((x) => x.toFixed(2)).join(","), "r", m.radii.map((x) => x.toFixed(2)).join("x"));
    const r = a.representations[`${s}`];
    if (r.status === "authored") for (const view of ["elevation", "front", "plan"] as const) {
      const shapes = r.geometry[view] ?? [];
      const by: Record<string, number> = {};
      for (const sh of shapes) { const k = `${(sh as { material?: string }).material ?? "∅"}|${(sh as { role?: string }).role ?? ""}|${sh.id.replace(/[-.]?\d+.*$/, "")}`; by[k] = (by[k] ?? 0) + 1; }
      console.log(`  shapes ${view}`, shapes.length, JSON.stringify(by));
    }
  }
}

import { readPlant, depthIn, SCALES } from "../kit/🟦️.ts";
for (const id of process.argv.slice(2)) {
  const p = readPlant(id);
  const a = p.asset as any;
  console.log("=====", id, "crown", JSON.stringify(p.crown, (k, v) => typeof v === "number" ? +v.toFixed(2) : v), "dims", JSON.stringify(a.dimensions));
  console.log("materials", a.materials.map((m: any) => m.id).join(" "), "| regions", a.thermal.regions.map((r: any) => `${r.id}:${r.kind}:${r.material}`).join(" "));
  console.log("bones", Object.keys(p.frames).length, "root", a.rig.root, "| keys", Object.keys(a).join(","));
  for (const s of SCALES) {
    const l = p.levels[s];
    const vol = a.volumes[`${s}`];
    const body = vol.status === "authored" ? vol.body : [];
    const kinds: Record<string, number> = {};
    for (const b of body) kinds[`${b.material}/${b.kind}/${b.role}`] = (kinds[`${b.material}/${b.kind}/${b.role}`] ?? 0) + 1;
    const tipsIn = l.masses.filter((m) => l.wood.some((w) => depthIn(m, w.path[w.path.length - 1]!) <= 1.05)).length;
    console.log(s, vol.status, "wood", l.wood.length, "masses", l.masses.length, "tipIn", tipsIn, "minWoodR", Math.min(...l.wood.flatMap((w) => w.radii)).toFixed(4), JSON.stringify(kinds));
    if (s === 50 || s === 500) {
      for (const w of l.wood.slice(0, 14)) console.log("   wood", w.id, w.bone, w.path.map((q) => q.map((x) => x.toFixed(2)).join(",")).join(" → "), w.radii.map((r) => r.toFixed(3)).join("/"));
      for (const m of l.masses.filter((_, i) => i % Math.ceil(l.masses.length / 14) === 0)) console.log("   mass", m.id, m.bone, m.material, m.centre.map((x) => x.toFixed(2)).join(","), m.radii.map((x) => x.toFixed(2)).join("x"));
    }
  }
}

/** 🔭️ Prints what a plant is made of at every scale: wood axes, crown masses, other solids and the groups of drawn shapes: `node dump.ts <asset>`. */
import { readPlant, SCALES } from "../kit/🟦️.ts";
const id = process.argv[2]!;
const p = readPlant(id);
const f = (n: number): string => n.toFixed(2);
console.log(id, "crown", p.crown.centre.map(f).join(","), "r", f(p.crown.radius), "base", f(p.crown.base), "top", f(p.crown.top));
for (const s of SCALES) {
  const l = p.levels[s];
  console.log(`-- 1:${s} wood ${l.wood.length} masses ${l.masses.length}`);
  for (const w of l.wood) console.log("  wood", w.id.padEnd(22), w.bone.padEnd(10), w.path.map((q) => q.map(f).join(",")).join(" > "), "r", w.radii.map((r) => r.toFixed(3)).join(","));
  for (const m of l.masses) console.log("  mass", m.id.padEnd(22), m.bone.padEnd(10), m.material.padEnd(24), "c", m.centre.map(f).join(","), "r", m.radii.map(f).join(","));
  const volume = p.asset.volumes[`${s}`];
  if (volume.status === "authored") for (const o of volume.body.filter((b) => !l.wood.some((w) => w.id === b.id) && !l.masses.some((m) => m.id === b.id)).slice(0, s === 50 ? 60 : 4)) console.log("  other", o.id.padEnd(22), o.bone.padEnd(10), o.material, o.kind, o.role, JSON.stringify(o).length);
  const rep = p.asset.representations[`${s}`] as { status: string; geometry?: Record<string, readonly { id: string; role?: string; material?: string; region?: string; bone?: string; body?: unknown }[]> };
  if (rep.status === "authored") for (const [view, shapes] of Object.entries(rep.geometry!)) {
    const groups = new Map<string, number>();
    for (const shape of shapes) { const key = `${shape.id.replace(/[-_.]?\d+([-_.]\d+)*$/u, "")}|${shape.role ?? ""}|${shape.material ?? ""}|${shape.region ?? ""}|${shape.bone ?? ""}|${shape.body === undefined ? "" : "body"}`; groups.set(key, (groups.get(key) ?? 0) + 1); }
    console.log(`  shapes ${view}:`, [...groups].slice(0, 40).map(([k, n]) => `${k}×${n}`).join("  "));
  }
}

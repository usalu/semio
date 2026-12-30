/** 🔭️ Prints the world boxes of the solids of a plant whose id matches a pattern (`bones` lists the rest frames instead).
 *
 * `node dump.ts <asset> <pattern|bones> [scale]`
 */
import { extentAlong, readPlant, type Vec } from "../kit/🟦️.ts";
const [id, pattern, scale = "50"] = process.argv.slice(2);
const plant = readPlant(id!, { wood: [], foliage: [] });
const r = (n: number) => n.toFixed(2);
if (pattern === "bones") for (const b of plant.asset.rig.bones) { const f = plant.frames[b.id]!; console.log(b.id, "<", b.parent ?? "-", "o", f.o.map(r).join(","), "u", f.u.map(r).join(","), "L", b.lengthM); }
else {
  const all = readPlant(id!, { wood: [], foliage: plant.asset.materials.map((m) => m.id) });
  const body = plant.asset.volumes[scale as "50"].status === "authored" ? (plant.asset.volumes[scale as "50"] as { body: { id: string; kind: string; sheet?: boolean; tone: number; role: string }[] }).body : [];
  for (const m of all.levels[Number(scale) as 50].masses.filter((m) => new RegExp(pattern!).test(m.id))) {
    const e = ([[1, 0, 0], [0, 1, 0], [0, 0, 1]] as Vec[]).map((d) => extentAlong(m, d) );
    const s = body.find((b) => b.id === m.id)!;
    console.log(m.id, m.bone, s.kind, m.material, "c", m.centre.map(r).join(","), "±", e.map(r).join(","), s.sheet ? "sheet" : "", "tone", s.tone, s.role);
  }
}

/** 🔬️ Dumps the wood axes and crown masses of a plant in world coordinates per scale, and raw solids of other materials. */
import { readPlant, SCALES } from "../kit/🟦️.ts";
const [id, scaleArg, ...rest] = process.argv.slice(2);
const groups = rest.length > 0 ? JSON.parse(rest[0]!) : {};
const p = readPlant(id!, groups);
const f = (v: readonly number[]) => v.map((x) => x.toFixed(3)).join(",");
console.log("crown", JSON.stringify(p.crown));
for (const s of SCALES) {
  if (scaleArg && scaleArg !== "all" && Number(scaleArg) !== s) continue;
  const l = p.levels[s];
  console.log(`== 1:${s} wood ${l.wood.length} masses ${l.masses.length}`);
  for (const w of l.wood) console.log("W", w.id, w.bone, w.material, w.path.map(f).join(" | "), "r", f(w.radii));
  for (const m of l.masses) console.log("M", m.id, m.bone, m.material, "c", f(m.centre), "r", f(m.radii));
  const v = p.asset.volumes[`${s}`];
  if (v.status === "authored") for (const b of v.body) if (!l.wood.some((w) => w.id === b.id) && !l.masses.some((m) => m.id === b.id)) console.log("O", JSON.stringify(b).slice(0, 330));
}

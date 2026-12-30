/** 🔎️ Prints per scale the id families of wood and masses with exposure by id decade: `node probe3.ts <asset>`. */
import { exposure, SCALES } from "../kit/🟦️.ts";
import { readTubes, tubeAxis } from "./lib.ts";
const plant = readTubes(process.argv[2]!);
for (const s of SCALES) {
  const l = plant.levels[s];
  const fam = (id: string): string => id.replace(/\d+/g, "#");
  const count = (ids: string[]): string => Object.entries(ids.reduce((m, id) => ({ ...m, [fam(id)]: (m[fam(id)] ?? 0) + 1 }), {} as Record<string, number>)).map(([k, v]) => `${k}:${v}`).join(" ");
  console.log(`1:${s} wood`, count(l.wood.map((w) => w.id)));
  console.log(`   minR`, Math.min(...l.wood.flatMap((w) => w.radii)).toFixed(4), "masses", count(l.masses.map((m) => `${m.material}/${m.id}`)));
  const groups: Record<string, number[]> = {};
  for (const m of l.masses) (groups[`${m.material}/${m.id.slice(0, -2)}`] ??= []).push(exposure(plant, m.centre));
  console.log("   exposure by id decade", Object.entries(groups).map(([k, v]) => `${k.split("/")[1]}:${(v.reduce((a, b) => a + b, 0) / v.length).toFixed(2)}`).join(" "));
  const rs = l.masses.map((m) => m.radii.map((r) => r.toFixed(2)).join("x")); console.log("   mass radii e.g.", rs.slice(0, 5).join(" "), rs.slice(-3).join(" "));
  const volume = plant.asset.volumes[`${s}`] as any;
  const other = volume.body.filter((b: any) => !l.wood.some((w) => w.id === b.id) && !l.masses.some((m) => m.id === b.id));
  console.log("   other", count(other.map((b: any) => `${b.material}/${b.kind}/${b.id}`)));
  for (const b of other.slice(0, 3)) { const a = tubeAxis(b, plant.frames[b.bone]!); console.log("    ", b.id, b.bone, a ? `axis n ${a.path.length} r ${a.radii.map((r) => r.toFixed(3)).join(",")} from ${a.path[0]!.map((x) => x.toFixed(2))} to ${a.path.at(-1)!.map((x) => x.toFixed(2))}` : "no tube"); }
}
console.log(JSON.stringify((plant.asset as any).thermal.regions.map((r: any) => [r.id, r.kind, r.material])));
console.log(JSON.stringify((plant.asset as any).poses.map((p: any) => [p.id, p.title.en])));

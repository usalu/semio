/** 🔎️ probe.ts <asset> <scale> [filter]: world centre and radii of the authored ellipsoids, world ends of the capsules. */
import { readPlant } from "../kit/🟦️.ts";
import { authored, out } from "./asset.ts";
const [id, scale, filter = ""] = process.argv.slice(2);
const plant = readPlant(id!);
for (const [name, row] of Object.entries(authored(id!)[scale!]!)) {
  if (!name.includes(filter)) continue;
  const f = plant.frames[row.bone]!;
  const fmt = (p: readonly number[]) => p.map((x) => x.toFixed(2)).join(",");
  console.log(name.padEnd(14), row.bone.padEnd(10), row.kind === "ellipsoid" ? `c ${fmt(out(f, row.translation!))} r ${fmt(row.radii!)}${row.rotation ? " rot" : ""}` : `${fmt(out(f, row.p0!))} → ${fmt(out(f, row.p1!))} r ${row.r0} ${row.r1}`);
}

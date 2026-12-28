/** 🌡️ Splits the measured outer, exposed and cavity area of one thermal region over its solids: every group of solids (ids matching one of the given patterns, default one group per solid) is measured alone while the other solids of the region are parked in another region, so a slit that lets the outside reach an inner face shows up in the group it belongs to: `bun region-probe.ts <scale> <region> <parking region> [pattern,pattern…]`.
 * @see ./measure-areas.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { measureVolumes } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

const [scale, region, parking] = [Number(process.argv[2]), process.argv[3]!, process.argv[4]!];
const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const ids: string[] = asset.volumes[String(scale)].thermal.filter((s: { region: string }) => s.region === region).map((s: { id: string }) => s.id);
for (const pattern of process.argv[5]?.split(",") ?? ids) {
  const copy = structuredClone(asset);
  for (const solid of copy.volumes[String(scale)].thermal) if (solid.region === region && !solid.id.includes(pattern)) solid.region = parking;
  const measured = measureVolumes(copy as never, { scale, rules: ["volumes-thermal-coverage"] } as never) as readonly { name: string; value: number }[];
  console.log(scale, pattern, ...["outerAreaM2", "exposedAreaM2", "cavityAreaM2"].map((name) => `${name} ${measured.find((m) => m.name === `info:${name}:${region}`)?.value.toFixed(2) ?? "-"}`));
}

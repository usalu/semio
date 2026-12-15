/** 🌡️ The area of every thermal region against its declared area, as `volumes-thermal-coverage` measures it: `bun thermal.ts <asset document json> [region prefix]` prints per authored scale and region the measured outer surface, the declared `areaM2`, the deviation and its limit, and marks what fails.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts — `measureVolumes` */
import { readFileSync } from "node:fs";
import { measureVolumes } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

const [file, prefix = ""] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const declared = new Map<string, number>(asset.thermal.regions.map((r: { id: string; areaM2: number }) => [r.id, r.areaM2]));
const rows = measureVolumes(asset, { rules: ["volumes-thermal-coverage"] }) as readonly { scale: number; name: string; value: number; limit: number; ok: boolean }[];
for (const m of rows) {
  if (!m.name.startsWith("areaDeviation:")) continue;
  const id = m.name.slice("areaDeviation:".length);
  if (!id.startsWith(prefix)) continue;
  const outer = rows.find((r) => r.scale === m.scale && r.name === `info:outerAreaM2:${id}`) ?? rows.find((r) => r.scale === m.scale && r.name.includes("outerAreaM2") && r.name.includes(id));
  console.log(`1:${m.scale} ${id}: declared ${declared.get(id)} m², measured ${outer === undefined ? "?" : outer.value.toFixed(4)} m², deviation ${(m.value * 100).toFixed(1)} % (limit ${m.limit > 1e6 ? "none" : `${(m.limit * 100).toFixed(0)} %`})${m.ok ? "" : " FAILS"}`);
}

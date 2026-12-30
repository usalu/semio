/** 🖨️ Lists the print violations of the candidate per scale, requested denominator and pose: `bun debug-print.ts`. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { measureSuitability } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";
import { DEFAULT_PRINT_PROFILE } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🧾️profiles/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const only = process.argv.slice(2);
for (const scale of only.length > 0 ? only : ["50", "100", "200", "500"]) {
  const rep = asset.representations[scale];
  for (const requested of [rep.validRange.minDenominator, rep.denominator, rep.validRange.maxDenominator])
    for (const pose of asset.poses.filter((p: { key?: boolean }) => !p.key))
      for (const view of ["elevation", "front", "plan"]) {
        const single = { ...rep, geometry: { elevation: [], front: [], plan: [], [view]: rep.geometry[view] } };
        const s = measureSuitability({ ...asset, representations: { ...asset.representations, [scale]: single } }, single, requested, DEFAULT_PRINT_PROFILE, [pose.id]);
        for (const v of s.violations) console.log(`[DEBUG] ${scale}@${requested} ${pose.id} ${view} ${v.check} ${v.shapes.join(",")} ${v.measuredMm.toFixed(3)} < ${v.requiredMm}`);
      }
}

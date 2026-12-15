/** 📏 Prints the print findings of an asset document at the preset and at both ends of the valid range of every authored band, pose by pose with the paper position of each gap, so a range-end finding can be traced to the pose and the place that causes it.
 * Each finding names the views in which it also shows when that view is measured alone (the other two views emptied).
 * Usage: `bun range-ends.ts <asset document json> [band denominator]`. */
import { readFileSync } from "node:fs";
import type { Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

const [file, only] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset as Asset;
const VIEWS = ["elevation", "front", "plan"] as const;
const EMPTY = { elevation: [], front: [], plan: [] };
let found = 0;
for (const [band, rep] of Object.entries(asset.representations)) {
  if (rep.status !== "authored" || (only !== undefined && only !== band)) continue;
  for (const end of new Set([Number(band), rep.validRange.minDenominator, rep.validRange.maxDenominator])) {
    for (const pose of asset.poses.filter((candidate) => !candidate.key)) {
      const posed = { ...asset, poses: [pose] } as Asset;
      const result = measureSuitability(posed, rep, end, DEFAULT_PRINT_PROFILE);
      if (result.violations.length === 0) continue;
      const alone = VIEWS.map((view) => measureSuitability(posed, { ...rep, geometry: { ...EMPTY, [view]: rep.geometry[view] } } as typeof rep, end, DEFAULT_PRINT_PROFILE).violations);
      for (const violation of result.violations) {
        found += 1;
        const key = violation.shapes.join("+");
        const views = VIEWS.flatMap((view, index) => alone[index]!.filter((other) => other.check === violation.check && other.shapes.join("+") === key).map((other) => `${view} ${other.measuredMm.toFixed(3)}`));
        console.log(`1:${band} at 1:${end} ${pose.id}: ${violation.check} ${key} ${violation.measuredMm.toFixed(3)} < ${violation.requiredMm} mm [${views.join(", ")}]`);
      }
    }
  }
}
console.log(`${asset.id}: ${found} findings`);

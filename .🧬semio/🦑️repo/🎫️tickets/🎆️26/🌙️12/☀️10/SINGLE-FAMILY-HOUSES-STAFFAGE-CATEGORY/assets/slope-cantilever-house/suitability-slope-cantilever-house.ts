/** 🖨️ Prints what the print profile finds in the standard views and in every drawing of the candidate document of this folder at every authored scale (`bun suitability-slope-cantilever-house.ts`): the product refuses to draw what is listed here.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { drawingState } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { measureSuitability } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";
import { DEFAULT_PRINT_PROFILE } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🧾️profiles/🟦️.ts";

const document = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8"));
const asset = document.asset ?? document;
for (const [denominator, representation] of Object.entries(asset.representations)) {
  const found = measureSuitability(asset, representation as never, Number(denominator), DEFAULT_PRINT_PROFILE);
  console.log(denominator, found.suitable, found.minFeatureMm, found.minGapMm, found.minStrokeMm, JSON.stringify(found.violations));
  for (const drawing of (representation as { drawings: { id: string }[] }).drawings) {
    const derived = drawingState(asset, Number(denominator), drawing.id as never).plan.asset;
    const result = measureSuitability(derived, derived.representations[denominator as never] as never, Number(denominator), DEFAULT_PRINT_PROFILE);
    if (!result.suitable) console.log(denominator, drawing.id, JSON.stringify(result.violations.map((v) => [v.check, v.shapes.join("+"), Number(v.measuredMm.toFixed(3))])));
  }
}

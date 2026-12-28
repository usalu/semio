/** 🖨️ Prints the print-suitability violations of this house per scale band: the three views at both ends and the nominal scale of the band, every drawing of the set at the nominal scale. `[DOC=<document>] bun print-check.ts [bands] [drawings|views]`.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { drawingState } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

const asset = JSON.parse(readFileSync(process.env.DOC ?? join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const what = process.argv[3] ?? "views,drawings";
const line = (label: string, result: { suitable: boolean; violations: readonly { check: string; shapes: readonly string[]; measuredMm: number }[] }): void =>
  console.log(label, result.suitable, JSON.stringify(result.violations.map((v) => [v.check, v.shapes.join("+"), Math.round(v.measuredMm * 1000) / 1000])));
for (const band of (process.argv[2] ?? "50,100,200,500").split(",")) {
  const representation = asset.representations[band];
  if (what.includes("views")) for (const requested of [representation.validRange.minDenominator, representation.denominator, representation.validRange.maxDenominator]) line(`${band} @${requested}`, measureSuitability(asset, representation, requested, DEFAULT_PRINT_PROFILE));
  if (what.includes("drawings")) for (const drawing of representation.drawings) {
    const drawn = drawingState(asset, Number(band), drawing.id).state.asset;
    line(`${band} ${drawing.id}`, measureSuitability(drawn as never, (drawn as any).representations[band], Number(band), DEFAULT_PRINT_PROFILE));
  }
}

/** 🖨️ Lists every print violation of one authored representation of the candidate at a requested scale (default: the far end of its declared range), with the numbers of `measureSuitability` of the product.
 *
 * `bun print-garden-veranda-house.ts <scale> [requested]` */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const scale = Number(process.argv[2] ?? 500);
const representation = asset.representations[String(scale)];
const requested = Number(process.argv[3] ?? representation.validRange.maxDenominator);
const result = measureSuitability(asset as never, { ...representation, denominator: scale } as never, requested, DEFAULT_PRINT_PROFILE) as { suitable: boolean; minStrokeMm: number; minGapMm: number; minFeatureMm: number; violations: readonly { check: string; shapes: readonly string[]; measuredMm: number; requiredMm: number }[] };
console.log(`1:${scale} at 1:${requested}: suitable ${result.suitable}, stroke ${result.minStrokeMm.toFixed(3)}, gap ${result.minGapMm.toFixed(3)}, feature ${result.minFeatureMm.toFixed(3)} mm`);
for (const v of result.violations) console.log(` ${v.check} ${v.shapes.join(" | ")} ${v.measuredMm.toFixed(3)} < ${v.requiredMm}`);

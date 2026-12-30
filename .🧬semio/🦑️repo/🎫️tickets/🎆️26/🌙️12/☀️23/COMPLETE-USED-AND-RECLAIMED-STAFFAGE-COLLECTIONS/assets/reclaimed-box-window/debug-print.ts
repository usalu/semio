/** 🔬️ [DEBUG] Prints, per pose, the print violations of one scale of the candidate at a requested denominator: `bun debug-print.ts <scale> <requested>`. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const [scale, requested] = [process.argv[2] ?? "500", Number(process.argv[3] ?? 1000)];
for (const pose of asset.poses) {
  const result = measureSuitability(asset, asset.representations[scale], requested, DEFAULT_PRINT_PROFILE, [pose.id]) as { violations: { check: string; shapes: string[]; measuredMm: number }[] };
  console.log(`[DEBUG] ${pose.id}: ${result.violations.map((v) => `${v.check} ${v.shapes.join("+")} ${v.measuredMm.toFixed(3)}`).join("; ") || "clean"}`);
}

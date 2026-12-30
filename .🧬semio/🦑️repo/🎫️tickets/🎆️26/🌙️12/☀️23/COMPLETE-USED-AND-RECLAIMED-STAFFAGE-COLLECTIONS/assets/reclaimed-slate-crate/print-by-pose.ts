/** 🖨️ Prints the print violations of one scale pose by pose, with the place on paper, to find the view a finding comes from. */
import { readFileSync } from "node:fs";
import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

const [file, scale, requested] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const rep = asset.representations[scale!];
for (const pose of asset.poses) {
  const s = measureSuitability(asset as never, rep as never, Number(requested ?? scale), DEFAULT_PRINT_PROFILE, [pose.id]) as { violations: readonly unknown[] };
  console.log(`[DEBUG] ${pose.id} ${JSON.stringify(s.violations)}`);
}

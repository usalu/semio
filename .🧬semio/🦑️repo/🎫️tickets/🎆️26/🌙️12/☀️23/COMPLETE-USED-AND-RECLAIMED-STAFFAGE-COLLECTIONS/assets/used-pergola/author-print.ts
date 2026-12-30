/** 🖨️ Prints the print-suitability violations of one scale of the candidate next to this file at a denominator: `bun author-print.ts <scale> <denominator>`. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const result = measureSuitability(asset as never, asset.representations[process.argv[2]] as never, Number(process.argv[3]), DEFAULT_PRINT_PROFILE) as { violations: readonly unknown[] };
console.log(`[DEBUG] ${JSON.stringify(result.violations)}`);

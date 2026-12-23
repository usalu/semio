import { realpathSync } from "node:fs";
import { join } from "node:path";

/** 🪟️ Prints the overlay folder `repo stage` keeps for one stage. Usage: `bun xlsx-stage-overlay.ts <stage>`. */
const root = process.cwd();
const land = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land");
const { readLandStageV1 } = await import(join(land, "🟦️.ts"));
const { landOverlayBaseV1 } = await import(join(land, "🏠️overlay-base/🟦️.ts"));
const { stageOverlayPathV1 } = await import(join(land, "🎭️stage-run/🟦️.ts"));
const stage = realpathSync(process.argv[2]!);
console.log(stageOverlayPathV1(landOverlayBaseV1(root, process.env), stage, readLandStageV1(stage).lane));

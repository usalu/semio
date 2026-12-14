import { writeGeneratedFileIfChanged } from "../../../🏃️process/📦️packages/🟦️typescript/📦️artifacts/🗂️files/🟦️.ts";
import { BundleScript } from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { readUiAxes } from "../📥️source/🟦️.ts";
import { uiAxesTargets } from "../📋️plan/🟦️.ts";
import { publishUiAxes } from "../📤️publication/🟦️.ts";

/** 🏭️ Refreshes the UI axis projections. */
export class GenerateAxesScript extends BundleScript {
  run(): void {
    const repoRoot = this.repoRoot;
    const axes = readUiAxes(repoRoot);
    publishUiAxes(uiAxesTargets(repoRoot, axes), writeGeneratedFileIfChanged);
    console.log(`ui axes refreshed (${axes.locales.length} locales, ${axes.terminologies.length} terminologies)`);
  }
}

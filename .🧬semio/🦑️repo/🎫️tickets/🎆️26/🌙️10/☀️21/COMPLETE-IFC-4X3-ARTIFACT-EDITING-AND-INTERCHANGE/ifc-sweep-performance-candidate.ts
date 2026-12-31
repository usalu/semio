/** ⚡ Builds the R366 preview with the guarded owned-topology sweep experiment. */
import assert from "node:assert/strict";
import { dirname, resolve } from "node:path";
import { updates as release } from "./ifc-standalone-r366-portable.ts";
import { ifcAdaptiveSweepOverlay } from "./ifc-adaptive-sweep-overlay.ts";
import { appPath } from "./ifc-keyboard-snapshot-overlay.ts";
import { standaloneReleaseCommand } from "./ifc-standalone-release-command.ts";

const updates = new Map(release);
for (const [file, text] of ifcAdaptiveSweepOverlay()) {
  assert.ok(!updates.has(file), file);
  updates.set(file, text);
}
const directory = dirname(appPath);
await standaloneReleaseCommand({
  app: appPath, build: resolve(directory, "build.ts"), html: resolve(directory, "index.html"),
  updates, plan: [], scope: "ifc-owned-preview-adaptive-sweep-experiment", planFile: "ifc-standalone-r967-plan.json",
});

/** 🌊️ Subject of the flow geometry of the 3D model: every check of the former vitest file runs unchanged inside its scenario (🔬️checks/🟦️.ts); the numpy and trimesh oracle (🐍️.py) answers alike.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://trimesh.org
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { runMatching } from "./🧱️vitest/🟦️.ts";
import "./🔬️checks/🟦️.ts";

const holds = (pattern: RegExp) => ({ subject: async () => ({ projection: { holds: (await runMatching(pattern)) > 0 } }) });

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "fixture-rules": holds(/uses the paper sizes, bins and caps/u),
    "synthetic-parts": holds(/: tubes, arrow heads and puffs/u),
    "tube-bend": holds(/ends a tube where the stream bends/u),
    "empty-field": holds(/gives a field without marks no part/u),
    "model-of-asset": holds(/tubes on the streams of the drawings' field/u),
    "budgets-and-integrity": holds(/keeps the flow solids watertight/u),
    clip: holds(/carries the flow of a walking clip/u),
    "caller-animates": holds(/builds no flow where the caller animates/u),
    "glb-viewer": holds(/the GLB is validator-clean/u),
  },
});

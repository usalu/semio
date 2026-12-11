/** 🪨️ Subject of the flow obstacles: every check of the former vitest file runs unchanged inside its scenario (🔬️checks/🟦️.ts); numpy, scipy and trimesh (🐍️.py) are the oracle.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://trimesh.org/trimesh.ray.html
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { runMatching } from "./🧱️vitest/🟦️.ts";
import "./🔬️checks/🟦️.ts";

const holds = (pattern: RegExp) => ({ subject: async () => ({ projection: { holds: (await runMatching(pattern)) > 0 } }) });

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "sphere-potential": holds(/gives the potential flow past a sphere|lets no air through the surface of the sphere/u),
    "sphere-streams": holds(/traces the streams around the sphere/u),
    "impermeable-walls": holds(/lets no air through any wall or the ground/u),
    "porous-foliage": holds(/lets its share of the air through a porous obstacle/u),
    "eye-ray-cast": holds(/what a trimesh ray cast hides, for every eye/u),
    "porous-veil": holds(/veils what lies behind or inside a porous obstacle/u),
    "figure-no-run-through": holds(/derives a small set of walls|holds every vertex of the posed body|runs no stream through the body|runs no parcel through the body/u),
    "figure-hidden-marks": holds(/hides behind the body what trimesh ray casts/u),
    "no-volume-untouched": holds(/leaves the parcels of the same figure without its volume/u),
  },
});

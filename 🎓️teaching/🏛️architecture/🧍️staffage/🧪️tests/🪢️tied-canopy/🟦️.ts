/** 🪢️ Tied canopy: pin at the wall plus a roller along the tie-rod direction; the rod tension equals the anastruct truss axial force and the closed form. The subject solves the canopy with the owned solver; anastruct (`🐍️.py`) is the oracle.
 *
 * @see ./🐍️.py — the anastruct oracle
 * @see ./🥒️.feature — the scenarios
 */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { buildState, loadCase, near } from "../../🔨️modules/🏗️structure/🧰️harness/🟦️.ts";
import { solveStructure } from "../../🔨️modules/🏗️structure/🟦️.ts";

const doc = loadCase("🪢️tied-canopy");
const result = solveStructure(buildState(doc));
const [L, H, P, Q] = [2, 1, 500, 800] as const;
const rad = Math.atan2(-H, L);
const pin = result.reactions.find((r) => r.anchor === "wall-pin")!;
const rod = result.reactions.find((r) => r.anchor === "tie-rod")!;
const along = rod.fxN * Math.cos(rad) + rod.fyN * Math.sin(rad);
const across = -rod.fxN * Math.sin(rad) + rod.fyN * Math.cos(rad);
const stations = result.members["canopy"]!.stations;
const interior = stations.filter((s) => s.s > 1e-9 && s.s < 2 - 1e-9);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "rod-tension": {
      subject: () => {
        const analytic = ((Q * L ** 2) / 2 + (P * L) / 2) * Math.hypot(L, H) / L;
        assert.ok(near(-along, analytic, 1e-9));
        assert.ok(Math.abs(across) < 1e-9);
        return { projection: { tensionN: -along, analyticTensionN: analytic, acrossN: across } };
      },
    },
    "pin-reaction": { subject: () => ({ projection: { pinFxN: pin.fxN, pinFyN: pin.fyN } }) },
    "equilibrium": {
      subject: () => {
        assert.ok(Math.hypot(result.residual.fxN, result.residual.fyN) < 1e-9 * 3000);
        assert.ok(Math.abs(result.residual.mzNm) < 1e-9 * 3000);
        return { projection: { balanced: true } };
      },
    },
    "canopy-axial": {
      subject: () => {
        assert.ok(interior.every((s) => s.axialN < 0));
        for (const s of interior) assert.ok(near(s.axialN, interior[0]!.axialN, 1e-4));
        return { projection: { axialN: interior[0]!.axialN, compressed: interior.every((s) => s.axialN < 0) } };
      },
    },
    "support-moments": {
      subject: () => {
        for (const s of stations.filter((x) => x.s < 1e-9)) assert.ok(Math.abs(s.momentNm) < 1e-9);
        assert.ok(Math.abs(stations.at(-1)!.momentNm) < 1e-6);
        return { projection: { pinNm: stations[0]!.momentNm, tipNm: stations.at(-1)!.momentNm } };
      },
    },
  },
});

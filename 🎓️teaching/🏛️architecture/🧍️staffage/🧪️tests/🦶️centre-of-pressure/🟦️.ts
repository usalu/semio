/** 🦶️ Subject of the centre of pressure of a single footprint contact: the sole moves the pressure point under the centre of mass up to half its length, then tips; anastruct (🐍️.py) is the oracle.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🦶️centre-of-pressure/🔣️.json — the stance and its scenarios
 */
import { strict as assert } from "node:assert";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { buildState, loadCase } from "../../🔨️modules/🏗️structure/🧰️harness/🟦️.ts";
import { solveStructure } from "../../🔨️modules/🏗️structure/🟦️.ts";

const doc = loadCase("🦶️centre-of-pressure");
const solve = (id: string) => solveStructure(buildState(doc, doc.scenarios.find((s) => s.id === id)!));
const round = (value: number): number => Math.round(value * 1e9) / 1e9;
const tips = (notes: readonly { en: string; de: string }[]): boolean => notes.some((n) => n.en.includes("tips") && n.de.includes("kippt"));

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "within-footprint": {
      subject: () => {
        const result = solve("within");
        const foot = result.reactions[0]!;
        assert.ok(Math.abs(foot.cop!.x - result.centreOfMass.x) <= 1e-9 * 10);
        assert.ok(Math.hypot(result.residual.fxN, result.residual.fyN) < 1e-9 * 700);
        assert.ok(Math.abs(result.residual.mzNm) < 1e-9 * 700);
        return { projection: { clamped: tips(result.notes), normalN: round(foot.fyN), baseMomentNm: round(foot.mzNm), copX: round(foot.cop!.x), copUnderCentreOfMass: Math.abs(foot.cop!.x - result.centreOfMass.x) < 1e-9, balanced: Math.hypot(result.residual.fxN, result.residual.fyN) < 1e-9 * 700 && Math.abs(result.residual.mzNm) < 1e-9 * 700, pressurePa: round(foot.pressurePa!) } };
      },
    },
    "beyond-footprint": {
      subject: () => {
        const result = solve("beyond");
        const foot = result.reactions[0]!;
        assert.ok(Math.abs(result.residual.mzNm) > 1);
        assert.ok(result.notes.some((n) => n.en.includes("Unbalanced")));
        return { projection: { clamped: tips(result.notes), copX: round(foot.cop!.x), residualMzNm: round(result.residual.mzNm), unbalancedNoted: result.notes.some((n) => n.en.includes("Unbalanced")), unbalanced: Math.abs(result.residual.mzNm) > 1 } };
      },
    },
    "assumption-notes": {
      subject: () => {
        const notes = solve("within").notes;
        return { projection: { stated: notes.some((n) => n.en.includes("centre of pressure") && n.de.includes("Druckmittelpunkt")) } };
      },
    },
  },
});

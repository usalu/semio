/** ⚖️ Subject of the moment balance: the sideways channel of the rig (`swayMinM`/`swayMaxM` on a joint, offset `dz`), the residual moment about the centre of mass and the verdict of the check rule; numpy (🐍️.py) is the oracle.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/⚖️moment-balance/🔣️.json — the leg, the sway channel and its scenarios
 * @see ../../🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts — the rule */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Bone } from "../../🧬️schema/🟦️.ts";
import { momentBalanceOf, momentResidual, momentTolerance } from "../../🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts";
import { effectiveOffset } from "../../🔨️modules/🦴️rig/🟦️.ts";
import { buildState, loadCase } from "../../🔨️modules/🏗️structure/🧰️harness/🟦️.ts";
import { solveStructure } from "../../🔨️modules/🏗️structure/🟦️.ts";

const doc = loadCase("⚖️moment-balance");
const IDS = ["rest", "over-foot", "past-foot"];
const solve = (id: string) => {
  const state = buildState(doc, doc.scenarios.find((s) => s.id === id)!);
  return { state, structure: solveStructure(state) };
};
const round = (value: number): number => Math.round(value * 1e6) / 1e6 + 0;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "sway-moves-centre": {
      subject: () => ({ projection: { comZ: IDS.map((id) => round(solve(id).structure.centreOfMass.z)) } }),
    },
    "residual-moment": {
      subject: () => ({ projection: IDS.map((id) => { const [mx, my, mz] = momentResidual(solve(id).structure); return { id, mxNm: round(mx), myNm: round(my), mzNm: round(mz) }; }) }),
    },
    "rule-verdict": {
      subject: () => {
        const first = solve("rest").structure;
        return { projection: { toleranceNm: round(momentTolerance(first)), verdicts: IDS.map((id) => { const { state, structure } = solve(id); const balance = momentBalanceOf(state.asset, 0, structure)!; return { id, cause: balance.cause ?? null, overhangM: round(balance.overhangM ?? 0) }; }) } };
      },
    },
    limits: {
      subject: () => {
        const bone = { joint: { type: "revolute", swayMinM: -0.05, swayMaxM: 0.05 } } as unknown as Bone;
        return { projection: [0.2, -0.2, 0.03].map((dz) => round(effectiveOffset(bone, { dz }).dz)) };
      },
    },
  },
});

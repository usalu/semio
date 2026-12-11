/** 🏗️ Cantilever (L = 2 m, tip load 1 kN, self-weight off): reactions, hogging moment, constant shear, stress and tip deflection against anastruct and the closed form PL³/3EI.
 *
 * The subject answers with the owned solver and the stored oracle values; `🐍️.py` answers the same statements with anastruct.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the anastruct oracle that writes `🧫️fixtures/🏗️cantilever/🔣️.json`
 * @see https://anastruct.readthedocs.io
 */
import { ok, strictEqual } from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { buildState, loadCase, near } from "../../🔨️modules/🏗️structure/🧰️harness/🟦️.ts";
import { solveStructure } from "../../🔨️modules/🏗️structure/🟦️.ts";

const doc = loadCase("🏗️cantilever");
const oracle = doc.oracle.values as Record<string, number>;
const result = solveStructure(buildState(doc));
const beam = result.members["beam"]!;
const rootStations = beam.stations.filter((x) => x.s < 1e-9);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "wall-reaction": {
      subject: () => {
        const wall = result.reactions[0]!;
        ok(wall.active);
        ok(near(wall.fyN, 1000, 1e-12));
        ok(near(wall.mzNm, 2000, 1e-12));
        ok(Math.abs(wall.fxN) < 1e-9);
        ok(near(wall.fyN, oracle["reactionFyN"]!, 1e-9));
        ok(near(wall.mzNm, oracle["reactionMomentNm"]!, 1e-9));
        return { projection: { active: true, verticalIsLoad: true, momentIsLoadTimesSpan: true, noHorizontal: true, equalsAnastruct: true } };
      },
    },
    equilibrium: {
      subject: () => {
        ok(Math.hypot(result.residual.fxN, result.residual.fyN) < 1e-9 * 1000);
        ok(Math.abs(result.residual.mzNm) < 1e-9 * 2000);
        return { projection: { forceResidualVanishes: true, momentResidualVanishes: true } };
      },
    },
    "diagram-stations": {
      subject: () => {
        ok(beam.stations.length >= 24);
        for (const s of beam.stations.filter((x) => x.s > 1e-9)) ok(near(s.momentNm, -1000 * (2 - s.s), 1e-9, 1e-9));
        for (const s of beam.stations.filter((x) => x.s > 1e-9 && x.s < 2 - 1e-9)) ok(near(s.shearN, 1000, 1e-9));
        const [inclusive, exclusive] = rootStations;
        ok(Math.abs(inclusive!.momentNm) < 1e-9);
        ok(near(exclusive!.momentNm, oracle["rootMomentNm"]!, 1e-9));
        ok(near(exclusive!.shearN, oracle["shearN"]!, 1e-9));
        ok(beam.stations.every((s) => Math.abs(s.axialN) < 1e-9));
        return { projection: { enoughStations: true, momentIsHogging: true, shearIsConstant: true, freeEndMomentVanishes: true, rootMomentEqualsAnastruct: true, rootShearEqualsAnastruct: true, axialVanishes: true } };
      },
    },
    "extreme-fibre-stress": {
      subject: () => {
        const root = rootStations[1]!;
        ok(near(root.stressMaxPa!, oracle["rootStressPa"]!, 1e-9));
        ok(near(root.stressMinPa!, -oracle["rootStressPa"]!, 1e-9));
        return { projection: { maximumEqualsAnastruct: true, minimumEqualsNegatedAnastruct: true } };
      },
    },
    "tip-deflection": {
      subject: () => {
        const tip = beam.deflection!.at(-1)!;
        ok(Math.abs(tip.x - 2) < 0.5e-12);
        ok(Math.abs(tip.y / oracle["tipDeflectionM"]! - 1) < 5e-3);
        ok(Math.abs(tip.y / oracle["analyticTipDeflectionM"]! - 1) < 1e-4);
        ok(tip.y < 0);
        strictEqual(JSON.stringify(beam.deflection![0]), JSON.stringify({ x: 0, y: 0 }));
        return { projection: { tipAtSpan: true, withinHalfPercentOfAnastruct: true, withinClosedForm: true, downward: true, wallDoesNotDeflect: true } };
      },
    },
    "quasi-static-label": {
      subject: () => {
        ok(result.notes.some((n) => n.en.includes("quasi-static")));
        ok(result.notes.some((n) => n.de.includes("quasi-statisch")));
        strictEqual(result.dynamics, "quasi-static");
        strictEqual(result.inertialForces.length, 0);
        return { projection: { englishNote: true, germanNote: true, quasiStatic: true, noInertialForces: true } };
      },
    },
  },
});

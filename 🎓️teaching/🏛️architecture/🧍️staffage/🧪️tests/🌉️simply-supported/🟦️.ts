/** 🌉️ Simply supported beam (L = 4 m, self-weight UDL 1 kN/m plus 5 kN at midspan): reactions, moment diagram and midspan deflection against anastruct and the closed forms.
 * @see ./🐍️.py — the anastruct oracle that also writes `🧫️fixtures/🌉️simply-supported/🔣️.json`
 * @see ./🥒️.feature — the language-agnostic specification
 * @see https://anastruct.readthedocs.io */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { buildState, loadCase, near } from "../../🔨️modules/🏗️structure/🧰️harness/🟦️.ts";
import { solveStructure } from "../../🔨️modules/🏗️structure/🟦️.ts";

const doc = loadCase("🌉️simply-supported");
const oracle = doc.oracle.values as Record<string, number> & { stationMomentNm: Record<string, number> };
const result = solveStructure(buildState(doc));
const beam = result.members["beam"]!;
const at = (s: number) => beam.stations.filter((x) => Math.abs(x.s - s) < 1e-9);
const round = (value: number, digits = 6): number => Math.round(value * 10 ** digits) / 10 ** digits + 0;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    reactions: {
      subject: () => {
        const [pin, roller] = result.reactions;
        assert.ok(near(pin!.fyN, oracle["reactionLeftFyN"]!, 1e-9));
        assert.ok(near(roller!.fyN, oracle["reactionRightFyN"]!, 1e-9));
        assert.ok(near(pin!.fyN + roller!.fyN, 9000, 1e-12));
        assert.ok(Math.abs(pin!.fxN) < 1e-9);
        assert.ok(Math.abs(pin!.mzNm) < 1e-9);
        assert.ok(Math.abs(result.residual.fyN) < 1e-9 * 9000);
        assert.ok(Math.abs(result.residual.mzNm) < 1e-9 * 36000);
        return { projection: { reactionsN: [round(pin!.fyN, 3), round(roller!.fyN, 3)], pinFreeOfHorizontalAndMoment: true, balanced: true } };
      },
    },
    "maximum-moment": {
      subject: () => {
        const max = Math.max(...beam.stations.map((s) => s.momentNm));
        assert.ok(near(max, 7000, 1e-9));
        assert.ok(Math.abs(max / oracle["maxMomentNm"]! - 1) < 5e-3);
        assert.ok(near(max, oracle["analyticMaxMomentNm"]!, 1e-9));
        assert.equal(at(2).length, 2);
        return { projection: { maxMomentNm: round(max, 3), stationsAtMidspan: at(2).length } };
      },
    },
    "station-moments": {
      subject: () => ({
        projection: Object.fromEntries(
          Object.entries(oracle.stationMomentNm).map(([s, m]) => {
            const got = at(Number(s)).at(-1)!.momentNm;
            assert.ok(near(got, m, 1e-9, 1e-7));
            return [s, round(got, 3)];
          }),
        ),
      }),
    },
    "shear-jump": {
      subject: () => {
        const [before, after] = at(2);
        assert.ok(near(before!.shearN - after!.shearN, 5000, 1e-9));
        return { projection: { shearJumpN: round(before!.shearN - after!.shearN, 3) } };
      },
    },
    "midspan-deflection": {
      subject: () => {
        const mid = beam.deflection!.find((p) => Math.abs(p.x - 2) < 1e-9)!;
        assert.ok(Math.abs(mid.y / oracle["midDeflectionM"]! - 1) < 5e-3);
        assert.ok(Math.abs(mid.y / oracle["analyticMidDeflectionM"]! - 1) < 1e-4);
        assert.ok(Math.abs(beam.deflection![0]!.y) < 5e-13);
        assert.ok(Math.abs(beam.deflection!.at(-1)!.y) < 5e-13);
        return { projection: { midDeflectionMm: round(mid.y * 1000, 2), endsFixed: true } };
      },
    },
    "self-weight": {
      subject: () => {
        assert.ok(result.segmentWeights.length >= 16);
        assert.ok(near(result.segmentWeights.reduce((a, f) => a - f.fyN, 0), 4000, 1e-12));
        assert.ok(near(result.centreOfMass.x, 2, 1e-12));
        return { projection: { atLeastSixteen: true, totalN: 4000, centreOfMassX: 2 } };
      },
    },
  },
});

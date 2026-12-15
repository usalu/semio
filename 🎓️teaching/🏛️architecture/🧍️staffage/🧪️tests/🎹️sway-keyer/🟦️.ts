/** 🎹️ Subject of the sway keyer: the stance weights from the declared contact spans, the stance target, the hip abduction and the cart-table centre of mass; numpy (🐍️.py) is the oracle.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🎹️sway-keyer/🔣️.json — the spans, the feet and the instants
 * @see ../../🔨️modules/🗂️catalog/🩺️check/⚖️moment/🎹️keyer/🟦️.ts — the keyer */
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { PENDULUM_SAMPLES, alongTarget, anchorWeights, drawnIn, footIntervals, hipAbductionDeg, pendulumCentre, stanceTarget, stanceWeights } from "../../🔨️modules/🗂️catalog/🩺️check/⚖️moment/🎹️keyer/🟦️.ts";

const doc = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🎹️sway-keyer/🔣️.json", import.meta.url), "utf8"));
const intervals = footIntervals(doc.spans, doc.footOf, doc.durationS, doc.loop);
const round = (value: number): number => Math.round(value * 1e6) / 1e6 + 0;
const weightsAt = (t: number) => stanceWeights(intervals, doc.durationS, doc.loop, t);
const feet = ["foot-l", "foot-r"];

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "stance-weights": { subject: () => ({ projection: doc.times.map((t: number) => ({ t, weights: feet.map((foot) => round(weightsAt(t)[foot]!)) })) }) },
    "stance-target": {
      subject: () => {
        const placed = Object.fromEntries(feet.map((foot) => [foot, drawnIn(doc.footZM[foot], doc.stepHalfWidthM)]));
        return { projection: doc.times.map((t: number) => ({ t, targetM: round(stanceTarget(weightsAt(t), placed, doc.reach)) })) };
      },
    },
    "along-target": {
      subject: () => ({
        projection: doc.times.map((t: number) => ({ t, targetM: round(alongTarget(weightsAt(t), doc.footOf, anchorWeights(doc.spans, doc.durationS, doc.loop, doc.along.rampS, t), doc.along.anchorXM)!) })),
      }),
    },
    "hip-abduction": { subject: () => ({ projection: doc.hip.shiftM.map((shift: number) => round(hipAbductionDeg(shift, doc.hip.legM))) }) },
    "pendulum-centre": {
      subject: () => {
        const placed = Object.fromEntries(feet.map((foot) => [foot, drawnIn(doc.footZM[foot], doc.stepHalfWidthM)]));
        const centre = pendulumCentre((t) => stanceTarget(weightsAt(t), placed, doc.reach), doc.durationS, doc.loop, doc.pendulum.heightM, doc.pendulum.gravityMS2);
        return { projection: doc.pendulum.indices.map((j: number) => ({ j, centreM: round(centre((j * doc.durationS) / PENDULUM_SAMPLES)) })) };
      },
    },
  },
});

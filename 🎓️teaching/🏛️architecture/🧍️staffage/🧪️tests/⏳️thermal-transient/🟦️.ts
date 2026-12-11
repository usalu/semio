/** ⏳️ Transient thermal response: first-order response with heat capacity against scipy `solve_ivp` of the nonlinear balance (the oracle, 🐍️.py), monotone approach without oscillation, purity (scrub = play),
 * periodic response of a looping clip, slow body core against fast skin, invariance under the drawing scale.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://docs.scipy.org/doc/scipy/reference/generated/scipy.integrate.solve_ivp.html
 */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import fixture from "../../🧫️fixtures/⏳️thermal-transient/🔣️.json" with { type: "json" };
import environments from "../../🗂️catalog/🌤️environments/🔣️.json" with { type: "json" };
import type { Environment } from "../../🧬️schema/🟦️.ts";
import { type ThermalFixture, catalogAsset, thermalState } from "../../🧫️fixtures/🌡️thermal/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { historyPlan, relax, solveThermal, solveThermalAt } from "../../🔨️modules/🌡️thermal/🟦️.ts";
import type { EnvironmentTimeline } from "../../🔨️modules/🔗️contracts/🟦️.ts";

type Expected = { initialC: number; finalSteadyC: number; responseC: number[] };
const fx = fixture as unknown as ThermalFixture & { timesS: number[]; expected: Record<string, Expected> };
const env = fx.asset.thermal.environment as Environment;
const PLATES = ["sunlit-plate", "heated-plate"];
const inputsAt = (t: number) => ({ activityMet: 0, externalWorkW: 0, operating: { power: t > 0 ? 1 : 0 }, regions: { "sunlit-plate": { exposedFraction: 1, sunlitFraction: t > 0 ? 1 : 0 }, "heated-plate": { exposedFraction: 1, sunlitFraction: 0 } }, emitters: {}, breathing: null, passengers: {} });
const at = (t: number) => thermalState({ asset: fx.asset, state: { timeS: t, thermal: inputsAt(t), anchors: {}, bones: {} } });
const solveAt = (t: number) => solveThermal(at(t), env, { history: (time) => ({ inputs: inputsAt(time) }) });
const round = (value: number, digits: number): number => Math.round(value * 10 ** digits) / 10 ** digits;

const human = () => catalogAsset("walking-commuter");
const room = () => environments.presets.find((p) => p.id === "office-neutral")!.environment as Environment;
const cold = () => environments.presets.find((p) => p.id === "winter-overcast")!.environment as Environment;
const timeline = (): EnvironmentTimeline => ({ keys: [{ t: 0, environment: room(), ease: "step" }, { t: 1, environment: cold(), ease: "step" }] });

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "step-response": {
      subject: () => ({
        projection: PLATES.map((id) => {
          const e = fx.expected[id]!;
          fx.timesS.forEach((t, i) => assert.ok(Math.abs(solveAt(t).regions[id]!.surfaceTempC - e.responseC[i]!) < fx.tolerances.responseK!, `${id} response at ${t}`));
          assert.ok(Math.abs(solveAt(0).regions[id]!.surfaceTempC - e.initialC) < fx.tolerances.steadyK!);
          assert.ok(Math.abs(solveAt(3600).regions[id]!.steadyTempC - e.finalSteadyC) < fx.tolerances.steadyK!);
          return { id, responseWithinTolerance: true, steadyStatesWithinTolerance: true };
        }),
      }),
    },
    "monotone-approach": {
      subject: () => ({
        projection: PLATES.map((id) => {
          let last = -Infinity;
          for (let t = 5; t <= 4000; t += 47) {
            const r = solveAt(t).regions[id]!;
            assert.ok(r.surfaceTempC >= last - 1e-9);
            assert.ok(r.surfaceTempC <= r.steadyTempC + 1e-6);
            last = r.surfaceTempC;
          }
          return { id, monotone: true, belowSteady: true };
        }),
      }),
    },
    "time-constant": {
      subject: () => ({
        projection: PLATES.map((id) => {
          const e = fx.expected[id]!;
          const tau = solveAt(3600).regions[id]!.timeConstantS;
          const frac = (solveAt(tau).regions[id]!.surfaceTempC - e.initialC) / (e.finalSteadyC - e.initialC);
          assert.ok(frac > 0.55);
          assert.ok(frac < 0.72);
          assert.ok(tau > 100);
          return { id, fractionInBand: true, timeConstantAbove100s: true };
        }),
      }),
    },
    "exact-exponential": {
      subject: () => {
        assert.ok(Math.abs(relax(0, 10, 100, 100) - 10 * (1 - Math.exp(-1))) < 5e-13);
        assert.equal(relax(0, 10, 1e9, 1), 10);
        assert.equal(relax(3, 10, 5, 0), 10);
        return { projection: { oneTimeConstant: round(relax(0, 10, 100, 100), 10), hugeStep: relax(0, 10, 1e9, 1), zeroTimeConstant: relax(3, 10, 5, 0) } };
      },
    },
    "history-plan": {
      subject: () => {
        const a = historyPlan(5000, 600);
        const b = historyPlan(5001, 600);
        assert.ok(b.times.slice(0, -1).every((t, i) => t === a.times[i] || i >= a.times.length - 1));
        assert.deepEqual(historyPlan(5000, 600), a);
        assert.equal(a.times[a.times.length - 1], 5000);
        assert.ok(a.times.length <= 181);
        return { projection: { startS: a.startS, stepS: a.stepS, count: a.times.length, sharedGrid: true, pure: true, endsAtTime: true, atMost181: true } };
      },
    },
    "scrub-equals-play": {
      subject: () => {
        const forward = [200, 700, 1500, 3000].map((t) => solveAt(t).regions["heated-plate"]!.surfaceTempC);
        const shuffled = [3000, 200, 1500, 700].map((t) => solveAt(t).regions["heated-plate"]!.surfaceTempC);
        assert.equal(shuffled[1], forward[0]);
        assert.equal(shuffled[3], forward[1]);
        assert.equal(shuffled[2], forward[2]);
        assert.equal(shuffled[0], forward[3]);
        return { projection: { identical: true } };
      },
    },
    "body-cooling": {
      subject: () => {
        const state = (t: number) => ({ ...evaluate(human(), { kind: "pose", pose: "standing" }, undefined), timeS: t });
        const skin = [0, 300, 900, 3600].map((t) => solveThermal(state(t), timeline()).regions["coat"]!.skinTempC!);
        const core = [0, 300, 900, 3600].map((t) => solveThermal(state(t), timeline()).body!.coreTempC);
        for (let i = 1; i < skin.length; i++) assert.ok(skin[i]! <= skin[i - 1]! + 1e-9);
        assert.ok(skin[0]! - skin[2]! > 0.5);
        assert.ok(Math.abs(core[0]! - core[1]!) < 0.2);
        assert.ok(Math.abs(core[3]! - core[0]!) < 1.5);
        return { projection: { skinNeverWarms: true, skinFallsOver0p5K: true, coreSteadyIn5min: true, coreWithin1p5KInAnHour: true } };
      },
    },
    "clip-periodic": {
      subject: () => {
        const clip = human().clips.find((c) => c.loop)!;
        const a = solveThermalAt(human(), { kind: "clip", clip: clip.id, timeS: 3 * clip.durationS + 0.3 }, cold());
        const b = solveThermalAt(human(), { kind: "clip", clip: clip.id, timeS: 4 * clip.durationS + 0.3 }, cold());
        assert.ok(Math.abs(a.regions["coat"]!.surfaceTempC - b.regions["coat"]!.surfaceTempC) < 0.05);
        assert.ok(Math.abs(a.body!.coreTempC - b.body!.coreTempC) < 0.05);
        return { projection: { coatPeriodic: true, corePeriodic: true } };
      },
    },
    "clip-purity": {
      subject: () => {
        const clip = human().clips.find((c) => c.loop)!;
        const q = (t: number) => solveThermalAt(human(), { kind: "clip", clip: clip.id, timeS: t }, cold()).regions["coat"]!.surfaceTempC;
        const x = q(2.5);
        q(7.1);
        assert.equal(q(2.5), x);
        return { projection: { identical: true } };
      },
    },
    "scale-independence": {
      subject: () => {
        const query = { kind: "pose", pose: "standing" } as const;
        const base = solveThermal(evaluate(human(), query), cold());
        for (const denominator of [200, 100, 50] as const) assert.deepEqual(solveThermal(evaluate(human(), query, { kind: "scale", scale: { denominator } }), cold()), base);
        return { projection: { identicalAtScales: [200, 100, 50] } };
      },
    },
  },
});

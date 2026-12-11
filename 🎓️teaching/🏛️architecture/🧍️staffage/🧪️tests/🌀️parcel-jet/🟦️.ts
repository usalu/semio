/** 🌀️ Parcel model: the isothermal momentum jet follows the closed-form top-hat round-jet law, and jet, hot jet and condensing puff match scipy's re-integration of the parcel ODE (the oracle, 🐍️.py).
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://docs.scipy.org/doc/scipy/reference/generated/scipy.integrate.solve_ivp.html
 */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import fixture from "../../🧫️fixtures/🌀️parcel-jet/🔣️.json" with { type: "json" };
import { SCENARIOS, scenario } from "../../🧫️fixtures/💨️transport/🟦️.ts";
import { solveTransport } from "../../🔨️modules/💨️transport/🟦️.ts";

type Row = { ageS: number; x: number; y: number; ux: number; uy: number; radiusM: number; excessK: number; vapourExcessKgPerKg: number; condensateKgPerKg: number };
const expected = fixture.expected as unknown as Record<string, Row[]>;
const calm = SCENARIOS.environments["calm-cold"];
const BIRTH_S = 4 / 120;

function parcelAt(caseId: string, ageS: number) {
  const c = fixture.cases.find((x) => x.id === caseId)!;
  const base = scenario("machine", { operating: { engine: [[0, 1]] } });
  const asset = { ...base.asset, thermal: { ...base.asset.thermal, emitters: [{ ...base.asset.thermal.emitters[0]!, ...c.emitter }] } };
  const field = solveTransport(asset, { kind: "pose", pose: "idle", timeS: BIRTH_S + ageS }, calm, { ...base.options, turbulence: fixture.turbulence });
  const parcel = field.parcels.find((p) => p.id === "exhaust#0");
  if (parcel === undefined) throw new Error(`parcel exhaust#0 not alive at age ${ageS}`);
  return { parcel, asset };
}

function reintegration(id: string) {
  return () => {
    for (const row of expected[id]!) {
      const { parcel } = parcelAt(id, row.ageS);
      const rel = fixture.tolerances.relative;
      assert.ok(Math.abs(parcel.at.x - row.x) < fixture.tolerances.positionM, `${id} x at ${row.ageS}`);
      assert.ok(Math.abs(parcel.at.y - row.y) < fixture.tolerances.positionM, `${id} y at ${row.ageS}`);
      assert.ok(Math.abs(parcel.radiusM / row.radiusM - 1) < rel, `${id} radius at ${row.ageS}`);
      assert.ok(Math.abs(parcel.excessK - row.excessK) < fixture.tolerances.excessK, `${id} excess at ${row.ageS}`);
      assert.ok(Math.abs(parcel.velocity.x - row.ux) < rel * Math.max(1, Math.abs(row.ux)), `${id} ux at ${row.ageS}`);
      assert.ok(Math.abs(parcel.condensateKgPerKg - row.condensateKgPerKg) * 1000 < fixture.tolerances.condensateGKg, `${id} condensate at ${row.ageS}`);
    }
    return { projection: { id, ages: expected[id]!.map((row) => row.ageS), matchesReintegration: true } };
  };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "closed-form-law": {
      subject: () => {
        const c = fixture.cases[0]!;
        const r0 = c.emitter.diameterM / 2;
        const u0 = c.emitter.volumeFlowM3S / (Math.PI * r0 * r0);
        for (const age of c.ages) {
          const { parcel } = parcelAt("momentum-jet", age);
          const x = Math.abs(parcel.at.x - 1.8);
          const analytic = (r0 / (2 * fixture.alphaJet)) * (Math.sqrt(1 + (4 * fixture.alphaJet * u0 * age) / r0) - 1);
          assert.ok(Math.abs(x / analytic - 1) < fixture.tolerances.analyticRelative, `distance at ${age}`);
          const speed = Math.hypot(parcel.velocity.x, parcel.velocity.y);
          assert.ok(Math.abs(speed / (u0 / (1 + (2 * fixture.alphaJet * analytic) / r0)) - 1) < fixture.tolerances.analyticRelative, `speed at ${age}`);
          assert.ok(Math.abs(parcel.radiusM / (r0 + 2 * fixture.alphaJet * analytic) - 1) < fixture.tolerances.analyticRelative, `radius at ${age}`);
        }
        return { projection: { id: c.id, ages: c.ages, followsClosedForm: true } };
      },
    },
    "momentum-jet": { subject: reintegration("momentum-jet") },
    "hot-jet": { subject: reintegration("hot-jet") },
    "condensing-puff": { subject: reintegration("condensing-puff") },
    "condensate-dilution": {
      subject: () => {
        const early = parcelAt("condensing-puff", 0.3).parcel;
        assert.ok(early.condensateKgPerKg > 1e-4);
        const late = expected["condensing-puff"]!.at(-1)!;
        assert.ok(late.condensateKgPerKg < early.condensateKgPerKg);
        return { projection: { earlyAboveThreshold: true, lateBelowEarly: true } };
      },
    },
  },
});

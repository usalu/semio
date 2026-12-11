/** 🍃️ Penman–Monteith: the combination equation with the FAO-56 reference-crop resistances against the published example 18 and pyet `pm_fao56` (the oracle, 🐍️.py).
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://pyet.readthedocs.io
 */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import fixture from "../../🧫️fixtures/🍃️penman-monteith/🔣️.json" with { type: "json" };
import { penmanMonteith } from "../../🔨️modules/🌡️thermal/🟦️.ts";

type Case = { id: string; tmean: number; u2: number; rn: number; ea: number; es: number; elevation: number; pyet: number; published?: number };
const fx = fixture as unknown as { tolerances: { relative: number; publishedRelative: number }; cases: Case[] };
const FAO_LAMBDA = 2.45e6;
const pressureKpa = (z: number): number => 101.3 * ((293 - 0.0065 * z) / 293) ** 5.26;

function etMmPerDay(c: Case, surfaceResistance = 70): number {
  const le = penmanMonteith({ netRadiationWM2: (c.rn * 1e6) / 86400, groundHeatWM2: 0, airTempC: c.tmean, pressurePa: pressureKpa(c.elevation) * 1000, vapourPressurePa: c.ea * 1000, vapourPressureDeficitPa: (c.es - c.ea) * 1000, aerodynamicResistanceSM: 208 / c.u2, surfaceResistanceSM: surfaceResistance });
  return (le * 86400) / FAO_LAMBDA;
}

const example = (): Case => fx.cases.find((x) => x.id === "fao56-example-18")!;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "pyet-agreement": {
      subject: () => ({
        projection: fx.cases.map((c) => {
          const et = etMmPerDay(c);
          assert.ok(Math.abs(et / c.pyet - 1) < fx.tolerances.relative, `${c.id} within pyet tolerance`);
          return { id: c.id, withinTolerance: true };
        }),
      }),
    },
    "published-example": {
      subject: () => {
        const c = example();
        assert.ok(Math.abs(etMmPerDay(c) / c.published! - 1) < fx.tolerances.publishedRelative, "published FAO-56 example 18");
        return { projection: { id: c.id, withinPublished: true } };
      },
    },
    "surface-resistance": {
      subject: () => {
        const c = fx.cases[0]!;
        const [free, reference, dense, closed] = [0, 70, 200, 1e6].map((r) => etMmPerDay(c, r));
        assert.ok(dense! < reference!);
        assert.ok(reference! < free!);
        assert.ok(closed! < 0.05);
        return { projection: { id: c.id, fallsWithResistance: true, closedBelowBound: true } };
      },
    },
  },
});

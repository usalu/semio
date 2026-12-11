/** 🛋️ Subject of the ISO 7730 comfort: PMV and PPD of the owned model, clo and met conversions (ISO 9920, ISO 8996), validity limits and the clothing insulation read back from an asset; pythermalcomfort (🐍️.py) is the oracle.
 * @see ./🥒️.feature */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import fixture from "../../🧫️fixtures/🛋️pmv-comfort/🔣️.json" with { type: "json" };
import gagge from "../../🧫️fixtures/🫀️two-node-gagge/🔣️.json" with { type: "json" };
import type { Asset, Environment } from "../../🧬️schema/🟦️.ts";
import { CLO_M2KW, MET_WM2_ISO, bodyComfort, clothingInsulationClo, cloToM2KW, m2KWToClo, metToWM2, pmvPpd, relativeAirSpeedMS, sensationOf } from "../../🔨️modules/🌡️thermal/🟦️.ts";

type Case = { id: string; inputs: { tdb: number; tr: number; v: number; rh: number; met: number; clo: number }; expected: { pmv: number; ppd: number; tsv: string } };
const fx = fixture as unknown as { tolerances: { pmv: number; ppdPercent: number }; cases: Case[] };
const run = (c: Case) => pmvPpd({ airTempC: c.inputs.tdb, meanRadiantTempC: c.inputs.tr, relativeAirSpeedMS: c.inputs.v, relativeHumidity: c.inputs.rh / 100, met: c.inputs.met, clo: c.inputs.clo });
const round = (value: number, digits: number): number => Number(value.toFixed(digits));
type GaggeCase = { id: string; inputs: { clo: number; tdb: number; v: number; rh: number; met: number }; asset: { thermal: Asset["thermal"] } };
const gaggeCases = (gagge as unknown as { cases: GaggeCase[] }).cases;
const base = { airTempC: 22, meanRadiantTempC: 22, relativeAirSpeedMS: 0.1, relativeHumidity: 0.5, met: 1.2, clo: 0.6 };
const vote = (patch: Partial<typeof base>) => pmvPpd({ ...base, ...patch }).pmv;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "pmv-ppd-cases": {
      subject: () => {
        const results = fx.cases.map((c) => ({ c, r: run(c) }));
        return {
          raw: JSON.stringify(Object.fromEntries(results.map(({ c, r }) => [c.id, { pmv: r.pmv, ppd: r.ppdPercent, sensation: r.sensation }]))),
          projection: Object.fromEntries(results.map(({ c, r }) => [c.id, { pmvOk: Math.abs(r.pmv - c.expected.pmv) < fx.tolerances.pmv, ppdOk: Math.abs(r.ppdPercent - c.expected.ppd) < fx.tolerances.ppdPercent, sensation: r.sensation }])),
        };
      },
    },
    "unit-conversions": {
      subject: () => ({ projection: { cloM2KW: CLO_M2KW, metWM2: MET_WM2_ISO, oneClo: round(cloToM2KW(1), 12), roundTrip: round(m2KWToClo(cloToM2KW(0.73)), 12), metToWatts: round(metToWM2(1.2), 10) } }),
    },
    "relative-air-speed": {
      subject: () => ({ projection: [0.9, 1, 2].map((met) => round(relativeAirSpeedMS(0.1, met), 12)) }),
    },
    "validity-limits": {
      subject: () => {
        const cold = run(fx.cases.find((c) => c.id === "outdoor-cold-extrapolated")!);
        const found = new Set(cold.violations);
        return { projection: { neutralValid: run(fx.cases[0]!).valid, coldValid: cold.valid, airOutside: found.has("air temperature outside 10..30 C"), radiantOutside: found.has("mean radiant temperature outside 10..40 C"), voteOutside: found.has("PMV outside -2..+2") } };
      },
    },
    "monotone-response": {
      subject: () => ({ projection: { warmerAir: vote({ airTempC: 24 }) > vote({}), warmerRadiant: vote({ meanRadiantTempC: 30 }) > vote({}), moreActivity: vote({ met: 1.8 }) > vote({}), moreClothing: vote({ clo: 1 }) > vote({}), moreWind: vote({ relativeAirSpeedMS: 0.8 }) < vote({}) } }),
    },
    "ppd-floor-and-classes": {
      subject: () => ({ projection: { everyPpdAtLeastFive: fx.cases.every((c) => run(c).ppdPercent >= 5), classes: [-3, -2, -1, 0, 1, 2, 3].map(sensationOf) } }),
    },
    "clothing-readback": {
      subject: () => {
        const rows = gaggeCases.map((c) => {
          const asset = { thermal: { ...c.asset.thermal, passengers: [] } } as unknown as Asset;
          const clo = clothingInsulationClo(asset)!;
          const env = c.asset.thermal.environment as Environment;
          const r = bodyComfort(asset, env, c.inputs.met)!;
          const direct = pmvPpd({ airTempC: env.airTempC, meanRadiantTempC: env.meanRadiantTempC, relativeAirSpeedMS: relativeAirSpeedMS(env.windMS, c.inputs.met), relativeHumidity: env.relativeHumidity, met: c.inputs.met, clo: c.inputs.clo });
          assert.ok(Math.abs(r.pmv - direct.pmv) < 1e-9);
          return { id: c.id, clo, pmv: r.pmv, cloReadBack: Math.abs(clo - c.inputs.clo) < 1e-9 };
        });
        return { raw: JSON.stringify(Object.fromEntries(rows.map((row) => [row.id, { clo: row.clo, pmv: row.pmv }]))), projection: Object.fromEntries(rows.map((row) => [row.id, { cloReadBack: row.cloReadBack, pmvAgrees: true }])) };
      },
    },
    "asset-without-body": {
      subject: () => ({ projection: { clothingInsulationClo: clothingInsulationClo({ thermal: { body: undefined, passengers: [], regions: [] } } as unknown as Asset) } }),
    },
  },
});

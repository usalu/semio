/** ☁️ Condensation: saturation, enthalpy and the mixing-line condensate of exhaled and ambient air against CoolProp (the oracle, 🐍️.py).
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://coolprop.org/fluid_properties/HumidAir.html
 */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import fixture from "../../🧫️fixtures/☁️condensation/🔣️.json" with { type: "json" };
import { enthalpy, humidityRatio, moistFrom, saturationPressurePa, saturationRatio } from "../../🔨️modules/💨️transport/🌫️air/🟦️.ts";

type Mixing = { ambientTempC: number; ambientRelativeHumidity: number; fraction: number; tempC: number; liquid: number; saturated: boolean };
const expected = fixture.expected as unknown as { mixing: Mixing[]; saturation: { tempC: number; humidityRatio: number; enthalpy: number }[]; ambient: { tempC: number; humidityRatio: number; enthalpy: number }[] };
const p = fixture.pressurePa;
const state = (tC: number, rh: number) => {
  const w = humidityRatio(rh * saturationPressurePa(tC), p);
  return { w, h: enthalpy(tC, w, 0) };
};
const mixed = (row: Mixing) => {
  const e = state(fixture.exhaled.tempC, fixture.exhaled.relativeHumidity);
  const a = state(row.ambientTempC, row.ambientRelativeHumidity);
  return moistFrom(row.fraction * e.h + (1 - row.fraction) * a.h, row.fraction * e.w + (1 - row.fraction) * a.w, p);
};
const close = (a: number, b: number, digits: number): boolean => Math.abs(a - b) < 10 ** -digits / 2;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "saturation-humidity-ratio": {
      subject: () => {
        for (const s of expected.saturation) assert.ok(Math.abs(saturationRatio(s.tempC, p) / s.humidityRatio - 1) < fixture.tolerances.saturationRel);
        return { projection: { states: expected.saturation.length, withinTolerance: true } };
      },
    },
    "saturation-enthalpy": {
      subject: () => {
        const offset = expected.saturation[0]!.enthalpy - enthalpy(expected.saturation[0]!.tempC, saturationRatio(expected.saturation[0]!.tempC, p), 0);
        for (const s of expected.saturation) assert.ok(Math.abs(enthalpy(s.tempC, saturationRatio(s.tempC, p), 0) + offset - s.enthalpy) < fixture.tolerances.enthalpyRel * Math.abs(s.enthalpy) + 150);
        return { projection: { states: expected.saturation.length, withinTolerance: true } };
      },
    },
    "mixing-line": {
      subject: () => {
        let condensing = 0;
        for (const row of expected.mixing) {
          const ours = mixed(row);
          assert.ok(Math.abs(ours.tC - row.tempC) < fixture.tolerances.tempK);
          assert.ok(Math.abs(ours.wl - row.liquid) * 1000 < fixture.tolerances.condensateGKg);
          assert.equal(ours.wl > 0, row.saturated);
          if (row.saturated) condensing++;
        }
        assert.ok(condensing > 10);
        return { projection: { rows: expected.mixing.length, withinTolerance: true, flagsAgree: true, manyCondense: true } };
      },
    },
    conservation: {
      subject: () => {
        for (const row of expected.mixing) {
          const e = state(fixture.exhaled.tempC, fixture.exhaled.relativeHumidity);
          const a = state(row.ambientTempC, row.ambientRelativeHumidity);
          const h = row.fraction * e.h + (1 - row.fraction) * a.h;
          const wt = row.fraction * e.w + (1 - row.fraction) * a.w;
          const m = moistFrom(h, wt, p);
          assert.ok(close(m.wv + m.wl, wt, 14));
          assert.ok(close(enthalpy(m.tC, m.wv, m.wl), h, 6));
        }
        return { projection: { rows: expected.mixing.length, waterConserved: true, enthalpyConserved: true } };
      },
    },
    "cold-and-warm": {
      subject: () => {
        const cold = expected.mixing.find((r) => r.ambientTempC === 0 && r.fraction === 0.3)!;
        const warm = expected.mixing.find((r) => r.ambientTempC === 20 && r.fraction === 0.05)!;
        return { projection: { coldCondenses: mixed(cold).wl > 0, warmDry: mixed(warm).wl === 0 } };
      },
    },
  },
});

/** 💧️ Vapour pressure: the owned Magnus form against IAPWS-95 / CoolProp (🐍️.py), compared as rounded relative deviations.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the CoolProp oracle
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { saturationPressurePa, specificHumidity, vapourPressurePa } from "../../🔨️modules/🌡️thermal/🟦️.ts";

type Fx = { tolerances: { relative: number; humidityRelative: number }; humidity: { pressurePa: number; relativeHumidity: number }; expected: { saturation: { tempC: number; pascal: number }[]; specific: { tempC: number; specificHumidity: number; vapourPressurePa: number }[] } };
const fx = JSON.parse(readFileSync(new URL("../../🧫️fixtures/💧️vapour-pressure/🔣️.json", import.meta.url), "utf8")) as Fx;
const round = (value: number): number => Math.round(value * 1e6) / 1e6;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "saturation-iapws": {
      subject: () => ({
        projection: fx.expected.saturation.map(({ tempC, pascal }) => {
          const deviation = saturationPressurePa(tempC) / pascal - 1;
          assert.ok(Math.abs(deviation) < fx.tolerances.relative);
          return { tempC, deviation: round(deviation), within: true };
        }),
      }),
    },
    monotonic: {
      subject: () => {
        let last = 0;
        let rising = true;
        let samples = 0;
        for (let t = -20; t <= 60; t += 0.5) {
          const p = saturationPressurePa(t);
          rising &&= p > last;
          last = p;
          samples++;
        }
        assert.equal(rising, true);
        return { projection: { rising, samples } };
      },
    },
    "humidity-conversion": {
      subject: () => ({
        projection: fx.expected.specific.map((s) => {
          const env = { airTempC: s.tempC, relativeHumidity: fx.humidity.relativeHumidity };
          const pv = vapourPressurePa(env);
          const humidity = specificHumidity(pv, fx.humidity.pressurePa);
          assert.ok(Math.abs(pv / s.vapourPressurePa - 1) < fx.tolerances.relative);
          assert.ok(Math.abs(humidity / s.specificHumidity - 1) < fx.tolerances.humidityRelative);
          return { tempC: s.tempC, vapourDeviation: round(pv / s.vapourPressurePa - 1), humidityDeviation: round(humidity / s.specificHumidity - 1) };
        }),
      }),
    },
  },
});

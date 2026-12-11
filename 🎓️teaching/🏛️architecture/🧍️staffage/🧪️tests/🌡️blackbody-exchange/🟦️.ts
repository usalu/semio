/** 🌡️ Radiation exchange: emitted flux εσT⁴, net longwave exchange and its sky/ground/surroundings split, secant coefficient and region power against the CODATA / scipy oracle. */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import fixture from "../../🧫️fixtures/🌡️blackbody-exchange/🔣️.json" with { type: "json" };
import { type ThermalFixture, thermalState } from "../../🧫️fixtures/🌡️thermal/🟦️.ts";
import { emittedFlux, radiantEnvironmentC, radiationCoefficient, radiationFlux, radiationSplit, solveThermal } from "../../🔨️modules/🌡️thermal/🟦️.ts";

type Expected = { emittedWM2: number; netWM2: number; netW: number; splitWM2: { sky: number; ground: number; surroundings: number }; coefficientWM2K: number };
const fx = fixture as unknown as ThermalFixture & { expected: Record<string, Expected> };
const state = thermalState(fx);
const field = solveThermal(state);
const close = (a: number, b: number) => assert.ok(Math.abs(a - b) <= fx.tolerances.relative! * Math.abs(b) + fx.tolerances.absoluteWM2!, `${a} against ${b}`);
const near = (a: number, b: number, digits: number) => assert.ok(Math.abs(a - b) < 10 ** -digits / 2, `${a} against ${b}`);
const round = (value: number, digits = 4): number => Math.round(value * 10 ** digits) / 10 ** digits;
const SIGMA = 5.670374419e-8;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "region-exchange": {
      subject: () => ({
        projection: Object.entries(fx.expected).map(([id, e]) => {
          const r = field.regions[id]!;
          close(r.emittedRadiantWM2, e.emittedWM2);
          close(r.netRadiativeWM2, e.netWM2);
          close(r.netRadiativeW, e.netW);
          assert.ok(Math.abs(r.radiationCoefficientWM2K - e.coefficientWM2K) <= fx.tolerances.relative! * e.coefficientWM2K);
          return { id, emittedWM2: round(r.emittedRadiantWM2), netWM2: round(r.netRadiativeWM2), netW: round(r.netRadiativeW), coefficientWM2K: round(r.radiationCoefficientWM2K) };
        }),
      }),
    },
    "split-exchange": {
      subject: () => ({
        projection: Object.entries(fx.expected).map(([id, e]) => {
          const s = radiationSplit(field, id);
          close(s.sky, e.splitWM2.sky);
          close(s.ground, e.splitWM2.ground);
          close(s.surroundings, e.splitWM2.surroundings);
          near(s.sky + s.ground + s.surroundings, field.regions[id]!.netRadiativeWM2, 9);
          return { id, sky: round(s.sky), ground: round(s.ground), surroundings: round(s.surroundings) };
        }),
      }),
    },
    "published-value": {
      subject: () => {
        const flux = radiationFlux(0.95, 33, 20);
        assert.ok(Math.abs(flux / 75.4025 - 1) < 0.0005);
        return { projection: { fluxWM2: round(flux) } };
      },
    },
    "equal-temperatures": {
      subject: () => {
        assert.equal(radiationFlux(0.95, 20, 20), 0);
        near(radiationCoefficient(0.95, 20, 20), 4 * 0.95 * SIGMA * 293.15 ** 3, 12);
        near(emittedFlux(1, 0), SIGMA * 273.15 ** 4, 9);
        return { projection: { flux: radiationFlux(0.95, 20, 20), coefficientWM2K: round(radiationCoefficient(0.95, 20, 20), 6), emittedAtZeroC: round(emittedFlux(1, 0), 6) } };
      },
    },
    "signs-and-independence": {
      subject: () => {
        const warm = field.regions["warm-plate"]!;
        const colder = solveThermal(state, { ...fx.asset.thermal.environment, skyTempC: -40, meanRadiantTempC: -10 });
        assert.ok(warm.netRadiativeWM2 > 0);
        assert.ok(field.regions["cold-wall"]!.netRadiativeWM2 < 0);
        assert.equal(colder.regions["warm-plate"]!.emittedRadiantWM2, warm.emittedRadiantWM2);
        assert.ok(colder.regions["warm-plate"]!.netRadiativeWM2 > warm.netRadiativeWM2);
        return { projection: { warmLoses: warm.netRadiativeWM2 > 0, coldWallGains: field.regions["cold-wall"]!.netRadiativeWM2 < 0, emittedIndependent: colder.regions["warm-plate"]!.emittedRadiantWM2 === warm.emittedRadiantWM2, colderLosesMore: colder.regions["warm-plate"]!.netRadiativeWM2 > warm.netRadiativeWM2 } };
      },
    },
    "effective-radiant-temperature": {
      subject: () => {
        const env = fx.asset.thermal.environment;
        const r = fx.asset.thermal.regions.find((x) => x.id === "cold-wall")!;
        const eff = radiantEnvironmentC(env, r.geometry, r.skyViewFactor);
        near(radiationFlux(0.95, 5, eff), field.regions["cold-wall"]!.netRadiativeWM2, 9);
        return { projection: { netWM2: round(radiationFlux(0.95, 5, eff)) } };
      },
    },
    "region-totals": {
      subject: () => {
        const sum = Object.values(field.regions).reduce((s, r) => s + r.netRadiativeW, 0);
        near(field.totals.netRadiativeW, sum, 9);
        return { projection: { netW: round(field.totals.netRadiativeW) } };
      },
    },
  },
});

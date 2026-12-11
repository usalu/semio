/** 🍃️ Leaf transpiration: surface energy balance with stomatal control against the brentq / CoolProp oracle, the Penman–Monteith closed form of the linearised balance, closure, CAM night opening, dew. */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import fixture from "../../🧫️fixtures/🍃️leaf-transpiration/🔣️.json" with { type: "json" };
import type { Environment } from "../../🧬️schema/🟦️.ts";
import { type ThermalFixture, thermalState } from "../../🧫️fixtures/🌡️thermal/🟦️.ts";
import { latentHeatJkg, solveThermal, stomatalConductance } from "../../🔨️modules/🌡️thermal/🟦️.ts";

type Expected = { surfaceTempC: number; netRadiativeWM2: number; sensibleWM2: number; latentWM2: number; absorbedSolarWM2: number; stomatalMS: number; convectionCoefficientWM2K: number; moistureGM2H: number; pmLinearised: number | null };
type Case = { id: string; environment: Environment; sunlit: number; expected: Record<string, Expected> };
const fx = fixture as unknown as ThermalFixture & { cases: Case[] };
const leaves = fx.asset.thermal.regions;
const stateOf = (c: Case, sunlit = c.sunlit) => thermalState({ asset: fx.asset, state: { timeS: 0, thermal: { activityMet: 0, externalWorkW: 0, operating: {}, regions: Object.fromEntries(leaves.map((l) => [l.id, { exposedFraction: 1, sunlitFraction: sunlit }])), emitters: {}, breathing: null }, anchors: {}, bones: {} } });
const solve = (c: Case, sunlit = c.sunlit) => solveThermal(stateOf(c, sunlit), c.environment);
const flux = (a: number, e: number) => assert.ok(Math.abs(a - e) <= fx.tolerances.fluxRelative! * Math.abs(e) + fx.tolerances.fluxAbsoluteWM2!, `${a} against ${e}`);
const near = (a: number, b: number, digits: number) => assert.ok(Math.abs(a - b) < 10 ** -digits / 2, `${a} against ${b}`);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "oracle-agreement": {
      subject: () => ({
        projection: fx.cases.flatMap((c) => {
          const field = solve(c);
          return Object.entries(c.expected).map(([leaf, e]) => {
            const r = field.regions[leaf]!;
            assert.ok(Math.abs(r.surfaceTempC - e.surfaceTempC) < fx.tolerances.surfaceTempK!);
            flux(r.netRadiativeWM2, e.netRadiativeWM2);
            flux(r.sensibleWM2, e.sensibleWM2);
            flux(r.latentWM2, e.latentWM2);
            flux(r.absorbedSolarWM2, e.absorbedSolarWM2);
            assert.ok(Math.abs(r.moistureGM2H - e.moistureGM2H) <= fx.tolerances.fluxRelative! * Math.abs(e.moistureGM2H) + 0.5);
            return { case: c.id, leaf, withinTolerance: true };
          });
        }),
      }),
    },
    "penman-monteith-closed-form": {
      subject: () => ({
        projection: fx.cases.flatMap((c) =>
          Object.entries(c.expected).map(([leaf, e]) => {
            if (e.pmLinearised === null) return { case: c.id, leaf, linearised: false, withinTolerance: true };
            const r = solve(c).regions[leaf]!;
            assert.ok(Math.abs(r.latentWM2 - e.pmLinearised) <= fx.tolerances.pmRelative! * Math.abs(e.pmLinearised) + fx.tolerances.pmAbsoluteWM2!);
            return { case: c.id, leaf, linearised: true, withinTolerance: true };
          }),
        ),
      }),
    },
    "energy-closure": {
      subject: () => ({
        projection: fx.cases.map((c) => {
          for (const r of Object.values(solve(c).regions)) near(r.absorbedSolarWM2 - (r.netRadiativeWM2 + r.sensibleWM2 + r.latentWM2), 0, 6);
          return { case: c.id, closes: true };
        }),
      }),
    },
    "vapour-flux": {
      subject: () => {
        const r = solve(fx.cases[0]!).regions["c3-leaf"]!;
        assert.ok(r.moistureGM2H > 100);
        near((r.moistureGM2H / 3.6e6) * latentHeatJkg(r.surfaceTempC), r.latentWM2, 6);
        assert.ok(Math.abs(r.sensibleWM2 - r.latentWM2) > 20);
        return { projection: { transpiresMoreThan100: true, latentFromVapour: true, sensibleDistinct: true } };
      },
    },
    "stomata-rules": {
      subject: () => {
        const [cam, c3] = [leaves.find((l) => l.id === "cam-leaf")!.leaf!, leaves.find((l) => l.id === "c3-leaf")!.leaf!];
        const rules = {
          camOpensAtNight: stomatalConductance(cam, 0, 15, 0.7) > 10 * stomatalConductance(cam, 600, 15, 0.7),
          dryAirCloses: stomatalConductance(c3, 600, 32, 0.3) < stomatalConductance(c3, 600, 32, 0.9),
          darkCloses: stomatalConductance(c3, 0, 20, 0.6) < 0.05 * c3.stomatalConductanceMaxMS,
          boundedByMaximum: stomatalConductance(c3, 600, 20, 0.9) <= c3.stomatalConductanceMaxMS,
        };
        for (const value of Object.values(rules)) assert.ok(value);
        return { projection: rules };
      },
    },
    "sun-shade-dry-humid": {
      subject: () => {
        const sunny = fx.cases[0]!;
        const sun = solve(sunny, 1).regions["c3-leaf"]!;
        const shade = solve(sunny, 0).regions["c3-leaf"]!;
        const at = (rh: number) => solveThermal(stateOf(sunny), { ...sunny.environment, relativeHumidity: rh }).regions["c3-leaf"]!;
        const rules = {
          sunTranspiresMore: sun.latentWM2 > shade.latentWM2,
          sunAbsorbsMore: sun.absorbedSolarWM2 > shade.absorbedSolarWM2,
          dryAirTranspiresMore: at(0.2).latentWM2 > at(0.8).latentWM2,
          hotDryAirClosesStomata: stomatalConductance(leaves[0]!.leaf!, 400, 32, 0.2) < stomatalConductance(leaves[0]!.leaf!, 400, 32, 0.8),
        };
        for (const value of Object.values(rules)) assert.ok(value);
        return { projection: rules };
      },
    },
    dew: {
      subject: () => {
        const night = fx.cases.find((c) => c.id === "clear-night")!;
        const r = solve(night).regions["c4-leaf"]!;
        assert.ok(r.latentWM2 < 0);
        assert.ok(r.moistureGM2H < 0);
        return { projection: { latentNegative: true, moistureNegative: true } };
      },
    },
  },
});

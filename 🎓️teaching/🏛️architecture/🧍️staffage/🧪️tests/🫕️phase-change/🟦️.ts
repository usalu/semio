/** 🫕️ Subject of the phase change: the owned transient thermal response of a heated region against the scipy `solve_ivp` and CoolProp oracle of `🐍️.py`; every threshold of the former vitest file is asserted here and the comparable values are projected.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🫕️phase-change/🔣️.json — the oracle document
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import fixture from "../../🧫️fixtures/🫕️phase-change/🔣️.json" with { type: "json" };
import environments from "../../🗂️catalog/🌤️environments/🔣️.json" with { type: "json" };
import type { Environment, PhaseChange } from "../../🧬️schema/🟦️.ts";
import { type ThermalFixtureAsset, catalogAsset, thermalState } from "../../🧫️fixtures/🌡️thermal/🟦️.ts";
import { solveThermal, solveThermalAt } from "../../🔨️modules/🌡️thermal/🟦️.ts";
import { solveTransport } from "../../🔨️modules/💨️transport/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";

type Row = { tempC: number; phaseKg: number; phaseW: number; closureJM2: number };
type Case = { id: string; transition: "boiling" | "melting"; pointC: number; timesS: number[]; asset: ThermalFixtureAsset; expected: { initialC: number; crossingS: number; latentHeatJKg: number; plateauW: number; plateauKgS: number; rows: Row[] } };
const cases = fixture.cases as unknown as Case[];
const tol = fixture.tolerances;
const kettle = cases.find((c) => c.id === "kettle-water")!;

const check = (condition: boolean, message: string): void => {
  if (!condition) throw new Error(message);
};
const round = (value: number, digits: number): number => Math.round(value * 10 ** digits) / 10 ** digits;
const inputsAt = (c: Case, t: number) => ({ activityMet: 0, externalWorkW: 0, operating: { power: t > 0 ? 1 : 0 }, regions: { [c.id]: { exposedFraction: 1, sunlitFraction: 0 } }, emitters: {}, breathing: null, passengers: {} });
const stateAt = (c: Case, t: number, asset: ThermalFixtureAsset = c.asset) => thermalState({ asset, state: { timeS: t, thermal: inputsAt(c, t), anchors: {}, bones: {} } });
const environmentOf = (c: Case, asset: ThermalFixtureAsset = c.asset) => asset.thermal.environment as Environment;
const solveAt = (c: Case, t: number, asset: ThermalFixtureAsset = c.asset) => solveThermal(stateAt(c, t, asset), environmentOf(c, asset), { history: (time) => ({ inputs: inputsAt(c, time) }) }).regions[c.id]!;
const without = (c: Case): ThermalFixtureAsset => ({ ...c.asset, materials: c.asset.materials.map(({ phaseChange: _dropped, ...rest }) => rest) });
const area = (c: Case): number => c.asset.thermal.regions[0]!.areaM2;
const perCase = (run: (c: Case) => Record<string, unknown>) => ({ projection: cases.map((c) => ({ id: c.id, ...run(c) })) });

const catalogKettle = catalogAsset("electric-kettle");
const room = environments.presets.find((p) => p.id === "office-neutral")!.environment as Environment;
const clip = (timeS: number) => ({ kind: "clip", clip: "boil", timeS }) as const;
const water = (timeS: number) => solveThermalAt(catalogKettle, clip(timeS), room).regions["water"]!;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "oracle-trajectory": {
      subject: () =>
        perCase((c) => {
          c.timesS.forEach((t, i) => {
            const e = c.expected.rows[i]!;
            const r = solveAt(c, t);
            check(Math.abs(r.surfaceTempC - e.tempC) < tol.tempK, `T(${t}) of ${c.id}`);
            check(Math.abs(r.phaseChangedKg - e.phaseKg) * 1000 < tol.massG, `m(${t}) of ${c.id}`);
            check(Math.abs(r.phaseChangeW - e.phaseW) <= tol.powerRel * c.expected.plateauW, `P(${t}) of ${c.id}`);
          });
          return { follows: true, tempC: c.expected.rows.map((r) => round(r.tempC, 2)), phaseG: c.expected.rows.map((r) => round(r.phaseKg * 1000, 2)) };
        }),
    },
    "plateau-bounds": {
      subject: () =>
        perCase((c) => {
          let belowPoint = true;
          let holds = true;
          let converts = true;
          let idle = true;
          for (let t = 1; t <= 900; t += 11) {
            const r = solveAt(c, t);
            belowPoint &&= r.surfaceTempC <= c.pointC + 1e-9 && r.steadyTempC <= c.pointC + 1e-9;
            if (t > c.expected.crossingS + 70) {
              holds &&= r.surfaceTempC === c.pointC;
              converts &&= r.phaseChangeKgS > 0;
            }
            if (t < c.expected.crossingS - 70) idle &&= r.phaseChangeW === 0;
          }
          return { belowPoint, holdsOnPlateau: holds, convertsOnPlateau: converts, idleBeforeCrossing: idle };
        }),
    },
    "plateau-balance": {
      subject: () =>
        perCase((c) => {
          const r = solveAt(c, c.timesS[c.timesS.length - 1]!);
          const heat = r.conductedWM2 * area(c);
          return {
            heatBalances: Math.abs(heat - (r.netRadiativeW + r.sensibleW + r.latentW)) / heat < 1e-9,
            massRateTimesLatentIsPower: Math.abs(r.phaseChangeKgS * c.asset.materials[0]!.phaseChange!.latentHeatJKg - r.phaseChangeW) < 1e-9 * heat,
            evaporationAtLeastConversion: r.evaporationKgS >= r.phaseChangeKgS,
            powerAtOraclePlateau: Math.abs(r.phaseChangeW - c.expected.plateauW) / c.expected.plateauW < tol.powerRel,
          };
        }),
    },
    "mass-accumulation": {
      subject: () =>
        perCase((c) => {
          const n = c.timesS.length;
          const a = solveAt(c, c.timesS[n - 2]!);
          const b = solveAt(c, c.timesS[n - 1]!);
          const dt = c.timesS[n - 1]! - c.timesS[n - 2]!;
          return { followsPlateauRate: Math.abs(b.phaseChangedKg - a.phaseChangedKg - b.phaseChangeKgS * dt) / (b.phaseChangeKgS * dt) < 0.02 };
        }),
    },
    "energy-closure": {
      subject: () =>
        perCase((c) => {
          const power = c.asset.thermal.regions[0]!.operating!.heatW / area(c);
          return { closes: c.expected.rows.every((e, i) => Math.abs(e.closureJM2) < tol.closureRel * power * c.timesS[i]!) };
        }),
    },
    "steady-state": {
      subject: () =>
        perCase((c) => {
          const r = solveThermal(stateAt(c, 10), environmentOf(c)).regions[c.id]!;
          return { atPoint: r.surfaceTempC === c.pointC && r.steadyTempC === c.pointC, noMass: r.phaseChangedKg === 0, powerAtOraclePlateau: Math.abs(r.phaseChangeW - c.expected.plateauW) / c.expected.plateauW < tol.powerRel };
        }),
    },
    "uncapped-overshoot": {
      subject: () =>
        perCase((c) => {
          const r = solveAt(c, 900, without(c));
          return { overshoots: r.surfaceTempC > c.pointC + 1, noConversion: r.phaseChangeW === 0 && r.phaseChangedKg === 0 };
        }),
    },
    "region-override": {
      subject: () =>
        perCase((c) => {
          const region = { ...c.asset.thermal.regions[0]!, phaseChange: { transition: c.transition, pointC: c.pointC - 30, latentHeatJKg: 1e6 } satisfies PhaseChange };
          const r = solveAt(c, 900, { ...c.asset, thermal: { ...c.asset.thermal, regions: [region] } });
          return { holdsRegionPoint: r.surfaceTempC === c.pointC - 30, massRateTimesLatentIsPower: Math.abs(r.phaseChangeKgS * 1e6 - r.phaseChangeW) < 1e-9 };
        }),
    },
    "water-constants": {
      subject: () => {
        const declared = catalogKettle.materials.find((m) => m.id === "water")!.phaseChange!;
        const kettleWater = kettle.asset.materials[0]!.phaseChange!;
        return {
          projection: {
            declaredBoiling: declared.transition === "boiling",
            pointWithin: Math.abs(declared.pointC - fixture.coolprop.boilingPointC) < tol.pointK,
            latentWithin: Math.abs(declared.latentHeatJKg / fixture.coolprop.latentHeatBoilingJKg - 1) < tol.latentRel,
            fixtureLatentWithin: Math.abs(kettleWater.latentHeatJKg / fixture.coolprop.latentHeatBoilingJKg - 1) < tol.latentRel,
            boilingPointC: round(fixture.coolprop.boilingPointC, 2),
            latentHeatKJKg: round(fixture.coolprop.latentHeatBoilingJKg / 1000, 0),
          },
        };
      },
    },
    "kettle-operating-level": {
      subject: () => ({ projection: { levels: [0.5, 1, 2, 60, 120, 183, 190, 200].map((t) => evaluate(catalogKettle, clip(t)).thermal.operating["power"]) } }),
    },
    "kettle-heating": {
      subject: () => {
        check(water(120).surfaceTempC < 80, "T(120) below 80");
        check(water(170).surfaceTempC < 97, "T(170) below 97");
        for (const t of [185, 190, 195, 200]) check(water(t).surfaceTempC === 100, `T(${t}) holds 100`);
        check(water(184).phaseChangeW > 1500, "conversion above 1500 W at 184 s");
        return { projection: { boilsInAboutThreeMinutes: true, holds100Degrees: true, convertsAbove1500W: true } };
      },
    },
    "kettle-evaporation": {
      subject: () => {
        check(water(100).evaporationKgS * 1000 < 0.05, "evaporation before the boil");
        const boiling = water(195);
        check(boiling.evaporationKgS * 1000 > 0.75 && boiling.evaporationKgS * 1000 < 0.85, "evaporation on the plateau");
        check(boiling.phaseChangedKg * 1000 > 5, "converted mass");
        return { projection: { beforeBoilBelow005GPerS: true, plateauBetween075And085GPerS: true, convertedAbove5G: true } };
      },
    },
    "kettle-steam-vent": {
      subject: () => {
        const steam = (timeS: number) => solveTransport(catalogKettle, clip(timeS), room, { pathlines: false, maxAgeS: 1 }).emitters.find((e) => e.emitter === "steam")!;
        const before = steam(100);
        const after = steam(195);
        const rise = after.volumeFlowM3S / Math.max(before.volumeFlowM3S, 1e-12);
        check(after.volumeFlowM3S > 0, "vent flows");
        check(rise > 10, "vent flow rises");
        check(Math.abs(after.volumeFlowM3S / before.volumeFlowM3S / (water(195).evaporationKgS / water(100).evaporationKgS) - 1) < 0.15, "vent follows evaporation");
        return { projection: { ventFlows: true, risesMoreThanTenfold: true, followsEvaporationWithin15Percent: true } };
      },
    },
  },
});

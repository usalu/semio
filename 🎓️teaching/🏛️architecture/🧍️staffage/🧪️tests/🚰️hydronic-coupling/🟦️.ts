/** 🚰️ Subject of the water-bearing regions: a `hydronic` plate follows the circuit water of a heating or a chilled circuit, never passes beyond the supply temperature and gains or loses heat accordingly, a `coupled` wall follows the water of its source region below the fill level; scipy `solve_ivp` with CoolProp air properties (🐍️.py) is the oracle. Plus the catalog radiator, kettle and pot.
 * @see ../../🧫️fixtures/🚰️hydronic-coupling/🔣️.json — the cases and tolerances
 * @see ./🥒️.feature — the language-agnostic specification */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import fixture from "../../🧫️fixtures/🚰️hydronic-coupling/🔣️.json" with { type: "json" };
import environments from "../../🗂️catalog/🌤️environments/🔣️.json" with { type: "json" };
import type { Environment } from "../../🧬️schema/🟦️.ts";
import { type ThermalFixtureAsset, catalogAsset, thermalState } from "../../🧫️fixtures/🌡️thermal/🟦️.ts";
import { solveThermal, solveThermalAt } from "../../🔨️modules/🌡️thermal/🟦️.ts";
import { circuitWaterC } from "../../🔨️modules/🌡️thermal/🧱️balance/🟦️.ts";

const tol = fixture.tolerances;
type Plate = (typeof fixture.plates)[number];
const env = (asset: ThermalFixtureAsset) => asset.thermal.environment as Environment;
const inputs = (key: string, level: number, regions: readonly string[]) => ({ activityMet: 0, externalWorkW: 0, operating: { [key]: level }, regions: Object.fromEntries(regions.map((r) => [r, { exposedFraction: 1, sunlitFraction: 0 }])), emitters: {}, breathing: null, passengers: {} });
const solve = (asset: ThermalFixtureAsset, key: string, level: number, regions: readonly string[], t: number) =>
  solveThermal(thermalState({ asset, state: { timeS: t, thermal: inputs(key, level, regions), anchors: {}, bones: {} } }), env(asset), { history: (time) => ({ inputs: inputs(key, time > 0 ? level : 0, regions) }) });
const plateAsset = (c: Plate) => c.asset as unknown as ThermalFixtureAsset;
const keyOf = (c: Plate) => plateAsset(c).thermal.regions[0]!.hydronic!.key;
const plateAt = (c: Plate, t: number) => solve(plateAsset(c), keyOf(c), c.level, ["plate"], t).regions["plate"]!;
const steadyOf = (c: Plate) => solveThermal(thermalState({ asset: plateAsset(c), state: { timeS: 1, thermal: inputs(keyOf(c), c.level, ["plate"]), anchors: {}, bones: {} } }), env(plateAsset(c))).regions["plate"]!;
const water = (c: Plate) => circuitWaterC(plateAsset(c).thermal.regions[0]!.hydronic!, c.level, env(plateAsset(c)).airTempC);
const each = <T>(body: (c: Plate) => T): Record<string, T> => Object.fromEntries(fixture.plates.map((c) => [c.id, body(c)]));

const coupled = fixture.coupled;
const coupledAsset = coupled.asset as unknown as ThermalFixtureAsset;
const coupledAt = (t: number) => solve(coupledAsset, "power", 1, ["water", "wall"], t).regions;

const room = environments.presets.find((p) => p.id === "indoor-heated-winter")!.environment as Environment;
const radiator = catalogAsset("panel-radiator");
const supply = Math.max(...radiator.thermal.regions.flatMap((r) => r.hydronic?.rows.map((row) => row.supplyTempC) ?? []));
const VESSELS = [["electric-kettle", "shell", "boil", 195], ["cooking-pot", "wall", "heat-to-boil", 340]] as const;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "plate-circuit-water": {
      subject: () => ({
        raw: JSON.stringify(each((c) => ({ water: water(c) }))),
        projection: each((c) => { assert.ok(Math.abs(water(c) - c.waterC) < 5e-10); return true; }),
      }),
    },
    "plate-response": {
      subject: () => ({
        raw: JSON.stringify(each((c) => ({ response: fixture.plateTimesS.map((t) => plateAt(c, t).surfaceTempC) }))),
        projection: each((c) => fixture.plateTimesS.every((t, i) => Math.abs(plateAt(c, t).surfaceTempC - c.responseC[i]!) < tol.plateK)),
      }),
    },
    "plate-steady": {
      subject: () => {
        const rows = each((c) => {
          const region = steadyOf(c);
          return { steady: region.surfaceTempC, heatW: region.conductedWM2 * plateAsset(c).thermal.regions[0]!.areaM2, response: fixture.plateTimesS.map((t) => plateAt(c, t).surfaceTempC), c };
        });
        return {
          raw: JSON.stringify(Object.fromEntries(Object.entries(rows).map(([id, row]) => [id, { steady: row.steady, heatW: row.heatW, response: row.response }]))),
          projection: Object.fromEntries(Object.entries(rows).map(([id, row]) => {
            const side = row.c.waterC > env(plateAsset(row.c)).airTempC ? 1 : -1;
            const film = plateAsset(row.c).thermal.regions[0]!;
            return [id, {
              steadyOk: Math.abs(row.steady - row.c.steadyC) < tol.steadyK,
              heatOk: Math.abs(row.heatW - row.c.heatW) < (tol.steadyK / film.hydronic!.filmM2KW) * film.areaM2,
              heatSign: Math.sign(row.heatW),
              shortOfWater: side * row.steady < side * row.c.waterC,
              shortOfSupply: side * row.steady <= side * row.c.supplyC,
              neverBeyondSupply: row.response.every((value) => side * value <= side * row.c.supplyC),
            }];
          })),
        };
      },
    },
    "coupled-rows": {
      subject: () => {
        const rows = coupled.timesS.map((t) => ({ water: coupledAt(t)["water"]!.surfaceTempC, wall: coupledAt(t)["wall"]!.surfaceTempC }));
        return { raw: JSON.stringify({ rows }), projection: coupled.timesS.map((t, i) => ({ timeS: t, waterOk: Math.abs(rows[i]!.water - coupled.expected.rows[i]!.waterC) < tol.waterK, wallOk: Math.abs(rows[i]!.wall - coupled.expected.rows[i]!.wallC) < tol.wallK })) };
      },
    },
    "coupled-plateau": {
      subject: () => {
        const r = coupledAt(300);
        const state = { water: r["water"]!.surfaceTempC, wall: r["wall"]!.surfaceTempC, wallSteady: r["wall"]!.steadyTempC };
        return { raw: JSON.stringify(state), projection: { waterAtPoint: state.water === coupled.pointC, wallWithinGap: coupled.pointC - state.wall < tol.wetGapK, steadyOk: Math.abs(state.wallSteady - coupled.expected.wallSteadyC) < tol.steadyK } };
      },
    },
    "coupled-conversion": {
      subject: () => {
        const phaseChangeW = coupledAt(300)["water"]!.phaseChangeW;
        return { raw: JSON.stringify({ phaseChangeW }), projection: { conversionOk: Math.abs(phaseChangeW - coupled.expected.plateauW) / coupled.expected.plateauW < tol.plateauRel } };
      },
    },
    "wall-below-water": {
      subject: () => {
        const pairs: [number, number][] = [];
        for (let t = 5; t <= 300; t += 25) pairs.push([coupledAt(t)["water"]!.surfaceTempC, coupledAt(t)["wall"]!.surfaceTempC]);
        return { raw: JSON.stringify(pairs), projection: { holds: pairs.every(([w, wall]) => wall <= w + 1e-9) } };
      },
    },
    "radiator-below-supply": {
      subject: () => {
        const poses = Object.fromEntries(["off", "night", "comfort", "rated"].map((pose) => {
          const field = solveThermalAt(radiator, { kind: "pose", pose }, room);
          return [pose, Object.fromEntries(radiator.thermal.regions.filter((x) => x.model === "hydronic").map((r) => [r.id, { surface: field.regions[r.id]!.surfaceTempC, steady: field.regions[r.id]!.steadyTempC }]))];
        }));
        const below = Object.fromEntries(Object.entries(poses).map(([pose, regions]) => [pose, Object.values(regions).every((f) => f.surface <= supply && f.steady <= supply)]));
        return { raw: JSON.stringify(poses), projection: below };
      },
    },
    "radiator-output": {
      subject: () => {
        const rated = solveThermalAt(radiator, { kind: "pose", pose: "rated" }, room).regions;
        const watts = Object.entries(rated).reduce((sum, [id, f]) => sum + f.conductedWM2 * radiator.thermal.regions.find((r) => r.id === id)!.areaM2, 0);
        const upper = rated["panel-front-upper"]!.surfaceTempC;
        const mid = rated["panel-front-mid"]!.surfaceTempC;
        const lower = rated["panel-front-lower"]!.surfaceTempC;
        return { raw: JSON.stringify({ upper, mid, lower, watts }), projection: { upperWarmerThanMid: upper > mid, midWarmerThanLower: mid > lower, upperBelow75: upper < 75, watts: watts > 1050 && watts < 1300 } };
      },
    },
    "vessels": {
      subject: () => {
        const fields = Object.fromEntries(VESSELS.map(([id, wall, clip, t]) => {
          const field = solveThermalAt(catalogAsset(id), { kind: "clip", clip, timeS: t }, environments.presets.find((p) => p.id === "office-neutral")!.environment as Environment);
          return [id, { water: field.regions["water"]!.surfaceTempC, wall: field.regions[wall]!.steadyTempC }];
        }));
        return { raw: JSON.stringify(fields), projection: Object.fromEntries(Object.entries(fields).map(([id, v]) => [id, { waterAtBoiling: v.water === 100, wallBelowWater: 100 - v.wall > 0 && 100 - v.wall < tol.wetGapK }])) };
      },
    },
  },
});

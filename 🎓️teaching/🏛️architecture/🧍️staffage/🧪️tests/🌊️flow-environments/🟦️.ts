/** 🌤️ Flow and environment (CoolProp with psychrolib is the oracle, 🐍️.py): in every reference environment preset the dew point of the flow legend matches CoolProp and psychrolib, breath fogs exactly where CoolProp's mixing line is supersaturated, a body warmer than the air sends its plume up, a colder one down and an isothermal one none, and a machine that is switched off moves no air. */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import presets from "../../🗂️catalog/🌤️environments/🔣️.json" with { type: "json" };
import fixture from "../../🧫️fixtures/🌊️flow-environments/🔣️.json" with { type: "json" };
import { SCENARIOS, scenario } from "../../🧫️fixtures/💨️transport/🟦️.ts";
import type { Asset, Environment } from "../../🧬️schema/🟦️.ts";
import type { EvaluatedState, FlowField, ThermalField } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { solveTransport } from "../../🔨️modules/💨️transport/🟦️.ts";

type Row = { preset: string; airTempC: number; relativeHumidity: number; dewPointC: number; dewPointPsychrolibC: number; supersaturationKgPerKg: number; breathFogs: boolean; decisive: boolean; plumeHeatW: number; plume: number };
const expected = fixture.expected as unknown as Row[];
const environmentOf = (id: string): Environment => (presets.presets as unknown as { id: string; environment: Environment }[]).find((p) => p.id === id)!.environment;
const base = scenario("human");
const cooling = (state: EvaluatedState, environment: Environment): ThermalField => {
  const sensibleW = fixture.body.conductanceWK * (fixture.body.surfaceTempC - environment.airTempC);
  return { ...base.options.thermal(state, environment), regions: { torso: { region: "torso", sensibleW, latentW: 0, surfaceTempC: fixture.body.surfaceTempC } }, totals: { netRadiativeW: 0, sensibleW, latentW: 0, moistureGH: 0, emitterSensibleW: 0, emitterLatentW: 0 } } as unknown as ThermalField;
};
const only = (asset: Asset, kinds: readonly string[]): Asset => ({ ...asset, thermal: { ...asset.thermal, emitters: asset.thermal.emitters.filter((e) => kinds.includes(e.kind)) } });

function flowOf(asset: Asset, environment: Environment, thermal = base.options.thermal): FlowField {
  return solveTransport(asset, { kind: "pose", pose: "rest", timeS: fixture.developS }, environment, { evaluate: base.options.evaluate, thermal, maxAgeS: fixture.developS, pathlines: false, flow: { domain: fixture.domain } }).flow!;
}

const decisiveFog = (row: Row): boolean | null => (row.decisive ? row.breathFogs : null);
const presetIds = (): string[] => expected.map((row) => row.preset);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "preset-coverage": {
      subject: () => {
        assert.deepEqual(presetIds(), presets.presets.map((p) => p.id));
        assert.ok(expected.some((row) => row.decisive && row.breathFogs));
        assert.ok(expected.some((row) => row.decisive && !row.breathFogs));
        assert.deepEqual(new Set(expected.map((row) => row.plume)), new Set([1, -1]));
        return { projection: { presets: presetIds(), decisiveFog: true, decisiveNoFog: true, plumeDirections: [-1, 1] } };
      },
    },
    "dew-point-and-fog": {
      subject: () => ({
        projection: presetIds().map((id) => {
          const row = expected.find((r) => r.preset === id)!;
          const flow = flowOf(only(base.asset, ["breath"]), environmentOf(id));
          const allowed = row.dewPointC < 0 ? fixture.tolerances.frostPointK : fixture.tolerances.dewPointK;
          assert.ok(Math.abs(flow.ambient.dewPointC - row.dewPointC) < allowed, `${id} dew point against CoolProp`);
          assert.ok(Math.abs(flow.ambient.dewPointC - row.dewPointPsychrolibC) < allowed, `${id} dew point against psychrolib`);
          if (row.dewPointC < 0) assert.ok(flow.ambient.dewPointC <= row.dewPointC);
          assert.ok(flow.puffs.length > 0);
          assert.ok(flow.puffs.every((p) => p.vapourExcessKgPerKg >= -1e-12));
          const fogs = flow.puffs.some((p) => p.condensateKgPerKg > 1e-7);
          if (row.decisive) assert.equal(fogs, row.breathFogs);
          return { preset: id, dewPointWithinTolerance: true, fogsWhereDecisive: row.decisive ? fogs : null };
        }),
      }),
    },
    "plume-direction": {
      subject: () => ({
        projection: presetIds().map((id) => {
          const row = expected.find((r) => r.preset === id)!;
          const flow = flowOf(only(base.asset, ["plume"]), environmentOf(id), cooling);
          assert.ok(flow.puffs.length > 0);
          assert.ok(flow.puffs.every((p) => Math.sign(p.excessK) === row.plume));
          const heights = flow.puffs.map((p) => p.at.y);
          const source = SCENARIOS.kinematics.human.pivotY;
          const travel = environmentOf(id).windMS < 0.5 ? fixture.travelM.calm : fixture.travelM.windy;
          if (row.plume > 0) assert.ok(Math.max(...heights) > source + travel);
          else assert.ok(Math.min(...heights) < source - travel);
          for (const stream of flow.streams.filter((s) => s.role === "source")) {
            const rise = stream.points[stream.points.length - 1]!.y - stream.points[0]!.y;
            if (Math.abs(rise) > 0.2 && environmentOf(id).windMS < 0.5) assert.equal(Math.sign(rise), row.plume);
          }
          return { preset: id, plume: Math.sign(flow.puffs[0]!.excessK) };
        }),
      }),
    },
    "no-difference-no-flow": {
      subject: () => {
        const isothermal = { ...environmentOf("office-still"), airTempC: fixture.body.surfaceTempC };
        const still = flowOf(only(base.asset, ["plume"]), isothermal, cooling);
        assert.deepEqual(still.streams, []);
        assert.deepEqual(still.puffs, []);
        const machine = scenario("machine", { operating: { engine: [[0, 0]] } });
        const off = solveTransport(machine.asset, { kind: "pose", pose: "idle", timeS: fixture.developS }, environmentOf("office-still"), { ...machine.options, maxAgeS: fixture.developS, flow: { domain: fixture.domain } }).flow!;
        assert.deepEqual(off.streams, []);
        assert.deepEqual(off.puffs, []);
        return { projection: { isothermalStreams: 0, isothermalPuffs: 0, machineOffStreams: 0, machineOffPuffs: 0 } };
      },
    },
  },
});

/** 🫀️ Subject of the two-node thermoregulation: the owned body simulation after 60 minutes against the stored pythermalcomfort `two_nodes_gagge` values; the oracle is `🐍️.py`.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🫀️two-node-gagge/🔣️.json — the library values
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import fixture from "../../🧫️fixtures/🫀️two-node-gagge/🔣️.json" with { type: "json" };
import type { Environment } from "../../🧬️schema/🟦️.ts";
import { type ThermalFixture, thermalState } from "../../🧫️fixtures/🌡️thermal/🟦️.ts";
import { simulateBody, solveThermal } from "../../🔨️modules/🌡️thermal/🟦️.ts";

type Expected = { t_core: number; t_skin: number; w: number; m_bl: number; e_skin: number; q_sensible: number; q_res: number };
type Case = { id: string; asset: ThermalFixture["asset"]; state: ThermalFixture["state"]; expected: Expected };
const fx = fixture as unknown as { tolerances: Record<string, number>; cases: Case[] };
const AREA = 1.8258;
const round = (value: number, digits: number): number => Math.round(value * 10 ** digits) / 10 ** digits;
const find = (id: string): Case => fx.cases.find((x) => x.id === id)!;
const run = (c: Case, start: "neutral" | "steady" = "neutral") => {
  const state = thermalState(c);
  return simulateBody(state.asset, state.thermal, c.asset.thermal.environment as Environment, 3600, start, 60);
};

function agrees(c: Case): boolean {
  const r = run(c);
  const t = fx.tolerances;
  const e = c.expected;
  return (
    Math.abs(r.field.coreTempC - e.t_core) < t["coreK"]! &&
    Math.abs(r.field.meanSkinTempC - e.t_skin) < t["skinK"]! &&
    Math.abs(r.field.skinWettedness - e.w) < t["wettedness"]! &&
    Math.abs(r.field.skinBloodFlowLM2H - e.m_bl) < t["bloodFlowRelative"]! * e.m_bl + t["bloodFlowAbsolute"]! &&
    Math.abs(r.diag.regions[0]!.dryWM2 - e.q_sensible) < t["sensibleWM2"]! &&
    Math.abs(r.diag.regions[0]!.evapWM2 - e.e_skin) < t["evaporationWM2"]! &&
    Math.abs(r.field.respiratoryLatentW / AREA - e.q_res) < t["respiratoryWM2"]!
  );
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "library-agreement": {
      subject: () => ({ projection: fx.cases.map((c) => ({ id: c.id, agrees: agrees(c), coreC: round(c.expected.t_core, 3), skinC: round(c.expected.t_skin, 3) })) }),
    },
    "response-ordering": {
      subject: () => {
        const r = Object.fromEntries(fx.cases.map((c) => [c.id, run(c)]));
        const f = (id: string) => r[id]!.field;
        return {
          projection: {
            wettednessHotOverWarm: f("hot-sweating").skinWettedness > f("warm").skinWettedness,
            wettednessWarmOverNeutral: f("warm").skinWettedness > f("neutral").skinWettedness,
            skinColdWindyBelowCool: f("cold-windy").meanSkinTempC < f("cool").meanSkinTempC,
            bloodFlowCoolBelowNeutral: f("cool").skinBloodFlowLM2H < f("neutral").skinBloodFlowLM2H,
            coreWalkingAboveNeutral: f("walking").coreTempC > f("neutral").coreTempC,
            metabolicWalkingWM2: round(f("walking").metabolicW / AREA, 6),
          },
        };
      },
    },
    "transient-approach": {
      subject: () => {
        const c = find("warm");
        const built = thermalState(c);
        const env = c.asset.thermal.environment as Environment;
        const start = simulateBody(built.asset, built.thermal, env, 0);
        const steady = simulateBody(built.asset, built.thermal, env, 0, "steady").field.coreTempC;
        let last = start.field.coreTempC;
        let monotone = true;
        let bounded = true;
        for (const minutes of [10, 30, 60, 240, 720]) {
          const core = simulateBody(built.asset, built.thermal, env, minutes * 60).field.coreTempC;
          monotone &&= core >= last - 1e-9;
          bounded &&= core <= steady + 1e-6;
          last = core;
        }
        return { projection: { startCoreC: start.field.coreTempC, startSkinC: start.field.meanSkinTempC, risesWithoutOvershoot: monotone && bounded, converged: Math.abs(last - steady) < 0.02 } };
      },
    },
    "steady-balance": {
      subject: () => ({
        projection: fx.cases.map((c) => {
          const s = run(c, "steady");
          const skinLoss = s.diag.regions.reduce((sum, d) => sum + (d.dryWM2 + d.evapWM2) * AREA, 0);
          const residual = s.field.metabolicW - s.field.respiratorySensibleW - s.field.respiratoryLatentW - skinLoss;
          return { id: c.id, closes: Math.abs(s.field.storageW) < 0.01 && Math.abs(residual) < 0.005 };
        }),
      }),
    },
    "skin-beneath-clothing": {
      subject: () => {
        const c = find("cool");
        const r = solveThermal(thermalState(c), c.asset.thermal.environment as Environment).regions["body"]!;
        return { projection: { skinWarmerThanSurface: r.skinTempC! > r.surfaceTempC + 5, surfaceWarmerThanAir: r.surfaceTempC > c.asset.thermal.environment.airTempC } };
      },
    },
  },
});

/** 💨️ Transport on the real catalog assets: the subject measures the fields natively and states the contract bounds, the oracle measures the same fields with mathjs.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://mathjs.org/docs/reference/functions.html
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as math from "mathjs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, Environment } from "../../🧬️schema/🟦️.ts";
import type { EvaluationQuery } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { solveThermalAt } from "../../🔨️modules/🌡️thermal/🟦️.ts";
import { solveTransport } from "../../🔨️modules/💨️transport/🟦️.ts";

type Kit = { dist: (a: number[], b: number[]) => number; max: (values: number[]) => number; min: (values: number[]) => number; same: (a: unknown, b: unknown) => boolean };
const NATIVE: Kit = { dist: (a, b) => Math.hypot(...a.map((x, i) => x - b[i]!)), max: (values) => Math.max(...values), min: (values) => Math.min(...values), same: (a, b) => JSON.stringify(a) === JSON.stringify(b) };
const leaves = (value: unknown, numbers: number[] = [], words: string[] = []): { numbers: number[]; words: string[] } => {
  if (typeof value === "number") numbers.push(value);
  else if (Array.isArray(value)) value.forEach((item) => leaves(item, numbers, words));
  else if (value !== null && typeof value === "object") for (const key of Object.keys(value).sort()) (words.push(key), leaves((value as Record<string, unknown>)[key], numbers, words));
  else words.push(String(value));
  return { numbers, words };
};
const MATHJS: Kit = {
  dist: (a, b) => Number(math.distance(a, b)),
  max: (values) => Number(math.max(values)),
  min: (values) => Number(math.min(values)),
  same: (a, b) => {
    const [x, y] = [leaves(a), leaves(b)];
    return x.words.join("|") === y.words.join("|") && x.numbers.length === y.numbers.length && (math.deepEqual(x.numbers, y.numbers) as boolean);
  },
};

const load = (path: string): Asset => {
  const asset = (JSON.parse(readFileSync(new URL(`../../🗂️catalog/${path}/🔣️.json`, import.meta.url), "utf8")) as { asset: Asset }).asset;
  return asset.thermal.passengers === undefined ? { ...asset, thermal: { ...asset.thermal, passengers: [] } } : asset;
};
const commuter = load("👤️humans/walking-commuter");
const excavator = load("🏗️machinery/excavator");
const oak = load("🌳️vegetation/english-oak");
const cold: Environment = { airTempC: 2, meanRadiantTempC: 2, relativeHumidity: 0.9, windMS: 0.4, windDirectionDeg: 0, solarWM2: 0, diffuseFraction: 1, pressurePa: 101325 };
const walk = (t: number): EvaluationQuery => ({ kind: "clip", clip: "walk-cycle", timeS: t });
const round = (value: number): number => Math.round(value * 1e6) / 1e6;

type Measure = (kit: Kit) => Record<string, unknown>;

function playScrub(kit: Kit) {
  const times = [0.4, 1.19, 1.2, 1.21, 2.5, 3.7, 7.3];
  const played = times.map((t) => solveTransport(commuter, walk(t), cold));
  const cold2 = structuredClone(commuter);
  const scrubbed = [...times].reverse().map((t) => solveTransport(cold2, walk(t), cold)).reverse();
  return { instants: times.length, identical: kit.same(scrubbed, played) };
}

function loopContinuity(kit: Kit) {
  const h = 1 / 120;
  let compared = 0;
  const ratios: number[] = [];
  for (const boundary of [1.2, 2.4, 3.6]) {
    const before = solveTransport(commuter, walk(boundary - h), cold, {});
    const after = solveTransport(commuter, walk(boundary + h), cold, {});
    for (const p of before.parcels) {
      const q = after.parcels.find((c) => c.id === p.id);
      if (q === undefined) continue;
      const speed = kit.dist([q.velocity.x, q.velocity.y], [0, 0]);
      ratios.push(kit.dist([q.at.x, q.at.y], [p.at.x, p.at.y]) / (2 * (speed + 0.5) * 2 * h + 1e-3));
      compared++;
    }
  }
  return { compared: compared > 60, worstRatioBelowOne: kit.max(ratios) < 1 };
}

function breathOrigin(kit: Kit) {
  const field = solveTransport(commuter, walk(6), cold, {});
  const emitters = new Set(field.parcels.map((p) => p.emitter));
  const nose = field.emitters.find((e) => e.emitter === "nose-breath")!;
  const state = evaluate(commuter, walk(6));
  const anchor = state.anchors["nostrils"]!;
  return {
    breathEmitted: emitters.has("nose-breath") || emitters.has("mouth-breath"),
    plumeAirflow: field.parcels.filter((p) => p.emitter === "body-plume").every((p) => p.carries === "airflow"),
    noseAtNostrils: kit.same(nose.at, { ...anchor.at, z: anchor.z }),
  };
}

function excavatorStates(kit: Kit) {
  const ramp: Asset = {
    ...excavator,
    clips: [{ ...excavator.clips.find((c) => c.id === "start-and-idle")!, id: "ramp", durationS: 14, tracks: [{ target: "operating:engine-load", ease: "linear", keys: [{ t: 0, v: 0 }, { t: 0.8, v: 0.5 }, { t: 1.5, v: 0.2 }, { t: 6, v: 0.2 }, { t: 8, v: 1 }, { t: 14, v: 1 }] }, { target: "emitter:exhaust-stack", ease: "step", keys: [{ t: 0, v: 0 }, { t: 0.8, v: 1 }] }] }],
  };
  const at = (t: number) => solveTransport(ramp, { kind: "clip", clip: "ramp", timeS: t }, cold, {});
  const idle = at(5).emitters[0]!;
  const rated = at(10).emitters[0]!;
  return {
    parcelsBeforeIgnition: at(0.6).parcels.length,
    bornAfterIgnition: kit.min(at(3).parcels.map((p) => p.bornS)) >= 0.8 - 1e-9,
    flowRatio: round(rated.volumeFlowM3S / idle.volumeFlowM3S),
    ratedHotter: rated.temperatureC > idle.temperatureC,
    airflowOnly: at(10).parcels.every((p) => p.carries === "airflow"),
  };
}

function vegetation(_kit: Kit) {
  const field = solveTransport(oak, { kind: "clip", clip: "wind-sway", timeS: 12 }, oak.thermal.environment, {});
  return {
    noRespiration: oak.thermal.respiration === undefined && field.respiration === null,
    parcels: field.parcels.length > 20,
    vapourOnly: field.parcels.every((p) => p.carries === "vapour"),
    anchors: new Set(field.parcels.map((p) => p.id.split("#")[0])).size >= 8,
    condensing: field.parcels.filter((p) => p.condensateKgPerKg > 0).length,
  };
}

function evaporatingVent(kit: Kit) {
  const kettle = load("🔌️appliances/electric-kettle");
  const warm: Environment = { ...cold, airTempC: 30, meanRadiantTempC: 30, relativeHumidity: 0.4 };
  const timeline = { keys: [{ t: 0, environment: cold, ease: "linear" as const }, { t: 200, environment: warm, ease: "linear" as const }] };
  const boil = { kind: "clip", clip: "boil", timeS: 120 } as const;
  const settings = { maxAgeS: 1, pathlines: false };
  const shared = solveTransport(kettle, boil, timeline, settings);
  const alone = solveTransport(structuredClone(kettle), boil, timeline, { ...settings, thermal: (state) => solveThermalAt(state.asset, state.query, timeline) });
  return { parcels: shared.parcels.length > 0, equal: kit.same(shared.parcels, alone.parcels) };
}

function representation(kit: Kit) {
  const sel = (d: number) => ({ evaluate: (a: Asset, q: EvaluationQuery) => evaluate(a, q, { kind: "scale", scale: { denominator: d } }) });
  const a = solveTransport(commuter, walk(5), cold, sel(500));
  const b = solveTransport(structuredClone(commuter), walk(5), cold, sel(50));
  const c = solveTransport(structuredClone(commuter), walk(5), cold);
  return { scale500EqualsScale50: kit.same(a, b), scale500EqualsDefault: kit.same(a, c) };
}

const scenario = (measure: Measure, expect: Record<string, unknown>) => ({
  subject: () => {
    const measured = measure(NATIVE);
    assert.deepEqual(measured, expect);
    return { projection: measured };
  },
  oracle: () => ({ projection: measure(MATHJS) }),
});

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "play-equals-scrub": scenario(playScrub, { instants: 7, identical: true }),
    "loop-continuity": scenario(loopContinuity, { compared: true, worstRatioBelowOne: true }),
    "breath-origin": scenario(breathOrigin, { breathEmitted: true, plumeAirflow: true, noseAtNostrils: true }),
    "excavator-states": scenario(excavatorStates, { parcelsBeforeIgnition: 0, bornAfterIgnition: true, flowRatio: 5, ratedHotter: true, airflowOnly: true }),
    vegetation: scenario(vegetation, { noRespiration: true, parcels: true, vapourOnly: true, anchors: true, condensing: 0 }),
    "evaporating-vent": scenario(evaporatingVent, { parcels: true, equal: true }),
    representation: scenario(representation, { scale500EqualsScale50: true, scale500EqualsDefault: true }),
  },
});

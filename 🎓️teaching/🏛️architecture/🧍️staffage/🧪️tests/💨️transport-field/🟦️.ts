/** 💨️ Transport field: world-space parcels, play = scrub bitwise, no teleport, category sources, streams versus paths, condensation, cancellation, passengers and looping breath. The subject measures the solved fields natively and states the contract; the oracle measures the same fields with mathjs.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://mathjs.org/docs/reference/functions.html
 */
import assert from "node:assert/strict";
import { join } from "node:path";
import * as math from "mathjs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { SCENARIOS, scenario } from "../../🧫️fixtures/💨️transport/🟦️.ts";
import type { EvaluationQuery, TransportField } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { solveTransport } from "../../🔨️modules/💨️transport/🟦️.ts";
import { createTrack } from "../../🔨️modules/💨️transport/🧮️parcels/🟦️.ts";
import { PLUME_SOURCE_EXCESS_K, emissionsAt, STEPS_PER_S } from "../../🔨️modules/💨️transport/🔥️sources/🟦️.ts";
import { moistFrom, enthalpy, volumePerDryKg } from "../../🔨️modules/💨️transport/🌫️air/🟦️.ts";
import { respirationState } from "../../🔨️modules/💨️transport/🫁️respiration/🟦️.ts";
import { DEFAULT_TURBULENCE } from "../../🔨️modules/💨️transport/🟦️.ts";
import { loadCatalogFromFiles, loadEnvironments } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { BREATH_SPREAD_RAD } from "../../🔨️modules/💨️transport/🧮️parcels/🟦️.ts";
import { STAFFAGE_ROOT } from "../🧰️support/🧰️.ts";

type Point = { x: number; y: number; z?: number };
type Kit = { dist: (a: number[], b: number[]) => number; max: (values: number[]) => number; min: (values: number[]) => number; mean: (values: number[]) => number; std: (values: number[]) => number; same: (a: unknown, b: unknown) => boolean };
type Checks = Record<string, boolean>;
type Body = (kit: Kit) => Checks | Promise<Checks>;

const leaves = (value: unknown, numbers: number[] = [], words: string[] = []): { numbers: number[]; words: string[] } => {
  if (typeof value === "number") numbers.push(value);
  else if (Array.isArray(value)) value.forEach((item) => leaves(item, numbers, words));
  else if (value !== null && typeof value === "object") for (const key of Object.keys(value).sort()) (words.push(key), leaves((value as Record<string, unknown>)[key], numbers, words));
  else words.push(String(value));
  return { numbers, words };
};
const bits = (value: unknown): string => {
  const buffer = new Float64Array(1);
  const { numbers, words } = leaves(value);
  return `${words.join("|")}#${numbers.map((n) => ((buffer[0] = n), Array.from(new Uint8Array(buffer.buffer)).join(","))).join("|")}`;
};
const NATIVE: Kit = {
  dist: (a, b) => Math.hypot(...a.map((x, i) => x - b[i]!)),
  max: (values) => Math.max(...values),
  min: (values) => Math.min(...values),
  mean: (values) => values.reduce((a, b) => a + b, 0) / values.length,
  std: (values) => Math.sqrt(values.reduce((a, b) => a + (b - values.reduce((c, d) => c + d, 0) / values.length) ** 2, 0) / values.length),
  same: (a, b) => bits(a) === bits(b),
};
const MATHJS: Kit = {
  dist: (a, b) => Number(math.distance(a, b)),
  max: (values) => Number(math.max(values)),
  min: (values) => Number(math.min(values)),
  mean: (values) => Number(math.mean(values)),
  std: (values) => Number(math.std(values, "uncorrected")),
  same: (a, b) => {
    const [x, y] = [leaves(a), leaves(b)];
    return x.words.join("|") === y.words.join("|") && x.numbers.length === y.numbers.length && (math.deepEqual(x.numbers, y.numbers) as boolean);
  },
};

const calm = SCENARIOS.environments["calm-cold"];
const rest = (t: number): EvaluationQuery => ({ kind: "pose", pose: "rest", timeS: t });
const walk = (t: number): EvaluationQuery => ({ kind: "clip", clip: "walk", timeS: t });
const angleOf = (a: Point, b: Point) => (Math.atan2(b.y - a.y, b.x - a.x) * 180) / Math.PI;
const closeTo = (a: number, b: number, digits: number) => Math.abs(a - b) < 10 ** -digits / 2;
const headTurn = { angleKeysDeg: [[0, 0], [3, 0], [4, 90], [10, 90]] as [number, number][] };
const walking = { rootX: { x0: 0, vx: 1.3 } };
const TRACK = { maxAgeS: 30, seed: 1, layer: null, turbulence: DEFAULT_TURBULENCE, periodSteps: 0 };

function headTurnBody(kit: Kit): Checks {
  const s = scenario("human", headTurn);
  const early = solveTransport(s.asset, rest(3.5), calm, s.options);
  const late = solveTransport(s.asset, rest(6), calm, s.options);
  let compared = 0;
  let fixed = true;
  for (const line of early.pathlines) {
    const later = late.pathlines.find((l) => l.parcel === line.parcel);
    if (later === undefined) continue;
    for (let i = 0; i < line.points.length - 1; i++) {
      fixed &&= kit.same(later.points[i], line.points[i]);
      compared++;
    }
  }
  const heading = (t: number) => {
    const d = solveTransport(s.asset, rest(t), calm, s.options).emitters.find((e) => e.emitter === "nose")!.direction;
    return Math.atan2(d.y, d.x);
  };
  const field = solveTransport(s.asset, rest(9.3), calm, s.options);
  const first = (born: number) => {
    const p = field.parcels.filter((q) => q.emitter === "nose").sort((a, b) => Math.abs(a.bornS - born) - Math.abs(b.bornS - born))[0]!;
    const line = field.pathlines.find((l) => l.parcel === p.id)!;
    return { bornS: p.bornS, angle: angleOf(line.points[0]!, line.points[1]!) };
  };
  const old = first(2.4);
  const fresh = first(7.6);
  return {
    pathlinesCompared: compared > 20,
    earlierPointsUnchanged: fixed,
    turnedNinetyDegrees: closeTo(((heading(6) - heading(2)) * 180) / Math.PI, 90, 9),
    oldBornBeforeTurn: old.bornS < 3,
    freshBornAfterTurn: fresh.bornS > 7,
    oldAlongOldHead: old.angle > -90 && old.angle < -35,
    freshAlongNewHead: fresh.angle > 5 && fresh.angle < 55,
  };
}

function walkingTrailBody(kit: Kit): Checks {
  const s = scenario("human", walking);
  const field = solveTransport(s.asset, walk(9), calm, s.options);
  const nose = field.parcels.filter((p) => p.emitter === "nose" || p.emitter === "mouth");
  const births = nose.map((p) => ({ born: p.bornS, x0: field.pathlines.find((l) => l.parcel === p.id)!.points[0]!.x }));
  const span = kit.max(births.map((b) => b.x0)) - kit.min(births.map((b) => b.x0));
  const oldest = [...nose].sort((a, b) => b.ageS - a.ageS)[0]!;
  const home = 1.3 * oldest.bornS + 0.09;
  return {
    manyParcels: nose.length > 30,
    emittedLate: kit.max(births.map((b) => b.born)) > 2.4,
    atBirthPosition: births.every((b) => closeTo(b.x0, 1.3 * b.born + 0.09, 9)),
    trailSpansFiveMetres: span > 5,
    oldestNearBirth: Math.abs(oldest.at.x - home) < 1.5,
    sourceMovedOn: 1.3 * 9 + 0.09 - oldest.at.x > 4,
  };
}

function windChangeBody(kit: Kit): Checks {
  const s = scenario("human");
  const gust = solveTransport(s.asset, rest(9), SCENARIOS.environments.gust, s.options);
  const still = solveTransport(s.asset, rest(9), calm, s.options);
  let before = 0;
  let after = 0;
  let agree = true;
  let pushed = true;
  for (const line of gust.pathlines) {
    const other = still.pathlines.find((l) => l.parcel === line.parcel);
    if (other === undefined) continue;
    const p = gust.parcels.find((q) => q.id === line.parcel)!;
    line.points.forEach((pt, i) => {
      const t = p.bornS + (line.ages[i] ?? 0);
      if (t < 5.95 && i < other.points.length - 1) {
        agree &&= kit.same(pt, other.points[i]);
        before++;
      }
    });
    if (p.ageS > 2) {
      pushed &&= line.points[line.points.length - 1]!.x > other.points[other.points.length - 1]!.x;
      after++;
    }
  }
  return { calmBeforeChange: agree, manyCompared: before > 30, pushedDownwind: pushed, severalPushed: after > 3 };
}

function playScrubBody(kit: Kit): Checks {
  const make = () => scenario("human", { ...headTurn, ...walking });
  const s = make();
  const times = [1.55, 2.5, 3.0, 4.2, 5.04, 6.4];
  const reference = new Map(times.map((t) => [t, solveTransport(s.asset, walk(t), calm, make().options)]));
  let identical = true;
  let hits = 0;
  for (const fps of [24, 25, 30, 60]) {
    const played = make();
    for (let i = 0; i <= 7 * fps; i++) {
      const t = i / fps;
      const field = solveTransport(played.asset, walk(t), calm, played.options);
      const hit = times.find((x) => Math.abs(x - t) < 1e-12);
      if (hit !== undefined) {
        identical &&= kit.same(field, reference.get(hit));
        hits++;
      }
    }
    for (const t of [...times].reverse()) identical &&= kit.same(solveTransport(played.asset, walk(t), calm, played.options), reference.get(t));
  }
  return { identical, hits: hits > 0 };
}

function noTeleportBody(kit: Kit): Checks {
  const s = scenario("human", { ...headTurn, ...walking });
  const options = { ...s.options, turbulence: { intensity: 0, floorMS: 1e-3, lagrangianTimeS: 1 }, pathlines: false };
  let previous = new Map(solveTransport(s.asset, walk(1.1), calm, options).parcels.map((p) => [p.id, p]));
  const ratios: number[] = [0];
  for (let n = 1; n <= 160; n++) {
    const field = solveTransport(s.asset, walk(1.1 + n / STEPS_PER_S), calm, options);
    const next = new Map(field.parcels.map((p) => [p.id, p]));
    for (const [id, p] of next) {
      const q = previous.get(id);
      if (q === undefined) continue;
      const speed = kit.max([kit.dist([p.velocity.x, p.velocity.y], [0, 0]), kit.dist([q.velocity.x, q.velocity.y], [0, 0])]);
      ratios.push(kit.dist([p.at.x, p.at.y], [q.at.x, q.at.y]) / (speed / STEPS_PER_S + 1e-4));
    }
    previous = next;
  }
  return { worstBelowOneAndAHalf: kit.max(ratios) < 1.5 };
}

function seedBody(kit: Kit): Checks {
  const s = scenario("human");
  const a = solveTransport(s.asset, rest(4), calm, { ...s.options, seed: 7 });
  const b = solveTransport(s.asset, rest(4), calm, { ...s.options, seed: 7 });
  const c = solveTransport(s.asset, rest(4), calm, { ...s.options, seed: 8 });
  return { sameSeedSame: kit.same(a, b), otherSeedDiffers: !kit.same(a, c) };
}

function breathPatternBody(_kit: Kit): Checks {
  const s = scenario("human");
  const field = solveTransport(s.asset, rest(9.9), calm, s.options);
  const breath = field.parcels.filter((p) => p.emitter === "nose" || p.emitter === "mouth");
  let exhaling = true;
  for (const p of breath) {
    const before = respirationState(s.asset, rest(p.bornS - 1 / 60))!;
    const after = respirationState(s.asset, rest(p.bornS + 1 / 60))!;
    exhaling &&= before.flowM3S > 0 || after.flowM3S > 0;
  }
  const active = { kind: "pose", pose: "active", timeS: 4 } as const;
  const active_emitters = new Set(solveTransport(s.asset, active, calm, s.options).parcels.filter((p) => p.emitter !== "plume").map((p) => p.emitter));
  const rested = new Set(breath.map((p) => p.emitter));
  return { breathExists: breath.length > 0, restUsesNose: rested.size === 1 && rested.has("nose"), onlyWhileExhaling: exhaling, activeUsesMouth: active_emitters.size === 1 && active_emitters.has("mouth") };
}

function tidalVolumeBody(_kit: Kit): Checks {
  const s = scenario("human");
  const track = createTrack(s.asset, rest(0), calm, TRACK, s.options.evaluate, s.options.thermal);
  const volume = (emitter: number) => {
    let v = 0;
    for (let k = 0; k < 150; k++) for (const e of emissionsAt(track.world, emitter, k)) v += e.md * volumePerDryKg(moistFrom(e.h, e.wt, 101325).tC, e.wt, 101325);
    return v * 1000;
  };
  return { noseHalfLitre: closeTo(volume(0), 0.5, 9), mouthSilent: closeTo(volume(1), 0, 12) };
}

function exhaustBody(kit: Kit): Checks {
  const s = scenario("machine");
  const state = (t: number) => solveTransport(s.asset, { kind: "pose", pose: "idle", timeS: t }, calm, s.options);
  const field = state(12);
  const born = field.parcels.map((p) => p.bornS);
  return {
    noParcelBeforeIgnition: state(1).parcels.length === 0,
    inactiveBeforeIgnition: state(1).emitters[0]!.active === false,
    halfFlow: closeTo(state(2.5).emitters[0]!.volumeFlowM3S, 0.025, 12),
    halfTemperature: closeTo(state(2.5).emitters[0]!.temperatureC, 5 + 75, 9),
    ratedFlow: closeTo(state(5).emitters[0]!.volumeFlowM3S, 0.05, 12),
    exitVelocity: closeTo(state(5).emitters[0]!.exitVelocityMS, 0.05 / (Math.PI * 0.025 ** 2), 9),
    inactiveAfterShutdown: field.emitters[0]!.active === false,
    bornAfterIgnition: kit.min(born) > 2,
    bornBeforeShutdown: kit.max(born) < 9.1,
    airflowOnly: field.parcels.every((p) => p.carries === "airflow"),
  };
}

function plumeHeatBody(kit: Kit): Checks {
  const s = scenario("human");
  const track = createTrack(s.asset, rest(0), calm, TRACK, s.options.evaluate, s.options.thermal);
  const emissions = Array.from({ length: 50 }, (_, k) => emissionsAt(track.world, 2, k)).flat();
  const heat = emissions.reduce((sum, e) => sum + e.md * (e.h - enthalpy(5, track.world.ambientAt(1).wv, 0)), 0);
  const field = solveTransport(s.asset, rest(8), calm, s.options);
  const plume = field.parcels.filter((p) => p.emitter === "plume");
  const rising = plume.filter((p) => p.ageS > 2);
  return {
    sixtyWatts: closeTo(heat / ((50 * 12) / STEPS_PER_S), 60, -0.5),
    plumeExcess: PLUME_SOURCE_EXCESS_K === 2,
    manyPlumeParcels: plume.length > 30,
    allRising: rising.every((p) => p.velocity.y > 0),
    plumeHighEnough: kit.max(plume.map((p) => p.at.y)) > 2.2,
  };
}

function transpirationBody(kit: Kit): Checks {
  const s = scenario("tree");
  const env = { ...SCENARIOS.assets.tree.thermal.environment };
  const field = solveTransport(s.asset, { kind: "pose", pose: "summer", timeS: 12 }, env, s.options);
  const starts = new Set(field.pathlines.map((l) => l.points[0]!.x.toFixed(6)));
  const track = createTrack(s.asset, { kind: "pose", pose: "summer" }, env, TRACK, s.options.evaluate, s.options.thermal);
  const wa = track.world.ambientAt(1).wv;
  let vapour = 0;
  for (let k = 0; k < 20; k++) for (const e of emissionsAt(track.world, 0, k)) vapour += e.md * (e.wt - wa);
  const lambda = 2.501e6 - 2361 * 22;
  return {
    manyParcels: field.parcels.length > 20,
    vapourOnly: field.parcels.every((p) => p.carries === "vapour"),
    noExitVelocity: field.emitters[0]!.exitVelocityMS === 0,
    ambientTemperature: field.parcels.every((p) => Math.abs(p.excessK) < 1e-6),
    sixAnchors: starts.size === 6,
    leftmostAnchor: closeTo(kit.min([...starts].map(Number)), -1.5, 9),
    rightmostAnchor: closeTo(kit.max([...starts].map(Number)), 1.5, 9),
    latentFlux: closeTo(vapour / (20 * 0.5), 150 / lambda, 8),
  };
}

function condensationBody(kit: Kit): Checks {
  const s = scenario("human");
  const room = { domain: { min: { x: -5, y: 0, z: -5 }, max: { x: 5, y: 6, z: 5 } } };
  const cold = solveTransport(s.asset, rest(2.6), calm, { ...s.options, flow: room });
  const fog = cold.flow!.puffs.filter((puff) => puff.condensateKgPerKg > 0);
  let carried = true;
  for (const puff of fog) {
    const parcel = cold.parcels.find((p) => p.at === puff.at)!;
    carried &&= kit.same(puff, { at: parcel.at, radiusM: parcel.radiusM, excessK: parcel.excessK, vapourExcessKgPerKg: parcel.vapourExcessKgPerKg, condensateKgPerKg: parcel.condensateKgPerKg, carries: parcel.carries });
  }
  const warm = solveTransport(s.asset, rest(2.6), { ...calm, airTempC: 30, relativeHumidity: 0.5 }, { ...s.options, flow: room });
  return {
    fogInColdAir: fog.length > 3,
    fogIsTheCondensingParcels: fog.length === cold.parcels.filter((p) => p.condensateKgPerKg > 0).length,
    puffsCarryParcelState: carried,
    dewPointBelowAir: cold.flow!.ambient.dewPointC < calm.airTempC,
    noCondensationInWarmAir: warm.parcels.filter((p) => p.condensateKgPerKg > 0).length === 0,
    everyParcelAPuff: warm.flow!.puffs.length === warm.parcels.length,
    noFogInWarmAir: warm.flow!.puffs.filter((puff) => puff.condensateKgPerKg > 0).length === 0,
  };
}

function streamsBody(kit: Kit): Checks {
  const tree = scenario("tree");
  const straight = solveTransport(tree.asset, { kind: "pose", pose: "summer", timeS: 0 }, { ...SCENARIOS.assets.tree.thermal.environment, windMS: 2, windDirectionDeg: 0 }, { ...tree.options, pathlines: false, flow: { obstacles: [], domain: { min: { x: -4, y: 0, z: -4 }, max: { x: 4, y: 8, z: 4 } } } }).flow!;
  const horizontal: number[] = [0];
  const speeds: number[] = [0];
  const steps: number[] = [0];
  let ambient = true;
  let noExcess = true;
  for (const stream of straight.streams) {
    ambient &&= stream.role === "ambient";
    for (const p of stream.points) horizontal.push(kit.dist([p.y, p.z], [stream.seed.y, stream.seed.z]));
    for (const v of stream.speedMS) speeds.push(Math.abs(v - 2));
    for (const k of stream.excessK) noExcess &&= k === 0;
    for (let i = 1; i < stream.points.length - 1; i++) steps.push(Math.abs(stream.points[i]!.x - stream.points[i - 1]!.x - straight.model.stepM), Math.abs(stream.travelS[i]! - stream.travelS[i - 1]! - straight.model.stepM / 2));
  }
  const machine = scenario("machine");
  const domain = { min: { x: -30, y: 0, z: -30 }, max: { x: 30, y: 30, z: 30 } };
  const field = solveTransport(machine.asset, { kind: "pose", pose: "idle", timeS: 9.4 }, SCENARIOS.environments.gust, { ...machine.options, flow: { domain } });
  const line = field.pathlines.filter((l) => l.points.length > 20).sort((a, b) => b.points.length - a.points.length)[0]!;
  const first = angleOf(line.points[0]!, line.points[2]!);
  const last = angleOf(line.points[line.points.length - 3]!, line.points[line.points.length - 1]!);
  const path = field.flow!.paths.find((candidate) => candidate.parcel === line.parcel)!;
  const quiet = solveTransport(machine.asset, { kind: "pose", pose: "idle", timeS: 9.4 }, SCENARIOS.environments.gust, { ...machine.options, pathlines: false, flow: { domain } }).flow!.paths;
  return {
    windOnlyHasNoPuffsOrPaths: straight.puffs.length + straight.paths.length === 0,
    severalStreams: straight.streams.length > 3,
    ambientStreams: ambient,
    streamsHorizontal: kit.max(horizontal) < 1e-12,
    streamsAtWindSpeed: kit.max(speeds) < 1e-12,
    streamsWithoutExcess: noExcess,
    oneStepPerPoint: kit.max(steps) < 1e-12,
    pathBends: Math.abs(first - last) > 10,
    pathIsPathline: path.points === line.points && path.ageS === line.ages,
    pathCarriesExcess: path.excessK === field.parcels.find((p) => p.id === line.parcel)!.excessK,
    onePathPerPathline: field.flow!.paths.length === field.pathlines.filter((l) => l.points.length > 1).length,
    streamsOfTheInstant: field.flow!.streams.length > 0 && field.flow!.streams.some((l) => l.points.length > 10),
    pathsOnlyWhenAsked: quiet.length === 0,
  };
}

function inhalationBody(kit: Kit): Checks {
  const s = scenario("human");
  const bare = { ...s.asset, thermal: { ...s.asset.thermal, emitters: s.asset.thermal.emitters.filter((e) => e.kind === "breath") } };
  const field = solveTransport(bare, rest(0.8), calm, { ...s.options, pathlines: false, flow: { obstacles: [], stepM: 0.015, domain: { min: { x: -3, y: 0, z: -3 }, max: { x: 3, y: 4, z: 3 } } } });
  const nose = field.emitters.find((e) => e.emitter === "nose")!;
  const distance = (p: { x: number; y: number; z: number }) => kit.dist([p.x, p.y, p.z], [nose.at.x, nose.at.y, nose.at.z]);
  const near = field.flow!.streams.filter((l) => l.role === "inhaled" && distance(l.seed) < 0.05);
  return {
    inhaling: field.respiration!.phase === "inhale",
    sixStreams: near.length === 6,
    endNearer: near.every((stream) => distance(stream.points[stream.points.length - 1]!) < distance(stream.seed) + 1e-12),
    beganFarther: near.every((stream) => distance(stream.points[0]!) > distance(stream.seed)),
  };
}

function jobControlBody(_kit: Kit): Checks {
  const s = scenario("human");
  const seen: [number, number][] = [];
  solveTransport(s.asset, rest(5), calm, { ...s.options, progress: (d, t) => seen.push([d, t]) });
  const controller = new AbortController();
  controller.abort();
  let cancelled = false;
  try {
    solveTransport(s.asset, rest(5), calm, { ...s.options, signal: controller.signal });
  } catch (error) {
    cancelled = /cancelled/.test((error as Error).message);
  }
  return { progressReported: seen.length > 2, progressReachesTotal: seen[seen.length - 1]![0] === seen[seen.length - 1]![1], abortedSignalCancels: cancelled };
}

function passengersBody(_kit: Kit): Checks {
  const s = scenario("carrier");
  const field = solveTransport(s.asset, { kind: "pose", pose: "rest", timeS: 9.7 }, calm, s.options);
  const own = new Set(field.parcels.map((p) => p.emitter));
  const track = createTrack(s.asset, rest(0), calm, TRACK, s.options.evaluate, s.options.thermal);
  let v = 0;
  for (let k = 0; k < 450; k++) for (const e of emissionsAt(track.world, 3, k)) v += e.md * volumePerDryKg(moistFrom(e.h, e.wt, 101325).tC, e.wt, 101325);
  return { passengerEmitsOwnBreath: own.has("toddler-nose"), carrierEmits: own.has("nose"), passengerTidalVolume: closeTo(v * 1000, 0.12 * 6, 9) };
}

const loaded = async () => {
  const catalog = await loadCatalogFromFiles(join(STAFFAGE_ROOT, "🗂️catalog"), undefined, new Set(["standing-adult"]));
  const environment = (await loadEnvironments(join(STAFFAGE_ROOT, "🗂️catalog")))!.presets.find((preset) => preset.id === "office-still")!.environment;
  return { asset: catalog.assets.find((asset) => asset.id === "standing-adult")!, environment };
};
const idle = (t: number): EvaluationQuery => ({ kind: "clip", clip: "idle-breathing", timeS: t });

async function loopRepeatBody(kit: Kit): Promise<Checks> {
  const { asset, environment } = await loaded();
  const options = { maxAgeS: 3.5, periodS: 5 };
  const first = solveTransport(asset, idle(3.5), environment, options);
  const flat = (field: TransportField) => field.pathlines.flatMap((l) => l.points.flatMap((q) => [q.x, q.y]));
  const checks: Checks = { manyParcels: first.parcels.length > 40 };
  for (const later of [8.5, 13.5]) {
    const again = solveTransport(asset, idle(later), environment, options);
    const gaps = first.parcels.map((p, i) => kit.dist([again.parcels[i]!.at.x, again.parcels[i]!.at.y], [p.at.x, p.at.y]));
    const lines = flat(first).map((value, i) => Math.abs(flat(again)[i]! - value));
    checks[`sameParcelCountAt${later}`] = again.parcels.length === first.parcels.length;
    checks[`sameParcelsAt${later}`] = kit.max(gaps) < 5e-7 * Math.SQRT2;
    checks[`samePathlineLengthAt${later}`] = flat(again).length === flat(first).length;
    checks[`samePathlinesAt${later}`] = kit.max(lines) < 5e-7;
  }
  return checks;
}

async function loopDiffersBody(kit: Kit): Promise<Checks> {
  const { asset, environment } = await loaded();
  const first = solveTransport(asset, idle(3.5), environment, { maxAgeS: 3.5 });
  const later = solveTransport(asset, idle(8.5), environment, { maxAgeS: 3.5 });
  return { differsFromLoopToLoop: !kit.same(later.parcels.map((p) => p.at.x), first.parcels.map((p) => p.at.x)) };
}

async function breathFanBody(kit: Kit): Promise<Checks> {
  const { asset, environment } = await loaded();
  const field = solveTransport(asset, idle(3.5), environment, { maxAgeS: 3.5, periodS: 5 });
  const angles = field.pathlines.filter((line) => line.emitter === "nose-breath" && line.points.length > 1 && Math.hypot(line.points[1]!.x - line.points[0]!.x, line.points[1]!.y - line.points[0]!.y) > 0.05).map((line) => angleOf(line.points[0]!, line.points[1]!));
  const deviation = kit.std(angles);
  return { manyAngles: angles.length > 20, fanned: deviation > 2, withinJetHalfAngle: deviation < ((2 * BREATH_SPREAD_RAD) / Math.PI) * 180 };
}

const verdict = (body: Body) => ({
  subject: async () => {
    const checks = await body(NATIVE);
    const failed = Object.entries(checks).filter(([, ok]) => ok !== true).map(([name]) => name);
    assert.deepEqual(failed, [], `failed: ${failed.join(", ")}`);
    return { projection: checks };
  },
  oracle: async () => ({ projection: await body(MATHJS) }),
});

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "head-turn": verdict(headTurnBody),
    "walking-trail": verdict(walkingTrailBody),
    "wind-change": verdict(windChangeBody),
    "play-equals-scrub": verdict(playScrubBody),
    "no-teleport": verdict(noTeleportBody),
    "seed-determinism": verdict(seedBody),
    "breath-pattern": verdict(breathPatternBody),
    "tidal-volume": verdict(tidalVolumeBody),
    "exhaust-level": verdict(exhaustBody),
    "plume-heat": verdict(plumeHeatBody),
    transpiration: verdict(transpirationBody),
    condensation: verdict(condensationBody),
    "streams-not-paths": verdict(streamsBody),
    inhalation: verdict(inhalationBody),
    "job-control": verdict(jobControlBody),
    passengers: verdict(passengersBody),
    "loop-repeat": verdict(loopRepeatBody),
    "loop-differs": verdict(loopDiffersBody),
    "breath-fan": verdict(breathFanBody),
  },
});

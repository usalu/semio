/** 💨️ Air transport of the staffage archive: world-space Lagrangian parcels released by category-specific sources, their pathlines, modelled condensation and the flow field every drawing of the air reads.
 *
 * `solveTransport(asset, query, environment, options)` returns the {@link TransportField} at the query's absolute time. The result is a pure function of that time: parcels are born on a global
 * emission grid at the emitter's world position, direction and speed of the instant they are born (the asset is evaluated at that time), then integrated on a global 1/120 s step grid with
 * ambient wind from the environment timeline, their own decaying jet momentum, buoyancy and entrainment; once emitted a parcel never moves with the emitter again, never resets at a clip loop
 * boundary, and playing at any frame rate or scrubbing yields bit-identical parcels (the cache only skips repeated work). It is an integral-model illustration, not CFD.
 *
 * Models and sources: see `🧮️parcels` (parcel equations), `🔥️sources` (breath, exhaust/vent/flue/fan, plume, transpiration), `🫁️respiration`, `🌊️flow` (the Eulerian field, its streams, tracers and paths), `🌊️flow/🪨️obstacles` (the body of the asset as obstacles the air and the parcels go around), `🌬️ambient`, `🌫️air`.
 *
 * @see ../../🧬️schema/🟦️.ts — `Emitter`, `Respiration`
 * @see ../🔗️contracts/🟦️.ts — `TransportField`
 * @see ./🧮️parcels/🟦️.ts — the parcel model and its literature
 */
import type { Asset, Environment, Text } from "../../🧬️schema/🟦️.ts";
import type { EnvironmentTimeline, EvaluatedState, EvaluationQuery, JobControl, ThermalField, TransportField } from "../🔗️contracts/🟦️.ts";
import { evaluate } from "../🧮️evaluation/🟦️.ts";
import { solveThermal, solveThermalAt, thermalSession } from "../🌡️thermal/🟦️.ts";
import { type BoundaryLayer, type Turbulence } from "./🌬️ambient/🟦️.ts";
import { ambientAt } from "./🌬️ambient/🟦️.ts";
import { type Resolved, type Track, createTrack, parcelsAt } from "./🧮️parcels/🟦️.ts";
import { STEPS_PER_S, emitterStates } from "./🔥️sources/🟦️.ts";
import { breathPatternAt, respirationState, respirationSubjects, routeShares } from "./🫁️respiration/🟦️.ts";
import { type FlowOptions, type Sink, flowAt, flowDomainOf } from "./🌊️flow/🟦️.ts";
import { queryKey } from "./🫁️respiration/🟦️.ts";
import { obstaclesOf } from "./🌊️flow/🪨️obstacles/🟦️.ts";

export { breathAt, breathPatternAt, exhaledAir, exhaledVolumeM3, respirationOffsets, respirationState, respirationSubjects, respiratoryHeat, routeShares, emitterOwner } from "./🫁️respiration/🟦️.ts";
export { environmentAt } from "../🌡️thermal/🌤️environment/🟦️.ts";
export { STEPS_PER_S } from "./🔥️sources/🟦️.ts";
export { ENTRAINMENT_SEED_RADII, INTERIOR_SEED_RADII, PASSIVE_SPEED_MS, PUFF_KEPT_RADII, PUFF_MIN_SPACING, PUFF_OWN_RADII, FAR_RADII, FLOW_MIN_SPEED_MS, GROUP_SLICES, TRACER_EXPOSURE_S, TRACER_GAP_STREAKS, TRACER_PERIOD_S, entrainmentOf, flowAt, flowDetailOf, flowDomainOf, flowMarks, moveFlow, flowSampler, flowSeeds, flowTrails, streamAt, streamFrom, streamOf, thinPuffs, thinStreams, traceStream, trailOf, FLOW_SPACING_MM } from "./🌊️flow/🟦️.ts";
export type { FlowDetail, FlowDomain, FlowOptions, FlowSample, Sink } from "./🌊️flow/🟦️.ts";
export { dewPointC } from "./🌫️air/🟦️.ts";
export { FOLIAGE_AREA_DENSITY_M, FOLIAGE_DRAG, LATTICE_COVER, OBSTACLE_CAP, OBSTACLE_REACH, OBSTACLE_SHELL, OBSTACLE_SKIN, OBSTACLE_SPEED_UP, OBSTACLE_VEIL, OCCLUSION_MARGIN, blendObstacles, bodyClusters, deflect, flowVisibility, insideWall, obstacleLevel, obstaclesOf, openingsOf, packWalls, pushOut } from "./🌊️flow/🪨️obstacles/🟦️.ts";
export type { BodyCluster, Opening, Walls } from "./🌊️flow/🪨️obstacles/🟦️.ts";
export { WIND_RAKE_ACROSS } from "./🌊️flow/🟦️.ts";

/** 🎛️ Options of {@link solveTransport}. Defaults: parcels live 30 s, no period (`periodS`: the length of a looping clip; the random walk and the exhale spread then repeat with it, so the field is periodic and a loop wraps without a jump), seed 1, uniform wind, turbulence intensity 0.1 with a 0.03 m/s floor and T_L = 1 s, pathlines on.
 * `flow` (off by default) adds the thermodynamic flow field of the instant (`true` or its {@link FlowOptions}; without a `domain` the flow is shown in the domain around the evaluated body, {@link flowDomainOf}; without `obstacles` the air flows around the body of the evaluated asset, {@link obstaclesOf}).
 * `bodyScale` names the authored volume the body is taken from, for the parcels and the flow (default: the finest authored scale, so the air meets one body whatever scale is drawn; an asset without an authored volume has no obstacles).
 * `evaluate` and `thermal` replace the asset evaluation and the thermal solver (the plume and transpiration strengths come from `thermal`). */
export type TransportOptions = JobControl & {
  readonly maxAgeS?: number;
  readonly periodS?: number;
  readonly seed?: number;
  readonly boundaryLayer?: BoundaryLayer;
  readonly turbulence?: Turbulence;
  readonly pathlines?: boolean;
  readonly flow?: boolean | FlowOptions;
  readonly bodyScale?: number;
  readonly evaluate?: (asset: Asset, query: EvaluationQuery) => EvaluatedState;
  readonly thermal?: (state: EvaluatedState, environment: Environment) => ThermalField;
};

/** 🌪️ The default turbulence: σ_u = max(0.1·wind, 0.03 m/s) with a 1 s Lagrangian time scale (illustrative). */
export const DEFAULT_TURBULENCE: Turbulence = { intensity: 0.1, floorMS: 0.03, lagrangianTimeS: 1 };

const TRACKS = new WeakMap<Asset, Map<string, Track>>();
const IDS = new WeakMap<object, number>();
const ENVIRONMENTS = new WeakMap<object, string>();

function identity(f: object | undefined): number {
  if (f === undefined) return 0;
  let id = IDS.get(f);
  if (id === undefined) IDS.set(f, (id = IDS_NEXT++));
  return id;
}
let IDS_NEXT = 1;

function environmentKey(environment: Environment | EnvironmentTimeline): string {
  let key = ENVIRONMENTS.get(environment);
  if (key === undefined) ENVIRONMENTS.set(environment, (key = JSON.stringify(environment)));
  return key;
}

const note = (en: string, de: string): Text => ({ en, de });

const followsEvaporation = (asset: Asset): boolean => asset.thermal.emitters.some((emitter) => emitter.region !== undefined && emitter.kind !== "plume" && emitter.kind !== "transpiration" && emitter.kind !== "breath");

/** 🧊️ The thermal function of a track whose emitters follow a region's evaporation: the temperatures of the region come from the input history of the query, because a quasi-steady solve would boil the water the moment the element is switched on. One {@link thermalSession} serves the track and it is solved against the whole environment timeline of the track, not against the environment sampled at one time, so the history sees the same wind, air and sun as the parcels. */
function transientThermal(options: TransportOptions, environment: Environment | EnvironmentTimeline): (state: EvaluatedState, sampled: Environment) => ThermalField {
  const session = thermalSession();
  return (state) => solveThermalAt(state.asset, state.query, environment, { session, ...(options.evaluate === undefined ? {} : { evaluate: options.evaluate }) });
}

/** 🛤️ The track of a query: every state and thermal field of its history, about 400 MB for a 587-bone rig, so an asset keeps only the latest one (the files of one pose or clip are written one after the other, and a track that was dropped is built again, never different). */
function trackOf(asset: Asset, query: EvaluationQuery, environment: Environment | EnvironmentTimeline, options: TransportOptions, settings: Resolved): Track {
  const key = [queryKey(query), environmentKey(environment), JSON.stringify(settings), identity(options.evaluate), identity(options.thermal)].join("|");
  let tracks = TRACKS.get(asset);
  if (tracks === undefined) TRACKS.set(asset, (tracks = new Map()));
  let track = tracks.get(key);
  if (track === undefined) {
    if (tracks.size >= 1) tracks.delete(tracks.keys().next().value as string);
    track = createTrack(asset, query, environment, settings, options.evaluate ?? evaluate, options.thermal ?? (followsEvaporation(asset) ? transientThermal(options, environment) : solveThermal));
    tracks.set(key, track);
  }
  return track;
}

/** 🚰️ The transport field at the query's absolute time (`timeS`, 0 for poses without one) in the environment (constant or timeline). Cancellable and progress-reporting through `options`. */
export function solveTransport(asset: Asset, query: EvaluationQuery, environment: Environment | EnvironmentTimeline, options: TransportOptions = {}): TransportField {
  const timeS = Math.max(0, query.timeS ?? 0);
  const settings: Resolved = { maxAgeS: options.maxAgeS ?? 30, seed: options.seed ?? 1, layer: options.boundaryLayer ?? null, turbulence: options.turbulence ?? DEFAULT_TURBULENCE, periodSteps: Math.round((options.periodS ?? 0) * STEPS_PER_S), ...(options.bodyScale === undefined ? {} : { bodyScale: options.bodyScale }) };
  const track = trackOf(asset, query, environment, options, settings);
  const label = note("Solving air transport", "Luftbewegung wird berechnet");
  const { parcels, pathlines } = parcelsAt(track, timeS, options.pathlines !== false, options.signal, (done, total) => options.progress?.(done, total, label));
  const emitters = emitterStates(track.world, timeS);
  const ambient = ambientAt(environment, timeS, settings.layer, settings.turbulence);
  const respiration = respirationState(asset, track.world.queryAt(timeS));
  const sinks: Sink[] = [];
  const now = track.world.queryAt(timeS);
  for (const { subject, respiration: resp } of respirationSubjects(asset)) {
    const rs = respirationState(asset, now, subject);
    const pattern = breathPatternAt(asset, now, subject);
    if (rs === null || pattern === null || rs.flowM3S >= 0) continue;
    const shares = routeShares(resp, pattern);
    emitters.forEach((state, i) => {
      const share = resp.noseEmitter === state.emitter ? shares.nose : resp.mouthEmitter === state.emitter ? shares.mouth : 0;
      if (share > 0) sinks.push({ at: state.at, diameterM: asset.thermal.emitters[i]!.diameterM, flowM3S: -rs.flowM3S * share });
    });
  }
  const flowOptions = options.flow === undefined || options.flow === false ? null : options.flow === true ? {} : options.flow;
  let flow: TransportField["flow"] = null;
  if (flowOptions !== null) {
    const state = track.world.stateAt(timeS);
    flow = flowAt(timeS, parcels, emitters, asset.thermal.emitters, ambient, sinks, { ...flowOptions, domain: flowOptions.domain ?? flowDomainOf(state.bounds, asset.dimensions.widthM / 2, state.root.z, state.groundGrade), obstacles: flowOptions.obstacles ?? obstaclesOf(state, settings.bodyScale) }, pathlines);
  }
  return {
    timeS,
    emitters,
    parcels,
    pathlines,
    flow,
    respiration,
    model: { stepS: 1 / STEPS_PER_S, maxAgeS: settings.maxAgeS, seed: settings.seed },
    notes: [
      note(
        "Integral Lagrangian model: parcels are slices of jets and plumes entraining ambient air (Morton–Taylor–Turner), advected by the wind timeline and their own momentum and buoyancy; parcel positions are a pure function of absolute time. Not CFD, not validated against measurements.",
        "Integrales Lagrange-Modell: Teilchen sind Scheiben von Strahlen und Fahnen, die Umgebungsluft einmischen (Morton–Taylor–Turner), vom Windverlauf sowie eigenem Impuls und Auftrieb getragen; die Teilchenorte sind eine reine Funktion der absoluten Zeit. Keine CFD, nicht an Messungen validiert.",
      ),
      note(
        "Condensation is modelled: a parcel whose mixed state is supersaturated (mixing line of the emitted air with the ambient air) carries condensate; the flow view draws it as fog.",
        "Kondensation ist modelliert: ein Teilchen, dessen Mischzustand übersättigt ist (Mischgerade der abgegebenen Luft mit der Umgebungsluft), trägt Kondensat; die Strömungsansicht zeichnet es als Nebel.",
      ),
    ],
  };
}

/** ⏳️ How {@link developTransport} reaches a time: the history from `fromS` (default: one parcel life `maxAgeS` before the query time, the oldest parcel that can still be alive) is integrated in slices of `sliceS` seconds (default 0.25) with a pause between two slices (`pause`, default a macrotask) so the caller stays responsive. */
export type DevelopOptions = TransportOptions & { readonly fromS?: number; readonly sliceS?: number; readonly pause?: () => Promise<void> };

const macrotask = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

/** 🕰️ The time on the transport timeline at which the field of a query has developed for `developS` seconds: the query time moved on by that history, in whole periods when the field is periodic (`periodS`, a looping clip) so the pose of the instant stays the same. */
export function developedTimeS(timeS: number, developS: number, periodS = 0): number {
  return periodS > 0 ? timeS + Math.ceil(developS / periodS - 1e-9) * periodS : timeS + developS;
}

/** 🌱️ {@link solveTransport} at the query time without blocking: the history before it is integrated slice by slice, each slice reports progress (`done` of `total` slices) and the signal is checked between slices (a cancelled run rejects with the signal's reason). The slices only warm the solver's cache, so the result is bit-identical to one cold `solveTransport` at that time. */
export async function developTransport(asset: Asset, query: EvaluationQuery, environment: Environment | EnvironmentTimeline, options: DevelopOptions = {}): Promise<TransportField> {
  const { fromS, sliceS = 0.25, pause = macrotask, signal, progress, ...solver } = options;
  const target = Math.max(0, query.timeS ?? 0);
  const from = Math.min(target, Math.max(0, fromS ?? target - (options.maxAgeS ?? 30)));
  const total = Math.max(1, Math.ceil((target - from) / sliceS - 1e-9));
  const label = note("Developing the air flow", "Luftströmung wird entwickelt");
  for (let i = 1; i < total; i++) {
    if (signal?.aborted) throw signal.reason ?? new DOMException("transport solve cancelled", "AbortError");
    solveTransport(asset, { ...query, timeS: from + i * sliceS } as EvaluationQuery, environment, { ...solver, pathlines: false, flow: false });
    progress?.(i, total, label);
    await pause();
  }
  if (signal?.aborted) throw signal.reason ?? new DOMException("transport solve cancelled", "AbortError");
  const field = solveTransport(asset, { ...query, timeS: target } as EvaluationQuery, environment, { ...solver, ...(signal === undefined ? {} : { signal }) });
  progress?.(total, total, label);
  return field;
}

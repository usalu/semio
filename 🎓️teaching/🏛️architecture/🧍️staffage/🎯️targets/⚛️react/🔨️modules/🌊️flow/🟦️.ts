/** 🌊️ The timing and frame of a thermodynamic flow view. The session runs the solver, and the overlay draws the field.
 *
 * Conditions. Besides the environment a reader sets the air the flow is solved in ({@link FlowSettings}: turbulence, the wind profile, the life of a parcel, the seed of the random walk) and how its marks are generalised (`FlowMarkDetail`); every one of them has a default ({@link FLOW_DEFAULTS}, {@link MARK_DEFAULTS}) and only what differs from it is kept, written to the address or sent to the solver.
 *
 * Time. A pose has no timeline of its own: its flow is shown developed for the life of a parcel ({@link FLOW_DEVELOP_S} seconds unless the reader chose another) and then simply runs on while its clock plays (the solver time only moves forward, so a wrap or a seek of the clock never restarts the field). A looping clip is periodic with its duration: its flow is developed for whole loops and a clock time maps to the earliest instant of the same loop phase that is not before the last one shown. Any other clip starts with still air at its first frame, exactly as its devices do.
 *
 * @see ../../../../🔨️modules/💨️transport/🌊️flow/🟦️.ts — the field, the streams and the tracers
 * @see ../../../../🔨️modules/🎨️depiction/🌊️flow-view/🟦️.ts — the paint shared with paper
 */
import { cycleOf, developedTimeS, flowDomainOf, flowLoopS, project } from "@teaching/staffage";
import type { Asset, AxonometricCamera, EvaluatedState, EvaluationQuery, Vec3, View, Viewpoint } from "@teaching/staffage";
import type { SceneFrame } from "../🧮️pipeline/🟦️.ts";
import { FLOW_DEVELOP_S } from "./🎚️settings/🟦️.ts";

export { ALL_FLOW_LAYERS, FLOW_DEFAULTS, FLOW_DEVELOP_S, FLOW_QUANTITIES, MARK_DEFAULTS, MARK_QUANTITIES, SHOWN_FLOW_LAYERS, flowConditionsOf, flowLayersCode, flowLayersFrom, type FlowSettings, type MarkKey } from "./🎚️settings/🟦️.ts";

/** 🔁️ Seconds the clock of a pose runs before it wraps; the flow itself does not wrap. */
export const FLOW_POSE_LOOP_S = 60;

/** 🔢️ Requests for a refreshed field are quantised to this many per second of clock time. */
export const FLOW_REFRESH_HZ = 8;

/** ❓️ Whether a view shows air flow at all: only the thermal view of an asset that emits or moves air. */
export const flowsIn = (asset: Asset, view: View): boolean => view === "thermal" && asset.thermal.emitters.length > 0;

/** 🧭️ The eight directions a bearing is worded with, in steps of 45° from ahead (0°) over the asset's left (90°) and behind it (180°) to its right (270°). */
export const WIND_SECTORS = ["ahead", "aheadLeft", "left", "behindLeft", "behind", "behindRight", "right", "aheadRight"] as const;

/** 🗣️ The sector of {@link WIND_SECTORS} a bearing lies in. */
export const windSector = (bearingDeg: number): (typeof WIND_SECTORS)[number] => WIND_SECTORS[Math.round(((((bearingDeg % 360) + 360) % 360) / 45)) % 8]!;

/** 🔁️ The period of the flow of a query: the library's `flowLoopS` (the duration of a looping clip), else 0 (not periodic). */
export function flowPeriodS(asset: Asset, query: EvaluationQuery): number {
  return flowLoopS({ asset, query }) ?? 0;
}

/** 🕰️ The time on the transport timeline that a clock time shows, given the last time shown (`null` at the start): see the module text. */
export function flowTimeS(query: EvaluationQuery, periodS: number, clockS: number, elapsedS: number, lastS: number | null, developS = FLOW_DEVELOP_S): number {
  if (query.kind === "pose") return developS + elapsedS;
  if (periodS <= 0) return Math.max(0, clockS);
  const first = developedTimeS(((clockS % periodS) + periodS) % periodS, developS, periodS);
  return lastS === null || first >= lastS ? first : first + Math.ceil((lastS - first) / periodS - 1e-9) * periodS;
}

/** 🚶️ Translation from a developed flow's solved round to the round displayed by the traveling figure. */
export function flowCycleShift(solvedTimeS: number, periodS: number, displayCycle: number, stride: Vec3): Vec3 {
  const rounds = displayCycle - cycleOf(solvedTimeS, periodS, true);
  return { x: rounds * stride.x, y: rounds * stride.y, z: rounds * stride.z };
}

/** 🪟️ The paper window (millimetres about the scene origin, y down) that the flow domain of a state takes in a viewpoint at `mmPerMetre`. */
export function flowFrameOf(state: EvaluatedState, viewpoint: Viewpoint, mmPerMetre: number, camera?: AxonometricCamera): SceneFrame {
  const { min, max } = flowDomainOf(state.bounds, state.asset.dimensions.widthM / 2, state.root.z, state.groundGrade);
  const corners: Vec3[] = [];
  for (const x of [min.x, max.x]) for (const y of [min.y, max.y]) for (const z of [min.z, max.z]) corners.push({ x, y, z });
  const points = corners.map((corner) => project(viewpoint, corner, camera));
  return { minX: Math.min(...points.map((p) => p.x)) * mmPerMetre, minY: -Math.max(...points.map((p) => p.y)) * mmPerMetre, maxX: Math.max(...points.map((p) => p.x)) * mmPerMetre, maxY: -Math.min(...points.map((p) => p.y)) * mmPerMetre };
}

/** ➕️ The smallest window that holds both. */
export const unionFrame = (a: SceneFrame, b: SceneFrame): SceneFrame => ({ minX: Math.min(a.minX, b.minX), minY: Math.min(a.minY, b.minY), maxX: Math.max(a.maxX, b.maxX), maxY: Math.max(a.maxY, b.maxY) });

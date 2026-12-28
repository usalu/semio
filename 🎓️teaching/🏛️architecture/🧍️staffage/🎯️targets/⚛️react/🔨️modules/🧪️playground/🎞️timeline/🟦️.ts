/** 🎞️ The shared timeline of the playgrounds: pure rules that say, for one timeline instant, where every placement is in its clip.
 *
 * A placement plays inside a window of the timeline: it begins at `startS`, lasts `durationS` (`null`: to the end of the timeline) and runs its clip `speed` times as fast, starting at the clip time `offsetS`. Before its window it shows the first frame of its window (the clip at `offsetS`),
 * after it the last; with `loop` off the clip also holds its first and last frame instead of repeating; a `holdS` pauses the placement at one clip time whatever the timeline does. A pose has no time. The three playgrounds read these rules and nothing else, so one instant gives one state in every view.
 *
 * @see ../../💾️persistence/🟦️.ts — {@link Track}, the values these rules read
 * @see ../../📍️placed/🟦️.tsx — the 2D figure that draws a reading
 * @see ../🧊️model/🎞️retime/🟦️.ts — the same rules baked into the animation of the 3D scene
 */
import type { Asset, Clip, EvaluationQuery } from "@teaching/staffage";
import { keyedForwardTravel } from "../../../../../🔨️modules/🎞️animation/🚶️travel/🟦️.ts";
import { effectiveRouteDuration, headingAt, headingAtDistance, positionAt, positionAtDistance, routeLength, routeVertices, type Point, type Route } from "../🚶️movement/🟦️.ts";
import type { Placement, Selection, Track } from "../../💾️persistence/🟦️.ts";

/** 🎬️ Where a placement is relative to its window. */
export type TrackPhase = "static" | "waiting" | "running" | "finished" | "held";

/** 📖️ One reading of a placement: the clip time that is drawn (`clipTimeS`, not wrapped, so analytic views keep their absolute time), the same inside one cycle (`cycleS`), and where the placement is. */
export type TrackReading = { readonly clipTimeS: number; readonly cycleS: number; readonly phase: TrackPhase };

/** 🧾️ What a reading needs of a placement. */
export type TrackInput = Track & { readonly offsetS: number; readonly xM?: number; readonly zM?: number; readonly path?: Placement["path"]; readonly autoTiming?: boolean; readonly speedMS?: number; readonly phases?: Placement["phases"]; readonly dwells?: Placement["dwells"]; readonly facing?: Placement["facing"]; readonly holdRouteS?: number };

/** 🎯️ The clip a selection plays: the chosen clip, the asset's default clip when nothing is chosen, nothing for a pose; also nothing for a clip the asset (in its current revision) no longer has. */
export function clipOf(asset: Asset, pick: Selection | null): Clip | undefined {
  if (pick?.kind === "pose") return undefined;
  const wanted = pick?.kind === "clip" ? pick.clip : asset.presentation.defaultClip;
  return asset.clips.find((clip) => clip.id === wanted);
}

/** ❓️ Whether a selection names a pose or clip the asset no longer has. */
export const isMissing = (asset: Asset, pick: Selection | null): boolean => (pick?.kind === "pose" ? !asset.poses.some((pose) => pose.id === pick.pose) : pick?.kind === "clip" && !asset.clips.some((clip) => clip.id === pick.clip));

/** 🎞️ The selection that is really played: the given one, else (a pose or clip that is gone) the default. */
export const playable = (asset: Asset, pick: Selection | null): Selection | null => (isMissing(asset, pick) ? null : pick);

/** ⏱️ The duration of the clip a selection plays in seconds; 0 for a pose. */
export const clipDurationS = (asset: Asset, pick: Selection | null): number => clipOf(asset, playable(asset, pick))?.durationS ?? 0;

/** 📏️ The seconds of the timeline one pass of the clip takes in a window (the clip's duration over the speed), 0 for a pose. */
export const passS = (durationS: number, track: Pick<Track, "speed">): number => (durationS <= 0 ? 0 : durationS / track.speed);

/** 🪟️ Where the window of a placement ends on the timeline (`timelineS` when it runs to the end). */
export const windowEndS = (track: Pick<Track, "startS" | "durationS">, timelineS: number): number => (track.durationS === null ? Math.max(timelineS, track.startS) : track.startS + track.durationS);

/** 📐️ The length of the timeline: the reader's value, else the longest window (one pass of the clip for a window that runs to the end), at least one second. */
export function timelineLengthS(placements: readonly (Track & { readonly clipS: number })[], chosen: number | null): number {
  if (chosen !== null) return Math.max(chosen, 1);
  return Math.max(1, ...placements.map((placement) => placement.startS + (placement.durationS ?? passS(placement.clipS, placement))));
}

const wrap = (value: number, period: number): number => (value >= 0 && value < period ? value : ((value % period) + period) % period);

/** 📖️ Reads a placement at the timeline instant `timeS`; `clipS` is the duration of its clip (0 for a pose). */
export function readTrack(input: TrackInput, clipS: number, timeS: number, timelineS: number): TrackReading {
  if (clipS <= 0) return { clipTimeS: 0, cycleS: 0, phase: "static" };
  if (input.holdS !== null) {
    const held = input.loop ? input.holdS : Math.min(input.holdS, clipS);
    return { clipTimeS: held, cycleS: wrap(held, clipS), phase: "held" };
  }
  const end = windowEndS(input, timelineS);
  const phase: TrackPhase = timeS < input.startS ? "waiting" : timeS > end ? "finished" : "running";
  const local = (Math.min(Math.max(timeS, input.startS), end) - input.startS) * input.speed;
  const raw = input.offsetS + local;
  const clipTimeS = input.loop ? Math.max(0, raw) : Math.min(Math.max(raw, 0), clipS);
  return { clipTimeS, cycleS: input.loop ? wrap(clipTimeS, clipS) : clipTimeS, phase };
}

/** 🧮️ The reading of a placement of an asset at a timeline instant. */
export const readPlacement = (asset: Asset, placement: Placement, timeS: number, timelineS: number): TrackReading => readTrack(placement, clipDurationS(asset, placement.pick), timeS, timelineS);

/** ⏸️ The track of a placement paused where it is now (`holdS` = its clip time), or playing again. */
export function paused(reading: TrackReading, pause: boolean): Pick<Track, "holdS"> {
  return { holdS: pause ? reading.cycleS : null };
}

/** 🎯️ The state a placement rests in, the query its model and its flow are solved for: its pose, its clip (its first instant), else the asset's default pose. */
export function restQuery(asset: Asset, pick: Placement["pick"]): EvaluationQuery {
  const chosen = playable(asset, pick);
  if (chosen?.kind === "pose") return { kind: "pose", pose: chosen.pose };
  const clip = clipOf(asset, chosen);
  return clip === undefined ? { kind: "pose", pose: asset.presentation.defaultPose } : { kind: "clip", clip: clip.id, timeS: 0 };
}

/** 📏️ Mean horizontal speed explicitly authored by a clip, or undefined when it does not establish travel. */
export function authoredSpeedMS(asset: Asset, clip: Clip): number | undefined {
  if (!Number.isFinite(clip.durationS) || clip.durationS <= 0) return undefined;
  let speed: number | undefined;
  if (clip.inPlaceVelocity !== undefined) speed = Math.hypot(clip.inPlaceVelocity.forwardMS, clip.inPlaceVelocity.leftMS);
  else if (clip.advanceM !== undefined) speed = Math.abs(clip.advanceM / clip.durationS);
  else {
    const travel = keyedForwardTravel(asset, clip);
    if (travel !== null) speed = Math.abs(travel.signedDistanceM) / clip.durationS;
  }
  return speed !== undefined && Number.isFinite(speed) && speed > 0 ? speed : undefined;
}

/** 🏃️ Authored mean clip speed, or the neutral path default when travel is unknown. */
export function naturalSpeedMS(asset: Asset, clip: Clip | undefined): number {
  return (clip === undefined ? undefined : authoredSpeedMS(asset, clip)) ?? 1.4;
}

/** 🎯️ The explicitly selected clip, else the authored moving cycle or fastest authored traversal, else a named motion. */
export function locomotionClip(asset: Asset, preferred: Selection | null = null): Clip | undefined {
  if (preferred?.kind === "pose" && !isMissing(asset, preferred)) return undefined;
  const selected = preferred?.kind === "clip" ? clipOf(asset, preferred) : undefined;
  if (selected !== undefined) return selected;
  const moving = asset.clips.flatMap((clip) => { const speed = authoredSpeedMS(asset, clip); return speed === undefined ? [] : [{ clip, speed }]; });
  moving.sort((a, b) => Number(b.clip.loop) - Number(a.clip.loop) || b.speed - a.speed);
  return moving[0]?.clip ?? asset.clips.find((clip) => /walk|run|rid|cycl|fahr|geh|lauf/iu.test(`${clip.id} ${clip.title.en} ${clip.title.de}`));
}

type TravelProfile = { readonly durationS: number; readonly distanceM: number; readonly nonuniform: boolean; readonly at: (timeS: number) => number };
type RouteClipWindow = { readonly facing: "forward" | "backward"; readonly at: number; readonly pick: Selection | null; readonly startS: number; readonly endS: number; readonly speed: number; readonly offsetS: number; readonly timing: "authored" | "constant" | "fallback" | "dwell" };
type TravelWindow = RouteClipWindow & { readonly startM: number; readonly endM: number } & ({ readonly profile: TravelProfile; readonly clip: Clip } | { readonly profile: null; readonly clip: Clip | undefined });
type TravelPlan = { readonly durationS: number; readonly windows: readonly TravelWindow[] };
const profiles = new WeakMap<Asset, WeakMap<Clip, TravelProfile | null>>();

function travelProfile(asset: Asset, clip: Clip): TravelProfile | null {
  let cached = profiles.get(asset);
  if (cached === undefined) { cached = new WeakMap(); profiles.set(asset, cached); }
  if (cached.has(clip)) return cached.get(clip) ?? null;
  const speed = authoredSpeedMS(asset, clip);
  if (speed === undefined) { cached.set(clip, null); return null; }
  const durationS = clip.durationS;
  const distanceM = speed * durationS;
  if (clip.inPlaceVelocity !== undefined || clip.advanceM !== undefined) {
    const profile = { durationS, distanceM, nonuniform: false, at: (timeS: number) => speed * Math.max(0, Math.min(durationS, timeS)) };
    cached.set(clip, profile); return profile;
  }
  const travel = keyedForwardTravel(asset, clip);
  if (travel === null) { cached.set(clip, null); return null; }
  const keys = clip.keys;
  const times = keys.map((key) => key.t);
  const direction = Math.sign(travel.signedDistanceM);
  const at = (timeS: number): number => direction * travel.at(timeS);
  for (let i = 1; i < keys.length; i++) {
    const start = times[i - 1]!, end = times[i]!, from = at(start), to = at(end);
    if (!Number.isFinite(from) || !Number.isFinite(to) || to < from - 1e-8) { cached.set(clip, null); return null; }
    if (keys[i - 1]!.ease === "smooth") {
      const d = at(start + (end - start) / 3) - from, e = at(start + (end - start) * 2 / 3) - from, f = to - from;
      const a = 4.5 * (f - 3 * e + 3 * d), b = 4.5 * (e - 2 * d) - a, c = f - a - b;
      const vertex = Math.abs(a) < 1e-12 ? -1 : -b / (3 * a);
      if (Math.min(c, 3 * a + 2 * b + c, vertex > 0 && vertex < 1 ? 3 * a * vertex * vertex + 2 * b * vertex + c : Infinity) < -1e-8) { cached.set(clip, null); return null; }
    }
  }
  const profile = { durationS, distanceM, nonuniform: true, at };
  cached.set(clip, profile); return profile;
}

/** 🧭️ The supported signed forward-axis direction of an authored motion. */
export function motionDirection(asset: Asset, clip: Clip | undefined): "forward" | "backward" | "unknown" {
  if (clip === undefined) return "unknown";
  let signed: number | undefined;
  if (clip.inPlaceVelocity !== undefined) {
    if (!Number.isFinite(clip.inPlaceVelocity.leftMS) || Math.abs(clip.inPlaceVelocity.leftMS) > 1e-8) return "unknown";
    signed = clip.inPlaceVelocity.forwardMS;
    if (clip.advanceM !== undefined && Math.sign(clip.advanceM) !== Math.sign(signed)) return "unknown";
  } else if (clip.advanceM !== undefined) signed = clip.advanceM;
  else {
    if (travelProfile(asset, clip) === null) return "unknown";
    signed = keyedForwardTravel(asset, clip)?.signedDistanceM;
  }
  if (signed === undefined || !Number.isFinite(signed) || Math.abs(signed) < 1e-8) return "unknown";
  return signed < 0 ? "backward" : "forward";
}

/** 🎯️ Whether signed authored motion agrees with the chosen facing. */
export function motionCompatibility(asset: Asset, clip: Clip | undefined, facing: "forward" | "backward"): "matched" | "opposite" | "unknown" {
  const direction = motionDirection(asset, clip);
  return direction === "unknown" ? "unknown" : direction === facing ? "matched" : "opposite";
}

const progressAt = (profile: TravelProfile, timeS: number, loop: boolean): number => {
  const time = Math.max(0, timeS);
  if (!loop) return profile.at(Math.min(time, profile.durationS));
  const cycles = Math.floor(time / profile.durationS);
  return cycles * profile.distanceM + profile.at(time - cycles * profile.durationS);
};

function phaseStarts(asset: Asset, input: TrackInput, selection: Selection | null): readonly { readonly at: number; readonly pick: Selection | null; readonly facing: "forward" | "backward" }[] {
  const phases = [...(input.phases ?? [])].filter((phase) => phase.at > 0 && phase.at < 1 && asset.clips.some((clip) => clip.id === phase.clip)).sort((a, b) => a.at - b.at).filter((phase, index, all) => all[index + 1]?.at !== phase.at);
  const facingOf = (pick: Selection | null, setting: Placement["facing"]): "forward" | "backward" => {
    if (setting === "forward" || setting === "backward") return setting;
    return motionDirection(asset, clipOf(asset, playable(asset, pick))) === "backward" ? "backward" : "forward";
  };
  return [{ at: 0, pick: selection, facing: facingOf(selection, input.facing) }, ...phases.map((phase) => { const pick = { kind: "clip" as const, clip: phase.clip }; return { at: phase.at, pick, facing: facingOf(pick, phase.facing ?? input.facing) }; })];
}

function authoredPhaseEnd(profile: TravelProfile, offsetS: number, distanceM: number, loop: boolean): number | null {
  const target = progressAt(profile, offsetS, loop) + distanceM;
  if (!loop && target >= profile.distanceM - 1e-8) return target <= profile.distanceM + 1e-8 ? profile.durationS : null;
  let low = offsetS, high = loop ? profile.durationS * (Math.ceil(target / profile.distanceM) + 1) : profile.durationS;
  for (let i = 0; i < 50; i++) {
    const mid = (low + high) / 2;
    if (progressAt(profile, mid, loop) < target) low = mid;
    else high = mid;
  }
  return high;
}

function buildTravelPlan(asset: Asset, input: TrackInput, selection: Selection | null): TravelPlan | null {
  if (!input.autoTiming || input.xM === undefined || input.zM === undefined || !input.path?.length) return null;
  const total = routeLength(input as Route), speedMS = input.speedMS ?? 1.4;
  if (!(total > 0) || !(speedMS > 0) || !(input.speed > 0)) return null;
  const starts = phaseStarts(asset, input, selection);
  const windows: TravelWindow[] = [];
  let startS = input.startS;
  for (const [index, item] of starts.entries()) {
    const clip = clipOf(asset, playable(asset, item.pick));
    const compatible = motionCompatibility(asset, clip, item.facing) === "matched";
    const profile = clip === undefined || !compatible ? null : travelProfile(asset, clip);
    const startM = item.at * total, endM = (starts[index + 1]?.at ?? 1) * total;
    const offsetS = index === 0 ? input.offsetS : 0;
    const speed = input.speed * (compatible ? speedMS / naturalSpeedMS(asset, clip) : 1);
    if (clip !== undefined && profile?.nonuniform) {
      const startClipS = input.loop ? wrap(offsetS, profile.durationS) : Math.max(0, offsetS);
      const endClipS = authoredPhaseEnd(profile, startClipS, endM - startM, input.loop);
      if (endClipS !== null) {
        const endS = startS + (endClipS - startClipS) / speed;
        windows.push({ ...item, clip, startS, endS, speed, startM, endM, offsetS: startClipS, profile, timing: "authored" });
        startS = endS;
        continue;
      }
    }
    const endS = startS + (endM - startM) / (input.speed * speedMS);
    windows.push({ ...item, clip, startS, endS, speed, startM, endM, offsetS, profile: null, timing: profile !== null && !profile.nonuniform ? "constant" : "fallback" });
    startS = endS;
  }
  return windows.some((window) => window.timing === "authored") ? { durationS: startS - input.startS, windows } : null;
}

const plans = new WeakMap<Asset, WeakMap<TrackInput, Map<string, TravelPlan | null>>>();
function travelPlan(asset: Asset, input: TrackInput, selection: Selection | null): TravelPlan | null {
  let byInput = plans.get(asset);
  if (byInput === undefined) { byInput = new WeakMap(); plans.set(asset, byInput); }
  let bySelection = byInput.get(input);
  if (bySelection === undefined) { bySelection = new Map(); byInput.set(input, bySelection); }
  const key = selection === null ? "" : selection.kind === "clip" ? `c:${selection.clip}` : `p:${selection.pose}`;
  if (!bySelection.has(key)) bySelection.set(key, buildTravelPlan(asset, input, selection));
  return bySelection.get(key) ?? null;
}

type DwellWindow = { readonly at: number; readonly clip: Clip; readonly startS: number; readonly endS: number; readonly baseS: number };
type DwellSchedule = { readonly base: Placement; readonly windows: readonly DwellWindow[]; readonly addedS: number };
const dwellSchedules = new WeakMap<Asset, WeakMap<Placement, Map<number, DwellSchedule>>>();
function dwellSchedule(asset: Asset, placement: Placement, timelineS: number): DwellSchedule {
  let byPlacement = dwellSchedules.get(asset);
  if (byPlacement === undefined) { byPlacement = new WeakMap(); dwellSchedules.set(asset, byPlacement); }
  let byTime = byPlacement.get(placement);
  if (byTime === undefined) { byTime = new Map(); byPlacement.set(placement, byTime); }
  const cached = byTime.get(timelineS);
  if (cached !== undefined) return cached;
  const length = routeLength(placement);
  const base = { ...placement, dwells: undefined, holdS: null, holdRouteS: undefined, ...(length === 0 ? { durationS: 0, autoTiming: false } : {}) };
  const baseDuration = routeDuration(asset, base, timelineS);
  let addedS = 0;
  const windows: DwellWindow[] = [];
  const ordered = [...(placement.dwells ?? [])].sort((a, b) => a.at - b.at);
  for (const dwell of ordered) {
    const clip = asset.clips.find((item) => item.id === dwell.clip);
    if (clip === undefined) continue;
    const duration = dwell.durationS ?? clip.durationS;
    if (!(duration > 0) || !Number.isFinite(duration)) continue;
    const target = Math.max(0, Math.min(1, dwell.at)) * length;
    let low = base.startS, high = base.startS + baseDuration;
    if (target > 0) for (let n = 0; n < 48; n++) { const mid = (low + high) / 2; if (routePlayback(asset, base, mid, timelineS).distanceM < target - 1e-9) low = mid; else high = mid; }
    else high = base.startS;
    const startS = high + addedS;
    windows.push({ at: dwell.at, clip, startS, endS: startS + duration, baseS: high });
    addedS += duration;
  }
  const schedule = { base, windows, addedS };
  byTime.set(timelineS, schedule);
  return schedule;
}
function dwellClock(schedule: DwellSchedule, timeS: number): { readonly baseS: number; readonly dwell?: DwellWindow } {
  let removed = 0;
  for (const dwell of schedule.windows) {
    if (timeS < dwell.startS) break;
    if (timeS < dwell.endS) return { baseS: dwell.baseS, dwell };
    removed += dwell.endS - dwell.startS;
  }
  return { baseS: timeS - removed };
}
function beforeDwells(schedule: DwellSchedule, timeS: number): number {
  return timeS + schedule.windows.reduce((sum, dwell) => sum + (dwell.baseS < timeS - 1e-9 ? dwell.endS - dwell.startS : 0), 0);
}
function afterDwells(schedule: DwellSchedule, timeS: number): number {
  return timeS + schedule.windows.reduce((sum, dwell) => sum + (dwell.baseS <= timeS + 1e-9 ? dwell.endS - dwell.startS : 0), 0);
}

/** ⏳️ The route's authored duration, or its existing linear duration when no safe profile is available. */
export function routeDuration(asset: Asset | undefined, placement: Placement, timelineS: number): number {
  if (asset !== undefined && (placement.dwells?.length ?? 0) > 0) { const schedule = dwellSchedule(asset, placement, timelineS); return routeDuration(asset, schedule.base, timelineS) + schedule.addedS; }
  return (asset === undefined ? null : travelPlan(asset, placement, placement.pick))?.durationS ?? effectiveRouteDuration(placement, timelineS);
}

/** 🚶️ The route's ordered clip windows in timeline time. */
function buildRouteClips(asset: Asset, input: TrackInput, selection: Selection | null, timelineS: number): readonly RouteClipWindow[] {
  if ((input.dwells?.length ?? 0) > 0 && input.xM !== undefined && input.zM !== undefined) {
    const schedule = dwellSchedule(asset, input as Placement, timelineS);
    const baseWindows = routeClips(asset, schedule.base, selection, timelineS);
    const windows: RouteClipWindow[] = [];
    for (const base of baseWindows) {
      let from = base.startS;
      for (const dwell of schedule.windows.filter((item) => item.baseS >= base.startS && item.baseS < base.endS)) {
        if (dwell.baseS > from) windows.push({ ...base, startS: afterDwells(schedule, from), endS: dwell.startS, offsetS: base.offsetS + (from - base.startS) * base.speed });
        from = dwell.baseS;
      }
      if (base.endS > from) windows.push({ ...base, startS: afterDwells(schedule, from), endS: beforeDwells(schedule, base.endS), offsetS: base.offsetS + (from - base.startS) * base.speed });
    }
    for (const dwell of schedule.windows) {
      const incoming = [...baseWindows].reverse().find((window) => window.startS < dwell.baseS - 1e-8) ?? baseWindows[0];
      windows.push({ at: dwell.at, pick: { kind: "clip", clip: dwell.clip.id }, facing: incoming?.facing ?? (input.facing === "backward" ? "backward" : "forward"), startS: dwell.startS, endS: dwell.endS, speed: 1, offsetS: 0, timing: "dwell" });
    }
    return windows.sort((a, b) => a.startS - b.startS);
  }
  const plan = travelPlan(asset, input, selection);
  if (plan !== null) return plan.windows;
  const moving = input.xM !== undefined && input.zM !== undefined && (input.path?.length ?? 0) > 0;
  const duration = moving ? effectiveRouteDuration(input as Route, timelineS) : windowEndS(input, timelineS) - input.startS;
  const starts = moving ? phaseStarts(asset, input, selection) : [{ at: 0, pick: selection, facing: input.facing === "backward" ? "backward" as const : "forward" as const }];
  return starts.map((phase, index) => {
    const clip = clipOf(asset, playable(asset, phase.pick));
    const natural = naturalSpeedMS(asset, clip);
    const compatible = motionCompatibility(asset, clip, phase.facing) === "matched";
    const speed = input.speed * (moving && input.autoTiming === true && compatible && natural > 0 ? (input.speedMS ?? 1.4) / natural : 1);
    const profile = moving && input.autoTiming === true && compatible && clip !== undefined ? travelProfile(asset, clip) : null;
    const timing = moving && input.autoTiming === true && (profile === null || profile.nonuniform) ? "fallback" : "constant";
    return { at: phase.at, pick: phase.pick, facing: phase.facing, startS: input.startS + duration * phase.at, endS: input.startS + duration * (starts[index + 1]?.at ?? 1), speed, offsetS: index === 0 ? input.offsetS : 0, timing };
  });
}

const routeWindows = new WeakMap<Asset, WeakMap<TrackInput, Map<string, readonly RouteClipWindow[]>>>();
/** 🪟️ Cached immutable action and travel windows for the selected route. */
export function routeClips(asset: Asset, input: TrackInput, selection: Selection | null, timelineS: number): readonly RouteClipWindow[] {
  let inputs = routeWindows.get(asset);
  if (inputs === undefined) { inputs = new WeakMap(); routeWindows.set(asset, inputs); }
  let entries = inputs.get(input);
  if (entries === undefined) { entries = new Map(); inputs.set(input, entries); }
  const key = `${timelineS}:${selection === null ? "" : selection.kind === "clip" ? `c:${selection.clip}` : `p:${selection.pose}`}`;
  let windows = entries.get(key);
  if (windows === undefined) { windows = buildRouteClips(asset, input, selection, timelineS); entries.set(key, windows); }
  return windows;
}

/** 🎯️ The clip and local track reading of the route at a timeline instant. */
export function routeQuery(asset: Asset, input: TrackInput, selection: Selection | null, timeS: number, timelineS: number): EvaluationQuery {
  if ((input.dwells?.length ?? 0) > 0 && input.xM !== undefined && input.zM !== undefined) return routePlayback(asset, input as Placement, timeS, timelineS).query;
  const windows = routeClips(asset, input, selection, timelineS);
  const activeTime = input.holdS !== null && input.holdRouteS !== undefined ? input.holdRouteS : timeS;
  const window = input.holdS === null || input.holdRouteS !== undefined ? [...windows].reverse().find((item) => activeTime >= item.startS) ?? windows[0]! : windows[0]!;
  const pick = playable(asset, window.pick);
  const clip = clipOf(asset, pick);
  if (clip === undefined) return restQuery(asset, pick);
  const reading = readTrack({ ...input, startS: window.startS, durationS: window.endS - window.startS, speed: window.speed, offsetS: window.offsetS }, clip.durationS, timeS, timelineS);
  return { kind: "clip", clip: clip.id, timeS: input.loop && !clip.loop ? reading.cycleS : reading.clipTimeS };
}

/** 📍️ One route instant, including the same clip query used to draw or export the actor. */
function unorientedRoutePlayback(asset: Asset, placement: Placement, timeS: number, timelineS: number): { readonly position: Point; readonly heading: number; readonly distanceM: number; readonly durationS: number; readonly query: EvaluationQuery; readonly mode: "authored" | "linear" } {
  if ((placement.dwells?.length ?? 0) > 0) {
    const schedule = dwellSchedule(asset, placement, timelineS);
    const activeTime = placement.holdS !== null && placement.holdRouteS !== undefined ? placement.holdRouteS : timeS;
    const clock = dwellClock(schedule, activeTime);
    const base = clock.dwell === undefined && placement.holdS !== null ? { ...schedule.base, holdS: placement.holdS, holdRouteS: clock.baseS } : schedule.base;
    const reading = unorientedRoutePlayback(asset, base, clock.baseS, timelineS);
    const query = clock.dwell === undefined ? reading.query : { kind: "clip" as const, clip: clock.dwell.clip.id, timeS: Math.max(0, Math.min(clock.dwell.clip.durationS, placement.holdS ?? (activeTime - clock.dwell.startS))) };
    return { ...reading, durationS: reading.durationS + schedule.addedS, query, mode: "authored" };
  }
  const plan = travelPlan(asset, placement, placement.pick);
  if (plan === null) {
    const durationS = effectiveRouteDuration(placement, timelineS);
    const fraction = durationS <= 0 ? 0 : Math.max(0, Math.min(1, (timeS - placement.startS) / durationS));
    return { position: positionAt(placement, timeS, timelineS), heading: headingAt(placement, timeS, timelineS), distanceM: routeLength(placement) * fraction, durationS, query: routeQuery(asset, placement, placement.pick, timeS, timelineS), mode: "linear" };
  }
  const activeTime = placement.holdS !== null && placement.holdRouteS !== undefined ? placement.holdRouteS : timeS;
  const window = placement.holdS === null || placement.holdRouteS !== undefined ? [...plan.windows].reverse().find((item) => activeTime >= item.startS) ?? plan.windows[0]! : plan.windows[0]!;
  const local = Math.max(0, Math.min(window.endS - window.startS, activeTime - window.startS));
  const runningTime = window.offsetS + local * window.speed;
  const span = window.endM - window.startM;
  let travelled = Math.max(0, Math.min(span, local * placement.speed * (placement.speedMS ?? 1.4)));
  if (window.profile !== null) {
    const clipTime = placement.holdS === null ? runningTime : placement.loop && !window.clip.loop && placement.holdRouteS !== undefined ? Math.floor(runningTime / window.profile.durationS) * window.profile.durationS + wrap(placement.holdS, window.profile.durationS) : placement.holdS;
    travelled = Math.max(0, Math.min(span, progressAt(window.profile, clipTime, placement.loop) - progressAt(window.profile, window.offsetS, placement.loop)));
  }
  const distance = window.startM + travelled;
  return { position: positionAtDistance(placement, distance), heading: headingAtDistance(placement, distance), distanceM: distance, durationS: plan.durationS, query: routeQuery(asset, placement, placement.pick, timeS, timelineS), mode: "authored" };
}

/** ↩️ Samples ordered route travel with explicit actor facing. */
export function routePlayback(asset: Asset, placement: Placement, timeS: number, timelineS: number): ReturnType<typeof unorientedRoutePlayback> {
  const reading = unorientedRoutePlayback(asset, placement, timeS, timelineS);
  const windows = routeClips(asset, placement, placement.pick, timelineS);
  if (!windows.some((window) => window.facing === "backward")) return reading;
  const active = placement.holdS !== null && placement.holdRouteS !== undefined ? placement.holdRouteS : timeS;
  let window = windows[0];
  for (let index = windows.length - 1; index >= 0; index--) if (active >= windows[index]!.startS) { window = windows[index]; break; }
  return { ...reading, heading: reading.heading + ((window?.facing ?? placement.facing) === "backward" ? 180 : 0) };
}

/** ⏯️ Pauses at the active phase and clip instant, or resumes both. */
export function placementPlaybackPatch(asset: Asset | undefined, placement: Placement, timeS: number, timelineS: number): Pick<Placement, "holdS" | "holdRouteS"> & Partial<Pick<Placement, "startS">> {
  if (placement.holdS !== null) {
    if (asset !== undefined && placement.holdRouteS !== undefined && (placement.dwells?.length ?? 0) > 0) {
      const clock = dwellClock(dwellSchedule(asset, placement, timelineS), placement.holdRouteS);
      if (clock.dwell !== undefined) {
        const elapsed = Math.max(0, placement.holdRouteS - clock.dwell.startS);
        const local = Math.min(Math.abs(placement.holdS - Math.min(elapsed, clock.dwell.clip.durationS)) < 1e-6 ? elapsed : placement.holdS, clock.dwell.endS - clock.dwell.startS);
        return { holdS: null, holdRouteS: undefined, startS: Math.max(0, Math.min(3600, placement.startS + timeS - clock.dwell.startS - local)) };
      }
    }
    return { holdS: null, holdRouteS: undefined };
  }
  if (asset === undefined) return { holdS: 0, holdRouteS: undefined };
  const reading = routePlayback(asset, placement, timeS, timelineS);
  return { holdS: reading.query.kind === "clip" ? reading.query.timeS : 0, holdRouteS: reading.mode === "authored" || (placement.phases?.length ?? 0) > 0 ? Math.max(0, Math.min(3600, timeS)) : undefined };
}

/** 🧭️ Timeline keys for baking an authored route, including phase, clip and path boundaries. */
function baseRoutePlaybackTimes(asset: Asset, placement: Placement, timelineS: number): readonly number[] {
  if ((placement.dwells?.length ?? 0) > 0) {
    if (placement.holdS !== null) return [0, timelineS];
    const schedule = dwellSchedule(asset, placement, timelineS);
    const times = [...routePlaybackTimes(asset, schedule.base, timelineS), schedule.base.startS, schedule.base.startS + routeDuration(asset, schedule.base, timelineS)].map((time) => afterDwells(schedule, time));
    for (const vertex of routeVertices(schedule.base)) {
      if (vertex.distance <= 0 || vertex.distance >= routeLength(schedule.base)) continue;
      let low = schedule.base.startS, high = low + routeDuration(asset, schedule.base, timelineS);
      for (let n = 0; n < 48; n++) { const mid = (low + high) / 2; if (routePlayback(asset, schedule.base, mid, timelineS).distanceM < vertex.distance) low = mid; else high = mid; }
      times.push(afterDwells(schedule, high));
    }
    for (const dwell of schedule.windows) {
      times.push(dwell.startS, dwell.endS);
      for (const key of dwell.clip.keys) if (key.t > 0 && key.t < dwell.endS - dwell.startS) times.push(dwell.startS + key.t);
    }
    return [...new Set([0, timelineS, ...times.filter((time) => time >= 0 && time <= timelineS)])].sort((a, b) => a - b);
  }
  const plan = travelPlan(asset, placement, placement.pick);
  if (plan === null || placement.holdS !== null) return [0, timelineS];
  const end = Math.min(timelineS, placement.startS + plan.durationS);
  const times = new Set<number>([0, timelineS, Math.max(0, Math.min(timelineS, placement.startS)), Math.max(0, end)]);
  const add = (time: number): void => { if (time > 0 && time < timelineS) times.add(time); };
  for (const window of plan.windows) {
    add(window.startS); add(window.endS);
    if (window.profile === null) continue;
    const rawEnd = window.offsetS + Math.max(0, Math.min(window.endS, timelineS) - window.startS) * window.speed;
    const firstCycle = placement.loop ? Math.floor(window.offsetS / window.profile.durationS) : 0;
    const lastCycle = placement.loop ? Math.floor(rawEnd / window.profile.durationS) : 0;
    if ((lastCycle - firstCycle + 1) * window.clip.keys.length > 32768) throw new RangeError("Route animation requires too many keys");
    for (let cycle = firstCycle; cycle <= lastCycle; cycle++) for (const [index, key] of window.clip.keys.entries()) {
      const time = window.startS + (cycle * window.profile.durationS + key.t - window.offsetS) / window.speed;
      if (time >= window.startS && time <= window.endS) { add(time); if (index > 0 && window.clip.keys[index - 1]!.ease === "step") add(Math.max(window.startS, time - Math.max(1e-5, time * 2 ** -20))); }
    }
  }
  for (const vertex of routeVertices(placement)) {
    if (vertex.distance <= 0 || vertex.distance >= routeLength(placement)) continue;
    let low = placement.startS, high = placement.startS + plan.durationS;
    for (let i = 0; i < 40; i++) { const mid = (low + high) / 2; if (routePlayback(asset, placement, mid, timelineS).distanceM < vertex.distance) low = mid; else high = mid; }
    add(high);
  }
  const base = [...times].sort((a, b) => a - b);
  const refine = (a: number, b: number, depth: number): void => {
    if (depth >= 12 || b - a <= 1e-6) return;
    const first = routePlayback(asset, placement, a, timelineS), last = routePlayback(asset, placement, b, timelineS);
    let worst = 0;
    for (const fraction of [0.25, 0.5, 0.75]) {
      const sample = routePlayback(asset, placement, a + (b - a) * fraction, timelineS);
      const x = first.position.xM + (last.position.xM - first.position.xM) * fraction;
      const z = first.position.zM + (last.position.zM - first.position.zM) * fraction;
      worst = Math.max(worst, Math.hypot(sample.position.xM - x, sample.position.zM - z));
    }
    if (worst <= 0.001) return;
    const middle = (a + b) / 2;
    times.add(middle); refine(a, middle, depth + 1); refine(middle, b, depth + 1);
  };
  for (let i = 1; i < base.length; i++) refine(base[i - 1]!, base[i]!, 0);
  const sorted = [...times].sort((a, b) => a - b);
  const distinct: number[] = [];
  for (const time of sorted) {
    if (distinct.length > 0 && Math.fround(time) === Math.fround(distinct[distinct.length - 1]!)) distinct[distinct.length - 1] = time;
    else distinct.push(time);
  }
  return distinct;
}

/** 🧭️ Adds orientation changes and route corners to the baked route keys. */
export function routePlaybackTimes(asset: Asset, placement: Placement, timelineS: number): readonly number[] {
  const base = baseRoutePlaybackTimes(asset, placement, timelineS);
  if (!routeClips(asset, placement, placement.pick, timelineS).some((window) => window.facing === "backward") || placement.holdS !== null) return base;
  const times = new Set(base);
  const add = (time: number): void => { if (time >= 0 && time <= timelineS) times.add(time); };
  const boundary = (time: number): void => { const epsilon = Math.max(1e-5, Math.abs(time) * 2 ** -20); add(time - epsilon); add(time); add(time + epsilon); };
  for (const window of routeClips(asset, placement, placement.pick, timelineS)) { boundary(window.startS); boundary(window.endS); }
  const duration = routeDuration(asset, placement, timelineS);
  for (const vertex of routeVertices(placement)) {
    if (vertex.distance <= 0 || vertex.distance >= routeLength(placement)) continue;
    let low = placement.startS, high = placement.startS + duration;
    for (let i = 0; i < 48; i++) { const mid = (low + high) / 2; if (routePlayback(asset, placement, mid, timelineS).distanceM < vertex.distance) low = mid; else high = mid; }
    boundary(high);
  }
  return [...times].sort((a, b) => a - b).filter((time, index, list) => index === 0 || Math.fround(time) !== Math.fround(list[index - 1]!));
}

/** 📍️ Places another phase in the widest available part of the route. */
export function nextPhaseFraction(phases: NonNullable<Placement["phases"]>): number | null {
  const existing = [0, ...phases.map((phase) => phase.at).filter((at) => at > 0 && at < 1), 1];
  let best: number | null = null, distance = 0;
  for (let i = 1; i < 100; i++) {
    const at = i / 100;
    const nearest = Math.min(...existing.map((value) => Math.abs(at - value)));
    if (nearest > distance + 1e-9) { best = at; distance = nearest; }
  }
  return best;
}

/** 🎚️ Moves a boundary to a free hundredth of the route. */
export function phaseFractionAt(phases: NonNullable<Placement["phases"]>, index: number, value: number): number | null {
  if (!Number.isFinite(value)) return null;
  const at = Math.max(0.01, Math.min(0.99, Math.round(value * 100) / 100));
  return phases.some((phase, i) => i !== index && Math.abs(phase.at - at) < 1e-9) ? null : at;
}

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
import { effectiveRouteDuration, type Route } from "../🚶️movement/🟦️.ts";
import type { Placement, Selection, Track } from "../../💾️persistence/🟦️.ts";

/** 🎬️ Where a placement is relative to its window. */
export type TrackPhase = "static" | "waiting" | "running" | "finished" | "held";

/** 📖️ One reading of a placement: the clip time that is drawn (`clipTimeS`, not wrapped, so analytic views keep their absolute time), the same inside one cycle (`cycleS`), and where the placement is. */
export type TrackReading = { readonly clipTimeS: number; readonly cycleS: number; readonly phase: TrackPhase };

/** 🧾️ What a reading needs of a placement. */
export type TrackInput = Track & { readonly offsetS: number; readonly xM?: number; readonly zM?: number; readonly path?: Placement["path"]; readonly autoTiming?: boolean; readonly speedMS?: number; readonly phases?: Placement["phases"] };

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

/** 🏃️ Authored clip speed, or a typical speed when the clip has no travel metadata. */
export function naturalSpeedMS(asset: Asset, clip: Clip | undefined): number {
  if (clip === undefined) return 1.4;
  const authored = Math.abs(clip.inPlaceVelocity?.forwardMS ?? ((clip.advanceM ?? 0) / clip.durationS));
  if (authored > 0 && Number.isFinite(authored)) return authored;
  const name = `${asset.id} ${clip.id} ${clip.title?.en ?? ""} ${clip.title?.de ?? ""}`;
  return /cycl|bicy|bike|fahr|rad/iu.test(name) ? 5 : /run|lauf/iu.test(name) ? 3 : 1.4;
}

/** 🚶️ The route's ordered clip windows in timeline time. */
export function routeClips(asset: Asset, input: TrackInput, selection: Selection | null, timelineS: number): readonly { readonly pick: Selection | null; readonly startS: number; readonly endS: number; readonly speed: number }[] {
  const moving = input.xM !== undefined && input.zM !== undefined && (input.path?.length ?? 0) > 0;
  const duration = moving ? effectiveRouteDuration(input as Route, timelineS) : windowEndS(input, timelineS) - input.startS;
  const changes = moving ? [...(input.phases ?? [])].filter((phase) => phase.at > 0 && phase.at < 1 && asset.clips.some((clip) => clip.id === phase.clip)).sort((a, b) => a.at - b.at).filter((phase, index, all) => all[index + 1]?.at !== phase.at) : [];
  const starts = [{ at: 0, pick: selection }, ...changes.map((phase) => ({ at: phase.at, pick: { kind: "clip" as const, clip: phase.clip } }))];
  return starts.map((phase, index) => {
    const clip = clipOf(asset, playable(asset, phase.pick));
    const natural = naturalSpeedMS(asset, clip);
    const speed = input.speed * (moving && input.autoTiming === true && natural > 0 ? (input.speedMS ?? 1.4) / natural : 1);
    return { pick: phase.pick, startS: input.startS + duration * phase.at, endS: input.startS + duration * (starts[index + 1]?.at ?? 1), speed };
  });
}

/** 🎯️ The clip and local track reading of the route at a timeline instant. */
export function routeQuery(asset: Asset, input: TrackInput, selection: Selection | null, timeS: number, timelineS: number): EvaluationQuery {
  const windows = routeClips(asset, input, selection, timelineS);
  const window = [...windows].reverse().find((item) => timeS >= item.startS) ?? windows[0]!;
  const pick = playable(asset, window.pick);
  const clip = clipOf(asset, pick);
  if (clip === undefined) return restQuery(asset, pick);
  const reading = readTrack({ ...input, startS: window.startS, durationS: window.endS - window.startS, speed: window.speed, offsetS: window === windows[0] ? input.offsetS : 0 }, clip.durationS, timeS, timelineS);
  return { kind: "clip", clip: clip.id, timeS: reading.clipTimeS };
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

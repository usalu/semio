/** ✂️ Rebase animation tracks to a sampled interval, retaining authored keys and interpolating both boundaries. */
import { evaluateKeys, kindOf, tabulate, trackTimes, type TimedTrack } from "../🎞️keys/🟦️.ts";
import { CancelledError, silentOperation } from "../⏱️operation/🟦️.ts";
import type { Animation, Operation } from "../🧬️schema/🟦️.ts";

/** ⏱️ An interval in seconds and a sampling rate; see {@link ./🧬️schema/🔣️.json}. */
export type ModelExportRange = { readonly startS: number; readonly endS: number; readonly fps: number };

/** ✅️ Rejects invalid intervals, rates and bounded sample counts before work starts. */
export function validateModelExportRange(range: ModelExportRange, durationS: number, trackCount = 0): void {
  const { startS, endS, fps } = range;
  if (!Number.isFinite(startS) || !Number.isFinite(endS) || !Number.isFinite(fps) || fps <= 0 || startS < 0 || endS > durationS || endS - startS < 1e-6 || Math.ceil((endS - startS) * fps) + 1 > 36000 || (Math.ceil((endS - startS) * fps) + 1) * trackCount > 2000000) throw new RangeError("Invalid export range, sampling rate or sample count");
}

function prepare(animation: Animation, range: ModelExportRange): { readonly durationS: number; readonly sampled: readonly number[] } {
  validateModelExportRange(range, animation.durationS, animation.tracks.length);
  const { startS, endS, fps } = range;
  const durationS = endS - startS;
  const frames = Math.floor(durationS * fps);
  return { durationS, sampled: Array.from({ length: frames + 1 }, (_, index) => index / fps).filter((time) => time > 0 && time < durationS) };
}

function trackOf(animation: Animation, track: Animation["tracks"][number], range: ModelExportRange, durationS: number, sampled: readonly number[]): TimedTrack {
  const keyTimes = trackTimes(animation, track);
  const points = [{ time: 0, source: range.startS, priority: 2 }, ...sampled.map((time) => ({ time, source: range.startS + time, priority: 0 })), ...keyTimes.filter((time) => time > range.startS && time < range.endS).map((source) => ({ time: source - range.startS, source, priority: 1 })), { time: durationS, source: range.endS, priority: 2 }].sort((a, b) => a.time - b.time);
  const unique: typeof points = [];
  for (const point of points) {
    const last = unique[unique.length - 1];
    if (last !== undefined && point.time - last.time < 1e-12) { if (point.priority > last.priority) unique[unique.length - 1] = point; }
    else unique.push(point);
  }
  return { target: track.target, interpolation: track.interpolation, ...(range.startS === 0 && range.endS === animation.durationS && track.cycleTranslation !== undefined ? { cycleTranslation: track.cycleTranslation } : {}), times: unique.map((point) => point.time), values: unique.flatMap((point) => evaluateKeys(keyTimes, track.values, { ...kindOf(track), interpolation: track.interpolation }, point.source)) };
}

function finish(animation: Animation, range: ModelExportRange, durationS: number, tracks: readonly TimedTrack[]): Animation {
  return tabulate({ id: animation.id, title: animation.title, durationS, loop: animation.loop && range.startS === 0 && range.endS === animation.durationS, events: animation.events.filter((event) => event.t >= range.startS && event.t <= range.endS).map((event) => ({ ...event, t: event.t - range.startS })) }, tracks);
}

/** ✂️ Samples synchronously, suitable for a worker. */
export function rangeAnimation(animation: Animation, range: ModelExportRange, report: (fraction: number) => void = () => {}): Animation {
  const { durationS, sampled } = prepare(animation, range);
  const tracks = animation.tracks.map((track, index) => { const result = trackOf(animation, track, range, durationS, sampled); report((index + 1) / Math.max(1, animation.tracks.length)); return result; });
  return finish(animation, range, durationS, tracks);
}

/** ⏳️ Samples cooperatively between tracks, reporting progress and stopping on cancellation. */
export async function rangeAnimationAsync(animation: Animation, range: ModelExportRange, operation: Operation = silentOperation): Promise<Animation> {
  const { durationS, sampled } = prepare(animation, range);
  const tracks: TimedTrack[] = [];
  for (const [index, track] of animation.tracks.entries()) {
    if (operation.cancelled()) throw new CancelledError();
    tracks.push(trackOf(animation, track, range, durationS, sampled));
    operation.report((index + 1) / Math.max(1, animation.tracks.length));
    await new Promise<void>((resolve) => setTimeout(resolve, 0));
  }
  if (operation.cancelled()) throw new CancelledError();
  return finish(animation, range, durationS, tracks);
}

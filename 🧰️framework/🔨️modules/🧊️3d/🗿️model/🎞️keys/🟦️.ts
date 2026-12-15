/** 🎞️ Key reduction of animation tracks: the one place that decides which keys a clip carries, so that the model JSON, the FBX and the GLB of a clip hold the same keys.
 *
 * A sampler pushes one value per frame into a {@link keySink} and keeps no frame: the sink holds the key it started from and, for each component, the interval of slopes that still reaches every sample since (a swing filter, constant memory per track). A key is written exactly where the next sample can no longer be reached by one straight line from the previous key within the tolerance, so linear interpolation of the neighbouring keys reproduces every sample within the tolerance, by construction.
 * Vectors and colours are straight lines per component; rotations are spherical lines: the interval is kept on the rotation vector relative to the previous key (slerp is linear there), the tolerance is an angle in radians, `q` and `-q` are the same rotation, and a span of keys never turns by more than {@link MAX_KEY_ARC_RAD}, so a writer that can only interpolate Euler angles never has to add keys of its own. A step track keeps a key where the value leaves the held one by more than the tolerance.
 * Half of the tolerance is reserved for rounding of the writer and of the reader; the other half is spent by the reduction.
 *
 * @see ../🧬️schema/🟦️.ts — `Animation` (the time table) and `Track`
 * @see https://en.wikipedia.org/wiki/Slerp
 */
import type { Animation, Track } from "../🧬️schema/🟦️.ts";
import { qConj, qMul, qNormalize } from "../🧮️math/🟦️.ts";
import * as portable from "../🧮️math/🎯️portable/🟦️.ts";

/** 🎚️ What a track of this kind may miss at a sampled time: metres or unitless for `vector` (translation, scale: per component), radians for `rotation` (the angle between the rotations), linear colour for `colour` (per component). These are the tolerances the clip sampler already used to decide that a track does not move (`1e-9`, and `1e-6` for colours). */
export const KEY_TOLERANCE = { vector: 1e-9, rotation: 1e-9, colour: 1e-6 } as const;

/** 📐️ The largest turn between two neighbouring keys of a rotation track the reduction makes: 15 degrees, below which Euler interpolation follows the spherical one. */
export const MAX_KEY_ARC_RAD = Math.PI / 12;

const RESERVE = 0.5;

/** 🏷️ What a track holds: `vector` (3 numbers), `rotation` (a quaternion `[x, y, z, w]`) or `colour` (3 or 4 numbers). */
export type KeyKind = "vector" | "rotation" | "colour";

/** ⚙️ A key sink: the kind, the interpolation and the tolerance (default {@link KEY_TOLERANCE} of the kind). The width follows the kind (3, 4) except for `colour` (`width` 3 or 4). */
export type KeyOptions = { readonly kind: KeyKind; readonly interpolation?: "linear" | "step"; readonly width?: 3 | 4; readonly tolerance?: number };

/** 🔑️ The keys of a track against absolute times: strictly increasing `times`, `values` of `times.length * width` numbers. */
export type TimedKeys = { readonly times: readonly number[]; readonly values: readonly number[] };

/** 🚰️ A streaming key reduction: push the samples in time order, finish once. */
export type KeySink = {
  push(timeS: number, value: readonly number[]): void;
  finish(): TimedKeys;
};

/** 🧭️ The number of components a kind has. */
export const widthOf = (options: KeyOptions): number => (options.kind === "rotation" ? 4 : options.kind === "colour" ? options.width ?? 4 : 3);

const clamp = (x: number, lo: number, hi: number): number => (x < lo ? lo : x > hi ? hi : x);

/** 🌀️ The rotation vector (axis times angle, angle in [0, π]) that turns the unit quaternion `from` into `to`, the short way; `q` and `-q` give the same vector. */
export function rotationVector(from: readonly number[], to: readonly number[]): [number, number, number] {
  const d = qMul(qConj(from), to);
  const sign = d[3] < 0 ? -1 : 1;
  const s = portable.hypot(d[0], d[1], d[2]);
  if (s === 0) return [0, 0, 0];
  const scale = (2 * portable.atan2(s, d[3] * sign)) / s;
  return [d[0] * sign * scale, d[1] * sign * scale, d[2] * sign * scale];
}

/** 🌀️ The unit quaternion `from` turned by the rotation vector `vector` (the inverse of {@link rotationVector}). */
export function turned(from: readonly number[], vector: readonly number[]): [number, number, number, number] {
  const angle = portable.hypot(vector[0]!, vector[1]!, vector[2]!);
  if (angle === 0) return qNormalize(from);
  const half = angle / 2;
  const k = portable.sin(half) / angle;
  return qNormalize(qMul(from, [vector[0]! * k, vector[1]! * k, vector[2]! * k, portable.cos(half)]));
}

/** 📏️ The angle in radians between two rotations (`q` and `-q` are the same rotation). */
export function rotationAngle(a: readonly number[], b: readonly number[]): number {
  const d = qMul(qConj(a), b);
  return 2 * portable.atan2(portable.hypot(d[0], d[1], d[2]), Math.abs(d[3]));
}

/** 🌐️ Spherical linear interpolation along the short arc, exact for every arc (`t` = 0 is `a`, 1 is `b`); the interpolation a rotation track means. */
export function slerp(a: readonly number[], b: readonly number[], t: number): [number, number, number, number] {
  return turned(a, rotationVector(a, b).map((v) => v * t));
}

/** 🧊️ The swing filter of vectors and colours: a straight line per component. */
function linearSink(width: number, tolerance: number): KeySink {
  const comp = tolerance * RESERVE;
  const times: number[] = [];
  const values: number[] = [];
  const anchor = new Array<number>(width).fill(0);
  const lo = new Array<number>(width).fill(-Infinity);
  const hi = new Array<number>(width).fill(Infinity);
  const last = new Array<number>(width).fill(0);
  let anchorT = 0;
  let lastT = 0;
  let count = 0;
  const open = (t: number, value: readonly number[]): void => {
    anchorT = t;
    for (let c = 0; c < width; c++) {
      anchor[c] = value[c]!;
      lo[c] = -Infinity;
      hi[c] = Infinity;
    }
    count = 0;
  };
  const accept = (t: number, value: readonly number[]): boolean => {
    const dt = t - anchorT;
    for (let c = 0; c < width; c++) if (Math.max(lo[c]!, (value[c]! - anchor[c]! - comp) / dt) > Math.min(hi[c]!, (value[c]! - anchor[c]! + comp) / dt)) return false;
    for (let c = 0; c < width; c++) {
      lo[c] = Math.max(lo[c]!, (value[c]! - anchor[c]! - comp) / dt);
      hi[c] = Math.min(hi[c]!, (value[c]! - anchor[c]! + comp) / dt);
      last[c] = value[c]!;
    }
    lastT = t;
    count++;
    return true;
  };
  const close = (): void => {
    const dt = lastT - anchorT;
    const key = anchor.map((a, c) => a + clamp((last[c]! - a) / dt, lo[c]!, hi[c]!) * dt);
    times.push(lastT);
    values.push(...key);
    open(lastT, key);
  };
  return {
    push(t, value) {
      if (times.length === 0) {
        times.push(t);
        values.push(...Array.from(value));
        open(t, value);
      } else if (!accept(t, value)) {
        close();
        accept(t, value);
      }
    },
    finish() {
      if (count > 0) close();
      return { times, values };
    },
  };
}

/** 🌀️ The swing filter of rotations: the interval of rotation-vector slopes relative to the previous key. */
function rotationSink(tolerance: number): KeySink {
  const comp = (tolerance * RESERVE) / Math.sqrt(3);
  const times: number[] = [];
  const values: number[] = [];
  let anchor: readonly number[] = [0, 0, 0, 1];
  const lo = [-Infinity, -Infinity, -Infinity];
  const hi = [Infinity, Infinity, Infinity];
  let lastR: readonly number[] = [0, 0, 0];
  let anchorT = 0;
  let lastT = 0;
  let count = 0;
  const open = (t: number, q: readonly number[]): void => {
    anchorT = t;
    anchor = q;
    for (let c = 0; c < 3; c++) {
      lo[c] = -Infinity;
      hi[c] = Infinity;
    }
    count = 0;
  };
  const accept = (t: number, q: readonly number[]): boolean => {
    const dt = t - anchorT;
    const r = rotationVector(anchor, q);
    const nlo = [0, 0, 0];
    const nhi = [0, 0, 0];
    for (let c = 0; c < 3; c++) {
      nlo[c] = Math.max(lo[c]!, (r[c]! - comp) / dt);
      nhi[c] = Math.min(hi[c]!, (r[c]! + comp) / dt);
      if (nlo[c]! > nhi[c]!) return false;
    }
    if (count > 0 && portable.hypot(clamp(r[0]! / dt, nlo[0]!, nhi[0]!), clamp(r[1]! / dt, nlo[1]!, nhi[1]!), clamp(r[2]! / dt, nlo[2]!, nhi[2]!)) * dt > MAX_KEY_ARC_RAD) return false;
    for (let c = 0; c < 3; c++) {
      lo[c] = nlo[c]!;
      hi[c] = nhi[c]!;
    }
    lastT = t;
    lastR = r;
    count++;
    return true;
  };
  const close = (): void => {
    const dt = lastT - anchorT;
    const key = turned(anchor, lastR.map((v, c) => clamp(v / dt, lo[c]!, hi[c]!) * dt));
    times.push(lastT);
    values.push(...key);
    open(lastT, key);
  };
  return {
    push(t, value) {
      const q = qNormalize(value);
      if (times.length === 0) {
        times.push(t);
        values.push(...q);
        open(t, q);
      } else if (!accept(t, q)) {
        close();
        accept(t, q);
      }
    },
    finish() {
      if (count > 0) close();
      return { times, values };
    },
  };
}

/** 🪜️ The step reduction: a key where the value leaves the held one by more than the tolerance. */
function stepSink(options: KeyOptions, tolerance: number): KeySink {
  const comp = tolerance * RESERVE;
  const times: number[] = [];
  const values: number[] = [];
  let held: readonly number[] = [];
  return {
    push(t, value) {
      const v = options.kind === "rotation" ? qNormalize(value) : value;
      const moved = times.length === 0 || (options.kind === "rotation" ? rotationAngle(held, v) > comp : v.some((x, c) => Math.abs(x - held[c]!) > comp));
      if (!moved) return;
      times.push(t);
      values.push(...v);
      held = Array.from(v);
    },
    finish: () => ({ times, values }),
  };
}

/** 🚰️ A key sink for the samples of one track. */
export function keySink(options: KeyOptions): KeySink {
  const tolerance = options.tolerance ?? KEY_TOLERANCE[options.kind];
  if (options.interpolation === "step") return stepSink(options, tolerance);
  return options.kind === "rotation" ? rotationSink(tolerance) : linearSink(widthOf(options), tolerance);
}

/** 🗜️ The keys of dense samples (`values` of `times.length * width` numbers) by {@link keySink}; for tests and writers that hold the whole track already. */
export function reduceKeys(times: readonly number[], values: readonly number[], options: KeyOptions): TimedKeys {
  const width = widthOf(options);
  const sink = keySink(options);
  for (let i = 0; i < times.length; i++) sink.push(times[i]!, values.slice(i * width, (i + 1) * width));
  return sink.finish();
}

/** 🎯️ The value of a track at `timeS` from its keys (`times` of the keys, `values` per key): before the first and after the last key the end value, between two keys the straight line (a spherical one for a rotation), the held value for a step track. */
export function evaluateKeys(times: readonly number[], values: readonly number[], options: KeyOptions, timeS: number): number[] {
  const width = widthOf(options);
  const at = (i: number): number[] => values.slice(i * width, (i + 1) * width);
  const n = times.length;
  if (timeS <= times[0]!) return at(0);
  if (timeS >= times[n - 1]!) return at(n - 1);
  let lo = 0;
  let hi = n - 1;
  while (hi - lo > 1) {
    const mid = (lo + hi) >> 1;
    if (times[mid]! <= timeS) lo = mid;
    else hi = mid;
  }
  if (options.interpolation === "step") return at(lo);
  const f = (timeS - times[lo]!) / (times[hi]! - times[lo]!);
  const a = at(lo);
  const b = at(hi);
  return options.kind === "rotation" ? slerp(a, b, f) : a.map((v, c) => v + (b[c]! - v) * f);
}

/** 🕰️ The key times of a track against the time table of its animation. */
export const trackTimes = (animation: Pick<Animation, "times">, track: Pick<Track, "keys">): number[] => track.keys.map((key) => animation.times[key]!);

/** 🧮️ The kind and the width of the values of a track, from its target path. */
export function kindOf(track: Pick<Track, "target">): { readonly kind: KeyKind; readonly width: 3 | 4 } {
  const path = track.target.path;
  return path === "rotation" ? { kind: "rotation", width: 4 } : path === "translation" || path === "scale" ? { kind: "vector", width: 3 } : { kind: "colour", width: path === "baseColor" ? 4 : 3 };
}

/** 🧮️ A track of an animation sampled at `timeS` (the clip time, already wrapped for a loop). */
export function evaluateTrack(animation: Pick<Animation, "times">, track: Track, timeS: number): number[] {
  return evaluateKeys(trackTimes(animation, track), track.values, { ...kindOf(track), interpolation: track.interpolation }, timeS);
}

/** 🏷️ A track before the time table exists: the target, the interpolation, the keys against absolute times. */
export type TimedTrack = Omit<Track, "keys"> & TimedKeys;

/** ⚙️ One track of a clip: its target, the interpolation (default linear), the `baseline` the node or material already has (a track whose every sample equals it within the tolerance is left out unless `keep`) and the tolerance. */
export type TrackSpec = { readonly target: Track["target"]; readonly interpolation?: "linear" | "step"; readonly baseline?: readonly number[]; readonly keep?: boolean; readonly tolerance?: number };

/** 🚰️ The streaming reduction of one track of a clip: the samples go in frame by frame, the track comes out once, or nothing when it never leaves its baseline. `first` and `last` are the first and the last sample as given. */
export type TrackSink = {
  push(timeS: number, value: readonly number[]): void;
  finish(cycleTranslation?: readonly [number, number, number]): TimedTrack | null;
  readonly first: readonly number[] | undefined;
  readonly last: readonly number[] | undefined;
};

/** 🚰️ A {@link TrackSink}. */
export function trackSink(spec: TrackSpec): TrackSink {
  const { kind, width } = kindOf(spec);
  const options: KeyOptions = { kind, width, ...(spec.interpolation === undefined ? {} : { interpolation: spec.interpolation }), ...(spec.tolerance === undefined ? {} : { tolerance: spec.tolerance }) };
  const sink = keySink(options);
  const eps = KEY_TOLERANCE[kind];
  let first: readonly number[] | undefined;
  let last: readonly number[] | undefined;
  let moves = false;
  return {
    push(timeS, value) {
      first ??= value;
      last = value;
      if (!moves && spec.baseline !== undefined) moves = kind === "rotation" ? !sameRotation(value, spec.baseline, eps) : value.some((v, c) => Math.abs(v - spec.baseline![c]!) > eps);
      sink.push(timeS, value);
    },
    finish(cycleTranslation) {
      if (spec.keep !== true && spec.baseline !== undefined && !moves) return null;
      const keys = sink.finish();
      return { target: spec.target, interpolation: spec.interpolation ?? "linear", ...(cycleTranslation === undefined ? {} : { cycleTranslation }), ...keys };
    },
    get first() {
      return first;
    },
    get last() {
      return last;
    },
  };
}

/** 📋️ An animation from its clip data and its tracks against absolute times: the time table is the union of the key times, every track keeps the indices of its keys. */
export function tabulate(clip: Pick<Animation, "id" | "title" | "durationS" | "loop" | "events">, tracks: readonly TimedTrack[]): Animation {
  const all = new Set<number>();
  for (const track of tracks) for (const t of track.times) all.add(t);
  const times = Array.from(all).sort((a, b) => a - b);
  const index = new Map(times.map((t, i) => [t, i] as const));
  return {
    id: clip.id,
    title: clip.title,
    durationS: clip.durationS,
    loop: clip.loop,
    times,
    tracks: tracks.map(({ times: own, ...track }) => ({ ...track, keys: own.map((t) => index.get(t)!) })),
    events: clip.events,
  };
}

/** ⚖️ Whether two rotations are the same within `eps` per component, up to sign. */
export const sameRotation = (a: readonly number[], b: readonly number[], eps: number): boolean => a.every((v, i) => Math.abs(v - b[i]!) <= eps) || a.every((v, i) => Math.abs(v + b[i]!) <= eps);

/** 🔐️ Axis and plane lock, typed values and the live readout of a running gumball drag — pure, the twin of the wgpu world's `WorldGumballLock`.
 *
 * 🧫️ Pinned by `🧫️fixtures/🔐️gumball-lock.json`.
 */

import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";

export type WorldGumballLockV1 = { readonly axis: 0 | 1 | 2 | null; readonly plane: boolean; readonly typed: string };

export type WorldGumballMotionV1 =
  | { readonly kind: "translate"; readonly vector: readonly [number, number, number] }
  | { readonly kind: "rotate"; readonly axis: readonly [number, number, number]; readonly angle: number }
  | { readonly kind: "scale"; readonly factors: readonly [number, number, number] };

type Triple = [number, number, number];

export const WORLD_GUMBALL_UNLOCKED: WorldGumballLockV1 = { axis: null, plane: false, typed: "" };

const AXES: readonly (0 | 1 | 2)[] = [0, 1, 2];
const NAMES = ["X", "Y", "Z"] as const;

/** ⌨️ The lock after one key, `null` when the key means nothing to a drag. */
export function worldGumballLockKeyV1(lock: WorldGumballLockV1, key: string, shift: boolean): WorldGumballLockV1 | null {
  const axis = ["x", "y", "z"].indexOf(key.toLowerCase()) as -1 | 0 | 1 | 2;
  if (key.length === 1 && axis >= 0) return lock.axis === axis && lock.plane === shift ? { ...lock, axis: null, plane: false } : { ...lock, axis: axis as 0 | 1 | 2, plane: shift };
  if (/^[0-9]$/.test(key)) return { ...lock, typed: lock.typed + key };
  if (key === "-") return { ...lock, typed: lock.typed.startsWith("-") ? lock.typed.slice(1) : `-${lock.typed}` };
  if (key === "." || key === ",") return { ...lock, typed: lock.typed.includes(".") ? lock.typed : `${lock.typed}.` };
  if (key === "Backspace") return { ...lock, typed: lock.typed.slice(0, -1) };
  return null;
}

/** 🔢️ The typed number, `null` while nothing readable is typed. */
export function worldGumballTypedValueV1(lock: WorldGumballLockV1): number | null {
  const value = Number.parseFloat(lock.typed);
  return Number.isFinite(value) ? value : null;
}

function basis(frame: readonly number[]): readonly Triple[] {
  const [x = 0, y = 0, z = 0, w = 1] = frame;
  return [
    [1 - 2 * (y * y + z * z), 2 * (x * y + z * w), 2 * (x * z - y * w)],
    [2 * (x * y - z * w), 1 - 2 * (x * x + z * z), 2 * (y * z + x * w)],
    [2 * (x * z + y * w), 2 * (y * z - x * w), 1 - 2 * (x * x + y * y)],
  ];
}

const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;

function free(lock: WorldGumballLockV1, axis: number): boolean {
  return lock.axis === null || (lock.plane ? axis !== lock.axis : axis === lock.axis);
}

/** 🔒️ The motion the lock and the typed value leave of `motion`, about the axes of `frame` (a unit quaternion). */
export function worldGumballConstrainV1(lock: WorldGumballLockV1, motion: WorldGumballMotionV1, frame: readonly number[]): WorldGumballMotionV1 {
  const value = worldGumballTypedValueV1(lock);
  if (lock.axis === null && value === null) return motion;
  const axes = basis(frame);
  if (motion.kind === "translate") {
    const parts = axes.map((axis) => dot(motion.vector, axis)) as Triple;
    const dominant = parts.reduce((best, part) => (Math.abs(part) > Math.abs(best) ? part : best), 0);
    const kept = parts.map((part, at) => (free(lock, at) ? part : 0)) as Triple;
    if (lock.axis !== null && !lock.plane && Math.abs(kept[lock.axis]) <= 1e-6) kept[lock.axis] = dominant;
    if (value !== null) {
      if (lock.axis !== null && !lock.plane) kept[lock.axis] = value;
      else {
        const length = Math.hypot(...kept);
        const first = AXES.find((at) => free(lock, at))!;
        for (const at of AXES) kept[at] = length > 1e-9 ? (kept[at] / length) * value : at === first ? value : 0;
      }
    }
    return { kind: "translate", vector: AXES.map((row) => AXES.reduce<number>((sum, at) => sum + kept[at] * axes[at]![row]!, 0)) as Triple };
  }
  if (motion.kind === "rotate") {
    const axis = lock.axis === null ? motion.axis : axes[lock.axis]!;
    const sign = lock.axis !== null && dot(motion.axis, axis) < 0 ? -1 : 1;
    return { kind: "rotate", axis: [...axis] as Triple, angle: value === null ? motion.angle * sign : (value * Math.PI) / 180 };
  }
  const amount = value ?? motion.factors.reduce((best, factor) => (Math.abs(factor - 1) > Math.abs(best - 1) ? factor : best), 1);
  if (lock.axis !== null) return { kind: "scale", factors: AXES.map((at) => (free(lock, at) ? amount : 1)) as Triple };
  const still = motion.factors.every((factor) => factor === 1);
  return { kind: "scale", factors: AXES.map((at) => (still || motion.factors[at] !== 1 ? amount : 1)) as Triple };
}

const READOUT_WORDS = {
  en: { numbers: "en-US", translate: "Move", rotate: "Rotate", scale: "Scale", about: "about", plane: "in plane", along: "along" },
  de: { numbers: "de-DE", translate: "Verschieben", rotate: "Drehen", scale: "Skalieren", about: "um", plane: "in Ebene", along: "entlang" },
} as const;

function readout(words: (typeof READOUT_WORDS)[keyof typeof READOUT_WORDS], lock: WorldGumballLockV1, motion: WorldGumballMotionV1, frame: readonly number[]): string {
  const number = new Intl.NumberFormat(words.numbers, { maximumFractionDigits: 3, useGrouping: false });
  const show = (value: number) => number.format(Math.abs(value) < 5e-4 ? 0 : value);
  const where =
    lock.axis === null
      ? ""
      : motion.kind === "rotate"
        ? ` ${words.about} ${NAMES[lock.axis]}`
        : lock.plane
          ? ` ${words.plane} ${NAMES.filter((_, at) => at !== lock.axis).join("")}`
          : ` ${words.along} ${NAMES[lock.axis]}`;
  let amounts: string;
  if (motion.kind === "rotate") amounts = `${show((motion.angle * 180) / Math.PI)}°`;
  else {
    const parts = motion.kind === "translate" ? (basis(frame).map((axis) => dot(motion.vector, axis)) as Triple) : motion.factors;
    amounts = AXES.filter((at) => free(lock, at)).map((at) => show(parts[at])).join("; ");
  }
  const pending = lock.typed !== "" && worldGumballTypedValueV1(lock) === null ? ` [${lock.typed}]` : "";
  return `${words[motion.kind]}${where}${lock.axis !== null || motion.kind !== "translate" ? ":" : ""} ${amounts}${pending}`;
}

/** 💬️ The line a drag shows and announces, from the already constrained motion. A locale without a row gets every language. */
export function worldGumballReadoutV1(lock: WorldGumballLockV1, motion: WorldGumballMotionV1, frame: readonly number[], locale: string): string {
  return localizedLabelTextV1({ en: readout(READOUT_WORDS.en, lock, motion, frame), de: readout(READOUT_WORDS.de, lock, motion, frame) }, locale);
}

/** 🧍️ The part of a gumball pose a lock works on. */
export type WorldGumballPoseV1 = { readonly position: readonly [number, number, number]; readonly quaternion: readonly [number, number, number, number]; readonly scale: readonly [number, number, number] };

export type WorldGumballReadoutStateV1 = { readonly lock: WorldGumballLockV1; readonly motion: WorldGumballMotionV1; readonly frame: readonly number[] };

function multiply(a: readonly number[], b: readonly number[]): [number, number, number, number] {
  const [ax, ay, az, aw] = a as [number, number, number, number];
  const [bx, by, bz, bw] = b as [number, number, number, number];
  return [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz];
}

/** 🔒️ Where a drag's pose ends up under the lock: the handle's motion from `before`, constrained about `before`'s own axes. */
export function worldGumballConstrainPoseV1(lock: WorldGumballLockV1, handle: string, before: WorldGumballPoseV1, after: WorldGumballPoseV1): { readonly pose: WorldGumballPoseV1; readonly motion: WorldGumballMotionV1 } {
  const frame = before.quaternion;
  let motion: WorldGumballMotionV1;
  if (handle.startsWith("move")) motion = { kind: "translate", vector: AXES.map((at) => after.position[at] - before.position[at]) as Triple };
  else if (handle.startsWith("rotate")) {
    let [x, y, z, w] = multiply(after.quaternion, [-frame[0], -frame[1], -frame[2], frame[3]]);
    if (w < 0) [x, y, z, w] = [-x, -y, -z, -w];
    const sine = Math.hypot(x, y, z);
    const still = basis(frame)[["rotateX", "rotateY", "rotateZ"].indexOf(handle)] ?? [0, 0, 1];
    motion = { kind: "rotate", axis: sine > 1e-9 ? [x / sine, y / sine, z / sine] : still, angle: 2 * Math.atan2(sine, w) };
  } else motion = { kind: "scale", factors: AXES.map((at) => after.scale[at] / (before.scale[at] || 1)) as Triple };
  const next = worldGumballConstrainV1(lock, motion, frame);
  if (next === motion) return { pose: after, motion };
  if (next.kind === "translate") return { pose: { ...after, position: AXES.map((at) => before.position[at] + next.vector[at]) as Triple }, motion: next };
  if (next.kind === "rotate") {
    const half = next.angle / 2;
    const turn = [...next.axis.map((part) => part * Math.sin(half)), Math.cos(half)];
    return { pose: { ...after, quaternion: multiply(turn, frame) }, motion: next };
  }
  return { pose: { ...after, scale: AXES.map((at) => before.scale[at] * next.factors[at]) as Triple }, motion: next };
}

/** 🗃️ Holds one pane's running drag readout outside React state, so a drag re-renders its readout only. */
export function createWorldGumballReadoutStore() {
  let state: WorldGumballReadoutStateV1 | null = null;
  const listeners = new Set<() => void>();
  return {
    get: (): WorldGumballReadoutStateV1 | null => state,
    subscribe: (listener: () => void): (() => void) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    publish: (next: WorldGumballReadoutStateV1 | null): void => {
      state = next;
      for (const listener of listeners) listener();
    },
  };
}

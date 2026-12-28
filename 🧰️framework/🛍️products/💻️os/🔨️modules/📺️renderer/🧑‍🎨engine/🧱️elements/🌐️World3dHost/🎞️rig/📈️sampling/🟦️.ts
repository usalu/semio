/** 📈️ Keyframe sampling as glTF defines it: STEP, LINEAR (spherical for rotations, along the shorter arc) and CUBICSPLINE
 * with its tangents. Times outside the keys hold the first or last value.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | rig}; compared with three.js in `🧪️tests/🦴️pose`.
 */
import { type RigChannel } from "../🧬️lane/🟦️.ts";

/** 🔎️ The last key at or before `time`, `-1` before the first key. */
export function rigKeyIndex(times: ArrayLike<number>, time: number): number {
  let low = 0;
  let high = times.length;
  while (low < high) {
    const middle = (low + high) >> 1;
    if (times[middle]! <= time) low = middle + 1;
    else high = middle;
  }
  return low - 1;
}

/** 🧭️ Makes the four numbers at `offset` a unit quaternion; all zeros become the identity. */
export function rigNormalizeQuaternion(out: Float64Array | number[], offset = 0): void {
  const length = Math.hypot(out[offset]!, out[offset + 1]!, out[offset + 2]!, out[offset + 3]!);
  if (length === 0) {
    out[offset + 3] = 1;
    return;
  }
  for (let axis = 0; axis < 4; axis += 1) out[offset + axis]! /= length;
}

function slerp(values: Float32Array, from: number, to: number, share: number, out: Float64Array | number[], offset: number): void {
  let cosine = 0;
  for (let axis = 0; axis < 4; axis += 1) cosine += values[from + axis]! * values[to + axis]!;
  const sign = cosine < 0 ? -1 : 1;
  cosine *= sign;
  let a = 1 - share;
  let b = share;
  if (cosine < 0.9995) {
    const angle = Math.acos(cosine);
    const sine = Math.sin(angle);
    a = Math.sin((1 - share) * angle) / sine;
    b = Math.sin(share * angle) / sine;
  }
  for (let axis = 0; axis < 4; axis += 1) out[offset + axis] = a * values[from + axis]! + b * sign * values[to + axis]!;
  rigNormalizeQuaternion(out, offset);
}

/** 🎯️ Writes the channel's `width` numbers at `time` into `out` from `offset` on. */
export function sampleRigChannel(channel: RigChannel, time: number, out: Float64Array | number[], offset = 0): void {
  const { times, values, width, interpolation, path } = channel;
  const cubic = interpolation === "CUBICSPLINE";
  const stride = cubic ? width * 3 : width;
  const point = cubic ? width : 0;
  const key = rigKeyIndex(times, time);
  const held = key < 0 ? 0 : key >= times.length - 1 || interpolation === "STEP" ? key : null;
  if (held !== null) {
    for (let at = 0; at < width; at += 1) out[offset + at] = values[held * stride + point + at]!;
  } else {
    const span = times[key + 1]! - times[key]!;
    const share = (time - times[key]!) / span;
    const from = key * stride + point;
    const to = (key + 1) * stride + point;
    if (cubic) {
      const square = share * share;
      const cube = square * share;
      const h00 = 2 * cube - 3 * square + 1;
      const h10 = (cube - 2 * square + share) * span;
      const h01 = 3 * square - 2 * cube;
      const h11 = (cube - square) * span;
      for (let at = 0; at < width; at += 1) out[offset + at] = h00 * values[from + at]! + h10 * values[from + width + at]! + h01 * values[to + at]! + h11 * values[to - width + at]!;
    } else if (path === "rotation") {
      return slerp(values, from, to, share, out, offset);
    } else {
      for (let at = 0; at < width; at += 1) out[offset + at] = values[from + at]! + (values[to + at]! - values[from + at]!) * share;
    }
  }
  if (path === "rotation") rigNormalizeQuaternion(out, offset);
}

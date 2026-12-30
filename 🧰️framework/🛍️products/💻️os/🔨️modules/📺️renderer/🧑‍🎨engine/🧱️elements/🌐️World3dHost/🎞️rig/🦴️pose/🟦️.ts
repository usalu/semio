/** 🦴️ The pose of a rig at one moment: local transforms, morph weights, world and skin matrices (column-major, glTF frame)
 * and the conservative bounds of deformed geometry.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | rig}; compared with three.js in `🧪️tests/🦴️pose`.
 */
import { type RigClip, type RigLane } from "../🧬️lane/🟦️.ts";
import { sampleRigChannel } from "../📈️sampling/🟦️.ts";

export type RigPose = {
  readonly translations: Float64Array;
  readonly rotations: Float64Array;
  readonly scales: Float64Array;
  readonly weights: readonly Float64Array[];
  readonly world: Float64Array;
  readonly joints: readonly (Float64Array | null)[];
};

export function createRigPose(lane: RigLane): RigPose {
  const count = lane.nodes.length;
  return {
    translations: new Float64Array(count * 3),
    rotations: new Float64Array(count * 4),
    scales: new Float64Array(count * 3),
    weights: lane.nodes.map((node) => new Float64Array(node.weights.length)),
    world: new Float64Array(count * 16),
    joints: lane.skins.map((skin) => (skin ? new Float64Array(skin.joints.length * 16) : null)),
  };
}

/** ✖️ `out[o..] = a[i..] · b[j..]` for column-major 4×4 matrices; `out` must not overlap the operands. */
export function rigMultiply(out: Float64Array, o: number, a: ArrayLike<number>, i: number, b: ArrayLike<number>, j: number): void {
  for (let column = 0; column < 4; column += 1) {
    for (let row = 0; row < 4; row += 1) out[o + column * 4 + row] = a[i + row]! * b[j + column * 4]! + a[i + 4 + row]! * b[j + column * 4 + 1]! + a[i + 8 + row]! * b[j + column * 4 + 2]! + a[i + 12 + row]! * b[j + column * 4 + 3]!;
  }
}

/** 🧱️ The matrix of one translation, unit quaternion and scale. */
export function rigCompose(out: Float64Array, o: number, t: ArrayLike<number>, ti: number, q: ArrayLike<number>, qi: number, s: ArrayLike<number>, si: number): void {
  const x = q[qi]!, y = q[qi + 1]!, z = q[qi + 2]!, w = q[qi + 3]!;
  const sx = s[si]!, sy = s[si + 1]!, sz = s[si + 2]!;
  out[o] = (1 - 2 * (y * y + z * z)) * sx;
  out[o + 1] = 2 * (x * y + z * w) * sx;
  out[o + 2] = 2 * (x * z - y * w) * sx;
  out[o + 3] = 0;
  out[o + 4] = 2 * (x * y - z * w) * sy;
  out[o + 5] = (1 - 2 * (x * x + z * z)) * sy;
  out[o + 6] = 2 * (y * z + x * w) * sy;
  out[o + 7] = 0;
  out[o + 8] = 2 * (x * z + y * w) * sz;
  out[o + 9] = 2 * (y * z - x * w) * sz;
  out[o + 10] = (1 - 2 * (x * x + y * y)) * sz;
  out[o + 11] = 0;
  out[o + 12] = t[ti]!;
  out[o + 13] = t[ti + 1]!;
  out[o + 14] = t[ti + 2]!;
  out[o + 15] = 1;
}

const LOCAL = new Float64Array(16);
const WORLD = new Float64Array(16);

/** 🎞️ Poses every node: the rest pose without a clip, else the clip sampled at `time`. */
export function poseRig(lane: RigLane, pose: RigPose, clip: RigClip | null, time: number): RigPose {
  lane.nodes.forEach((node, at) => {
    pose.translations.set(node.translation, at * 3);
    pose.rotations.set(node.rotation, at * 4);
    rigQuaternion(pose.rotations, at * 4);
    pose.scales.set(node.scale, at * 3);
    pose.weights[at]!.set(node.weights);
  });
  for (const channel of clip?.channels ?? []) {
    if (channel.path === "weights") sampleRigChannel(channel, time, pose.weights[channel.node]!);
    else if (channel.path === "rotation") sampleRigChannel(channel, time, pose.rotations, channel.node * 4);
    else sampleRigChannel(channel, time, channel.path === "translation" ? pose.translations : pose.scales, channel.node * 3);
  }
  for (const at of lane.order) {
    const parent = lane.nodes[at]!.parent;
    rigCompose(LOCAL, 0, pose.translations, at * 3, pose.rotations, at * 4, pose.scales, at * 3);
    if (parent < 0) pose.world.set(LOCAL, at * 16);
    else {
      rigMultiply(WORLD, 0, pose.world, parent * 16, LOCAL, 0);
      pose.world.set(WORLD, at * 16);
    }
  }
  lane.skins.forEach((skin, index) => {
    const out = pose.joints[index];
    if (skin && out) skin.joints.forEach((joint, slot) => rigMultiply(out, slot * 16, pose.world, joint * 16, skin.inverseBind, slot * 16));
  });
  return pose;
}

function rigQuaternion(values: Float64Array, offset: number): void {
  const length = Math.hypot(values[offset]!, values[offset + 1]!, values[offset + 2]!, values[offset + 3]!);
  if (length === 0) values[offset + 3] = 1;
  else if (Math.abs(length - 1) > 1e-12) for (let axis = 0; axis < 4; axis += 1) values[offset + axis]! /= length;
}

/** 📦️ A box as `[minX, minY, minZ, maxX, maxY, maxZ]`; empty while a minimum exceeds its maximum. */
export type RigBox = Float64Array;

export const rigEmptyBox = (): RigBox => Float64Array.of(Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity);

/** 🫳️ Grows `out` by `box` moved through the matrix at `m[i..]`. */
export function rigGrowBox(out: RigBox, box: ArrayLike<number>, m: ArrayLike<number>, i: number): void {
  if (box[0]! > box[3]!) return;
  for (let row = 0; row < 3; row += 1) {
    let low = m[i + 12 + row]!;
    let high = low;
    for (let column = 0; column < 3; column += 1) {
      const a = m[i + column * 4 + row]! * box[column]!;
      const b = m[i + column * 4 + row]! * box[column + 3]!;
      low += Math.min(a, b);
      high += Math.max(a, b);
    }
    out[row] = Math.min(out[row]!, low);
    out[row + 3] = Math.max(out[row + 3]!, high);
  }
}

/** 🦵️ For every joint the box of the vertices it moves. */
export function rigJointBoxes(positions: ArrayLike<number>, joints: ArrayLike<number>, weights: ArrayLike<number>, count: number, stride = 4): RigBox[] {
  const boxes = Array.from({ length: count }, rigEmptyBox);
  for (let vertex = 0; vertex * 3 < positions.length; vertex += 1) {
    for (let slot = 0; slot < stride; slot += 1) {
      const influence = vertex * stride + slot;
      const box = boxes[joints[influence]!];
      if (!box || !(weights[influence]! > 0)) continue;
      for (let axis = 0; axis < 3; axis += 1) {
        const value = positions[vertex * 3 + axis]!;
        box[axis] = Math.min(box[axis]!, value);
        box[axis + 3] = Math.max(box[axis + 3]!, value);
      }
    }
  }
  return boxes;
}

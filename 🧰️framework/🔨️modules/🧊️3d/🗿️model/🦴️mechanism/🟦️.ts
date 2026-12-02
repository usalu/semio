/** 🦴️ Pose and animation evaluation of the node mechanism: pose overrides or clip sampling (step, linear, quaternion slerp, looping), joint limits clamped and reported, world matrices.
 *
 * A joint rotation is `q = rest * q_joint` (motion in the node's own frame, axis node-local). `revolute` keeps the twist about `axis` clamped to `[min, max]` rad and drops swing; `prismatic` keeps the translation along `axis` clamped to `[min, max]` m and drops the rest and the rotation;
 * `spherical` clamps the twist to `[twistMin, twistMax]` and the swing cone half angle to `max`; `fixed` ignores the pose; `free` is unlimited.
 * @see ../🧬️schema/🟦️.ts */
import type { Animation, Channel, Issue, Joint, ModelDocument, Node, Slug, Text, TransformPatch } from "../🧬️schema/🟦️.ts";
import { compose, dot, normalize, qAxisAngle, qConj, qMul, qNormalize, qSlerp, clamp, lerp3, sub, mul, length, worldMatrices, type M4, type Q4, type V3 } from "../🧮️math/🟦️.ts";
import * as portable from "../🧮️math/🎯️portable/🟦️.ts";
import { materialsOfScene, selectScene, type SceneOption } from "../🎞️scenes/🟦️.ts";

export type PoseSelector = Slug | { readonly animation: Slug; readonly timeS: number; readonly nodes?: Readonly<Record<Slug, TransformPatch>> } | null | undefined;
export type LocalTransform = { translation: V3; rotation: Q4; scale: V3 };
export type PoseResult = { world: Record<Slug, M4>; local: Record<Slug, LocalTransform>; issues: Issue[] };

const LIMIT: Text = { en: "The joint limit was clamped.", de: "Die Gelenkgrenze wurde begrenzt." };
const DROPPED: Text = { en: "Motion the joint does not allow was dropped.", de: "Vom Gelenk nicht erlaubte Bewegung wurde verworfen." };

const twistSwing = (q: readonly number[], axis: V3): { twist: number; swing: Q4; twistQ: Q4 } => {
  const proj = dot([q[0]!, q[1]!, q[2]!], axis);
  const twistQ = qNormalize([axis[0] * proj, axis[1] * proj, axis[2] * proj, q[3]!]);
  const swing = qMul(q, qConj(twistQ));
  const twist = 2 * portable.atan2(proj, q[3]!);
  return { twist: portable.atan2(portable.sin(twist), portable.cos(twist)), swing: qNormalize(swing), twistQ };
};

const swingAngle = (swing: readonly number[]): number => 2 * portable.atan2(portable.hypot(swing[0]!, swing[1]!, swing[2]!), Math.abs(swing[3]!));

/** 🔁️ Uses the signed angle's equivalent in the authored range when that range crosses the quaternion branch cut. */
function equivalentJointAngle(angle: number, min: number, max: number): number {
  const turn = 2 * Math.PI;
  const epsilon = 1e-12;
  const turns = angle < min ? Math.ceil((min - angle - epsilon) / turn) : angle > max ? Math.floor((max - angle + epsilon) / turn) : 0;
  const equivalent = angle + turns * turn;
  return equivalent >= min - epsilon && equivalent <= max + epsilon ? equivalent : angle;
}

/** 🎛️ Chooses an intrinsic ZYX representation inside the authored ranges when one exists, including the coupled degree of freedom at gimbal lock. */
function eulerJoint(q: Q4, joint: Joint): { angles: V3; limited: boolean } {
  const [x, y, z, w] = q;
  const low = joint.minAngles ?? [-Math.PI, -Math.PI, -Math.PI];
  const high = joint.maxAngles ?? [Math.PI, Math.PI, Math.PI];
  const sy = clamp(2 * (w * y - z * x), -1, 1);
  const pitch = portable.asin(sy);
  const candidates: V3[] = [];
  if (1 - Math.abs(sy) < 1e-12) {
    const yaw = portable.atan2(2 * (w * z - x * y), 1 - 2 * (x * x + z * z));
    const sign = sy >= 0 ? 1 : -1;
    for (let turn = -2; turn <= 2; turn++) {
      const intercept = yaw + turn * 2 * Math.PI;
      const a = sign > 0 ? low[2] - intercept : intercept - high[2];
      const b = sign > 0 ? high[2] - intercept : intercept - low[2];
      const lo = Math.max(low[0], a), hi = Math.min(high[0], b);
      if (lo <= hi) {
        const roll = clamp(0, lo, hi);
        candidates.push([roll, pitch, intercept + sign * roll]);
      }
    }
  } else {
    const roll = portable.atan2(2 * (w * x + y * z), 1 - 2 * (x * x + y * y));
    const yaw = portable.atan2(2 * (w * z + x * y), 1 - 2 * (y * y + z * z));
    candidates.push([roll, pitch, yaw], [roll + Math.PI, Math.PI - pitch, yaw + Math.PI]);
  }
  if (candidates.length === 0) candidates.push([0, pitch, portable.atan2(2 * (w * z - x * y), 1 - 2 * (x * x + z * z))]);
  let best: V3 = [0, 0, 0], score = Infinity;
  for (const candidate of candidates) {
    const angles = candidate.map((angle, i) => equivalentJointAngle(angle, low[i]!, high[i]!)) as V3;
    const clipped = angles.map((angle, i) => clamp(angle, low[i]!, high[i]!)) as V3;
    const error = angles.reduce((sum, angle, i) => sum + (angle - clipped[i]!) ** 2, 0);
    if (error < score) { best = clipped; score = error; }
  }
  return { angles: best, limited: score > 1e-18 };
}

function applyJoint(node: Node, joint: Joint, t: LocalTransform, issues: Issue[], index: number): LocalTransform {
  const path = `/nodes/${index}/joint`;
  const report = (code: string, message: Text) => issues.push({ severity: "warning", code, path, message });
  const axis = normalize(joint.axis);
  const rest = node.rotation as Q4;
  const out: LocalTransform = { translation: t.translation, rotation: t.rotation, scale: t.scale };
  const rel = qNormalize(qMul(qConj(rest), t.rotation));
  const sign = rel[3] < 0 ? -1 : 1;
  const q: Q4 = [rel[0] * sign, rel[1] * sign, rel[2] * sign, rel[3] * sign];
  const same = (a: readonly number[], b: readonly number[], eps: number) => a.every((v, i) => Math.abs(v - b[i]!) <= eps);
  switch (joint.type) {
    case "fixed":
      if (!same(t.translation, node.translation, 1e-9) || !same(t.rotation, rest, 1e-9) && !same(t.rotation, [-rest[0], -rest[1], -rest[2], -rest[3]], 1e-9)) report("joint-fixed", DROPPED);
      out.translation = node.translation as V3;
      out.rotation = rest;
      break;
    case "revolute": {
      const { twist, swing } = twistSwing(q, axis);
      if (swingAngle(swing) > 1e-6) report("joint-swing", DROPPED);
      const lo = joint.min ?? -Infinity, hi = joint.max ?? Infinity;
      const angle = equivalentJointAngle(twist, lo, hi);
      const clamped = clamp(angle, lo, hi);
      if (Math.abs(clamped - angle) > 1e-9) report("joint-limit", LIMIT);
      out.rotation = qNormalize(qMul(rest, qAxisAngle(axis, clamped)));
      out.translation = node.translation as V3;
      break;
    }
    case "prismatic": {
      const delta = sub(t.translation, node.translation);
      const along = dot(delta, axis);
      const lo = joint.min ?? -Infinity, hi = joint.max ?? Infinity;
      const clamped = clamp(along, lo, hi);
      if (Math.abs(clamped - along) > 1e-9) report("joint-limit", LIMIT);
      if (length(sub(delta, mul(axis, along))) > 1e-6 || swingAngle(q) > 1e-6) report("joint-swing", DROPPED);
      out.translation = [node.translation[0] + axis[0] * clamped, node.translation[1] + axis[1] * clamped, node.translation[2] + axis[2] * clamped];
      out.rotation = rest;
      break;
    }
    case "euler-zyx": {
      const result = eulerJoint(q, joint);
      if (result.limited) {
        report("joint-limit", LIMIT);
        const [x, y, z] = result.angles;
        out.rotation = qNormalize(qMul(rest, qMul(qMul(qAxisAngle([0, 0, 1], z), qAxisAngle([0, 1, 0], y)), qAxisAngle([1, 0, 0], x))));
      }
      out.translation = node.translation as V3;
      break;
    }
    case "spherical": {
      const { twist, swing } = twistSwing(q, axis);
      const tlo = joint.twistMin ?? -Infinity, thi = joint.twistMax ?? Infinity;
      const twistAngle = equivalentJointAngle(twist, tlo, thi);
      const ct = clamp(twistAngle, tlo, thi);
      let s: Q4 = swing;
      const angle = swingAngle(swing);
      const cone = joint.max ?? Infinity;
      if (angle > cone) {
        const sw = swing[3] < 0 ? [-swing[0], -swing[1], -swing[2], -swing[3]] : swing;
        s = qAxisAngle(normalize([sw[0]!, sw[1]!, sw[2]!]), cone);
      }
      if (Math.abs(ct - twistAngle) > 1e-9 || angle > cone + 1e-9) report("joint-limit", LIMIT);
      out.rotation = qNormalize(qMul(rest, qMul(s, qAxisAngle(axis, ct))));
      break;
    }
    case "free":
      break;
  }
  return out;
}

const keyed = (c: Channel, width: number, timeS: number): number[] => {
  const n = c.times.length;
  const at = (i: number) => c.values.slice(i * width, i * width + width);
  if (timeS <= c.times[0]!) return at(0);
  if (timeS >= c.times[n - 1]!) return at(n - 1);
  let hi = 1;
  while (c.times[hi]! < timeS) hi++;
  const lo = hi - 1;
  if (c.interpolation === "step") return at(lo);
  const f = (timeS - c.times[lo]!) / (c.times[hi]! - c.times[lo]!);
  const a = at(lo), b = at(hi);
  return width === 4 && c.target && "path" in c.target && c.target.path === "rotation" ? qSlerp(a, b, f) : width === 3 ? lerp3(a, b, f) : a.map((v, i) => v + (b[i]! - v) * f);
};

/** 🔁️ The cycle containing an absolute time, comparing rounded cycle boundaries directly. */
export const cycleIndex = (timeS: number, durationS: number): number => {
  const cycle = Math.floor(timeS / durationS);
  return timeS >= (cycle + 1) * durationS ? cycle + 1 : timeS < cycle * durationS ? cycle - 1 : cycle;
};

const clipTime = (a: Animation, timeS: number): number => {
  if (!a.loop) return clamp(timeS, 0, a.durationS);
  const phase = timeS - cycleIndex(timeS, a.durationS) * a.durationS;
  return phase >= a.durationS || phase < 0 ? 0 : phase;
};

/** 🎨️ Sampled material colour channels of a clip at `timeS`: material id to the animated colours; with `option.scene` only the materials that scene draws. */
export function sampleMaterials(document: ModelDocument, animationId: Slug, timeS: number, option: SceneOption = {}): Record<Slug, { baseColor?: number[]; emissive?: number[] }> {
  const drawn = option.scene === undefined ? undefined : materialsOfScene(document, option.scene);
  const animation = document.animations.find((a) => a.id === animationId);
  if (!animation) throw new Error(`unknown animation ${animationId}`);
  const t = clipTime(animation, timeS);
  const out: Record<Slug, { baseColor?: number[]; emissive?: number[] }> = {};
  for (const c of animation.channels) {
    if (!("material" in c.target) || (drawn !== undefined && !drawn.has(c.target.material))) continue;
    (out[c.target.material] ??= {})[c.target.path] = keyed(c, c.target.path === "baseColor" ? 4 : 3, t);
  }
  return out;
}

/** 🧍️ Local transforms, world matrices (column-major) and findings of a pose id, a clip sampled at `timeS`, or the rest pose. A clip selector can supply live local node transforms after its baked channels. Throws on an unknown pose or animation. With `option.scene` only the nodes that scene needs are posed (`selectScene`); finding paths still point into the full document. */
export function poseModel(whole: ModelDocument, selector?: PoseSelector, option: SceneOption = {}): PoseResult {
  const document = option.scene === undefined ? whole : selectScene(whole, option.scene);
  const original = option.scene === undefined ? undefined : new Map(whole.nodes.map((n, i) => [n.id, i]));
  const local = new Map<Slug, LocalTransform>(document.nodes.map((n) => [n.id, { translation: [...n.translation] as V3, rotation: [...n.rotation] as Q4, scale: [...n.scale] as V3 }]));
  let patches: Readonly<Record<Slug, TransformPatch>> | undefined;
  if (typeof selector === "string") {
    const pose = document.poses.find((p) => p.id === selector);
    if (!pose) throw new Error(`unknown pose ${selector}`);
    patches = pose.nodes;
  } else if (selector) {
    const animation = document.animations.find((a) => a.id === selector.animation);
    if (!animation) throw new Error(`unknown animation ${selector.animation}`);
    const time = clipTime(animation, selector.timeS);
    for (const c of animation.channels) {
      if (!("node" in c.target)) continue;
      const t = local.get(c.target.node);
      if (!t) continue;
      const path = c.target.path;
      const v = keyed(c, path === "rotation" ? 4 : 3, time);
      if (path === "translation") {
        const cycle = animation.loop ? cycleIndex(selector.timeS, animation.durationS) : 0;
        t.translation = c.cycleTranslation === undefined ? v as V3 : [v[0]! + cycle * c.cycleTranslation[0], v[1]! + cycle * c.cycleTranslation[1], v[2]! + cycle * c.cycleTranslation[2]];
      }
      else if (path === "scale") t.scale = v as V3;
      else t.rotation = qNormalize(v);
    }
    patches = selector.nodes;
  }
  for (const [id, patch] of Object.entries(patches ?? {})) {
    const t = local.get(id);
    if (!t) continue;
    if (patch.translation) t.translation = [...patch.translation] as V3;
    if (patch.rotation) t.rotation = qNormalize(patch.rotation);
    if (patch.scale) t.scale = [...patch.scale] as V3;
  }
  const issues: Issue[] = [];
  document.nodes.forEach((n, i) => {
    if (n.joint) local.set(n.id, applyJoint(n, n.joint, local.get(n.id)!, issues, original?.get(n.id) ?? i));
  });
  const world = worldMatrices(document.nodes, (n) => {
    const t = local.get(n.id)!;
    return compose(t.translation, t.rotation, t.scale);
  });
  return { world: Object.fromEntries(world), local: Object.fromEntries(local), issues };
}

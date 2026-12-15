/** 🚶️ The gait procedure of lane `fable-walkers-balance`: re-keys one walking clip of a person so that the contacts can give the wrench of every instant (the moment rule of `⚖️moment`), and makes the foot patches anatomical.
 *
 * `bun gait.ts --asset <id> --clip <id> [--file <asset json>] [--out <candidate json>] [--params '<json>'] [--iterations 14] [--samples 9] [--list]`
 *
 * The procedure, per clip:
 * 1. Patches: the heel pad (6 × 6 cm), the ball across the metatarsal heads (4 cm long, 9 cm wide) and a toe pad on the toe bone (5 × 8 cm) that carries from foot flat to toe-off; all scaled with the foot.
 * 2. Feet: every foot keeps the declared heel strike, foot flat and toe-off of its spans; the heel leaves at 63 % of the stance (`heelOffShare`), at the latest when the other heel strikes; a foot that stands alone is flat on heel and ball or rolls on the ball alone, and its toe pads carry from two keys after the strike of the other heel (`padDelayKeys`), when that heel bears load, to toe-off: ball and toe pads lie 35 mm apart, and the structure solver of the check lets such a pair slide when it alone has to hold a yaw moment. Every foot and moves on a path that is twice differentiable: it turns about the planted heel pad until it is flat, stands, turns about the planted ball while the toes stay flat, and swings so that the heel pad arrives at rest.
 * 3. Zero-moment point: the target walks from the heel pad to the ball during flat foot, stays between ball and toes after heel-off and crosses to the heel of the other foot during double support; laterally it stands a little inside the foot centre. It lies inside the hull of the loaded patches with centimetres to spare.
 * Quasi-static people (`structure.dynamics` is not `inertial`): the rule then asks for a statically balanced walk, the centre of mass over the loaded hull at every instant. A foot stands alone only as long as the centre of mass needs to cross its patches from the back of the heel to the toe pads at the walking speed; toe-off is moved later for that (a long double support, a quick swing), the toe pads carry from heel-off, and the pelvis follows the target itself.
 * 4. Pelvis: its place ahead and sideways (the sideways channel `dz` of the root) is the inverse cart-table of that target, then corrected by the centre of pressure that the whole body (swinging leg, arms, carried loads, applied forces) really asks for, measured with the evaluation and the structure solver of the product; its height follows the reach of the legs, so toe-off and heel strike are always within reach with a bent knee.
 * Times: heel strike, foot flat, toe-off, the phases and the events of the clip are moved to the nearest key, so every judged instant lies midway between two keys.
 * Keys: every 0.025 s (`keyCount`), so the instants of the rule, 3/240 s beside every key, lie midway between two keys. There the smooth interpolation of the keys has its true acceleration; at a quarter between two keys it is wrong by half the jerk times the key step, which moves the centre of pressure by centimetres. The correction of the pelvis therefore uses the response of the keyed curve at the midpoints, not that of a continuous curve.
 * 5. Legs: hip, knee, ankle and toes are solved per key by Newton steps from the neighbouring key, so the solutions do not jump. A leg is drawn in under the body through the sideways channel `dz` of the first joint of its chain whose axis lies sideways (the hip half of the pelvis) and stays in its plane: no bone is spread or twisted, because the flat shapes of a spread bone print wrong (`lateral-ambiguous` of the catalog validation, which the procedure reads back after keying).
 * The upper body keeps its keys. Deterministic: same asset and parameters, same keys.
 *
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts — the rule
 * @see ../📝️sonnet-moment-design.md — the wrench cone of the contacts
 * @see https://doi.org/10.1109/ROBOT.2003.1241826 — Kajita et al.: the cart-table model and the zero-moment point */
import { readFileSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";
import type { Anchor, Asset, AssetDocument, Bone, BoneOffset, Clip, ClipKey, ContactSpan } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { validateAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { balanceInstants, balanceProblems } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts";
import { momentBalanceOf, momentInstants } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { sampleClip } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { solveChain } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { applyEdits, textEdits } from "../🧰️fable-balance-moment/declare.ts";

/** 🎛️ The parameters of the procedure; every one has a default derived from the asset. */
export type GaitParams = {
  readonly halfWidthM?: number;
  readonly inwardM?: number;
  readonly heelStrikeDeg?: number;
  readonly toeOffDeg?: number;
  readonly clearanceM?: number;
  readonly kneeMinDeg?: number;
  readonly heightShare?: number;
  readonly heightHarmonics?: number;
  readonly heightDropM?: number;
  readonly swayLimitM?: number;
  readonly gain?: number;
  readonly smoothS?: number;
  readonly patches?: boolean;
  readonly toePads?: boolean;
  readonly forwardM?: number;
  readonly heelStartM?: number;
  readonly flatStartM?: number;
  readonly heelOffM?: number;
  readonly toeOffM?: number;
  readonly keyCount?: number;
  readonly toeTiltDeg?: number;
  readonly heelOffShare?: number;
  readonly heelLeadS?: number;
  readonly padDelayKeys?: number;
  readonly inwardBallM?: number;
  readonly bounce?: readonly [number, number];
  readonly pushOff?: number;
  readonly swingNode?: number;
  readonly supportTimes?: Readonly<Record<string, readonly [number, number, number, number]>>;
};

type V3 = [number, number, number];
type Leg = { readonly side: number; readonly chain: readonly Bone[]; readonly hip: string; readonly thigh: string; readonly shank: string; readonly foot: string; readonly toe: string | null; readonly heel: string; readonly ball: string; readonly pad: string | null; readonly hs: number; readonly ff: number; readonly ho: number; readonly to: number; readonly other: number; readonly heelL: readonly [number, number]; readonly ballL: readonly [number, number]; readonly jointL: readonly [number, number]; readonly padY: number; readonly d: number; readonly flat: { readonly u: V3; readonly w: V3 }; readonly toeFlatDeg: number; readonly toeLengthM: number; readonly restZ: number; readonly xh: number; readonly thetaH: number; readonly thetaT: number; readonly reach: number };

const RAD = Math.PI / 180;
const round = (value: number, digits = 5): number => Math.round(value * 10 ** digits) / 10 ** digits + 0;
const mod = (value: number, period: number): number => ((value % period) + period) % period;
const round2 = (value: number): number => Math.round(value * 100) / 100;
const smoother = (u: number): number => { const x = Math.min(1, Math.max(0, u)); return x * x * x * (x * (6 * x - 15) + 10); };
const rotZ = (v: readonly number[], rad: number): V3 => [v[0]! * Math.cos(rad) - v[1]! * Math.sin(rad), v[0]! * Math.sin(rad) + v[1]! * Math.cos(rad), v[2]!];

/** 🧮️ The quintic through value, slope and curvature at both ends of `[t0, t1]`. */
export function quintic(t0: number, t1: number, p0: number, v0: number, a0: number, p1: number, v1: number, a1: number): (t: number) => number {
  const h = t1 - t0;
  return (t) => {
    const s = Math.min(1, Math.max(0, (t - t0) / h)), s2 = s * s, s3 = s2 * s, s4 = s3 * s, s5 = s4 * s;
    return p0 * (1 - 10 * s3 + 15 * s4 - 6 * s5) + v0 * h * (s - 6 * s3 + 8 * s4 - 3 * s5) + a0 * h * h * (0.5 * s2 - 1.5 * s3 + 1.5 * s4 - 0.5 * s5) + a1 * h * h * (0.5 * s3 - s4 + 0.5 * s5) + v1 * h * (-4 * s3 + 7 * s4 - 3 * s5) + p1 * (10 * s3 - 15 * s4 + 6 * s5);
  };
}

/** 🎼️ The Fourier series of `samples` taken at `t0 + j·T/N`; `at(t, transfer)` sums it with every harmonic of angular frequency `ω` scaled by `transfer(ω)`. */
export function series(samples: readonly number[], t0: number, periodS: number): (t: number, transfer?: (omega: number) => number) => number {
  const n = samples.length, half = Math.floor(n / 2);
  const harmonics = Array.from({ length: half + 1 }, (_, k) => {
    let cos = 0, sin = 0;
    samples.forEach((value, j) => { const angle = (2 * Math.PI * k * j) / n; cos += value * Math.cos(angle); sin += value * Math.sin(angle); });
    const scale = (k === 0 || (n % 2 === 0 && k === half) ? 1 : 2) / n;
    return { omega: (2 * Math.PI * k) / periodS, cos: cos * scale, sin: k === 0 || (n % 2 === 0 && k === half) ? 0 : sin * scale };
  });
  return (t, transfer = () => 1) => harmonics.reduce((sum, { omega, cos, sin }) => sum + transfer(omega) * (cos * Math.cos(omega * (t - t0)) + sin * Math.sin(omega * (t - t0))), 0);
}

function solveLinear(matrix: number[][], rhs: number[]): number[] {
  const n = rhs.length, a = matrix.map((row, i) => [...row, rhs[i]!]);
  for (let col = 0; col < n; col++) {
    let pivot = col;
    for (let row = col + 1; row < n; row++) if (Math.abs(a[row]![col]!) > Math.abs(a[pivot]![col]!)) pivot = row;
    [a[col], a[pivot]] = [a[pivot]!, a[col]!];
    for (let row = col + 1; row < n; row++) {
      const factor = a[row]![col]! / a[col]![col]!;
      for (let k = col; k <= n; k++) a[row]![k]! -= factor * a[col]![k]!;
    }
  }
  const x = new Array<number>(n).fill(0);
  for (let row = n - 1; row >= 0; row--) {
    let rest = a[row]![n]!;
    for (let k = row + 1; k < n; k++) rest -= a[row]![k]! * x[k]!;
    x[row] = rest / a[row]![row]!;
  }
  return x;
}

/** ⏱️ The one interval of an anchor in a looping clip, `[from, to]` with `to` beyond the duration when it wraps; `null` when the anchor has no span. */
export function intervalOf(spans: readonly ContactSpan[], anchor: string, durationS: number): readonly [number, number] | null {
  const own = spans.filter((span) => span.anchor === anchor).map((span) => [span.fromS, span.toS] as [number, number]).sort((a, b) => a[0] - b[0]);
  if (own.length === 0) return null;
  const merged: [number, number][] = [];
  for (const span of own) {
    const last = merged[merged.length - 1];
    if (last !== undefined && span[0] <= last[1] + 1e-9) last[1] = Math.max(last[1], span[1]);
    else merged.push([...span]);
  }
  if (merged.length > 1 && merged[0]![0] <= 1e-9 && merged[merged.length - 1]![1] >= durationS - 1e-9) {
    const tail = merged.pop()!;
    merged[0] = [tail[0], merged[0]![1] + durationS];
  }
  if (merged.length !== 1) throw new Error(`anchor ${anchor} has ${merged.length} stances in one cycle: the procedure keys one stance per foot and cycle`);
  return merged[0]!;
}

/** 🎚️ The keys of a clip sampled anew at `count` evenly spaced times of the cycle: every bone a key or its pose moves keeps the offset the old keys give at that time (all the fields the clip uses for it), and each key names the pose of the old key before it. */
export function resampled(asset: Asset, clip: Clip, count: number): ClipKey[] {
  const fields = new Map<string, Set<keyof BoneOffset>>();
  const note = (offsets: Readonly<Record<string, BoneOffset>> | undefined): void => { for (const [id, offset] of Object.entries(offsets ?? {})) for (const field of Object.keys(offset) as (keyof BoneOffset)[]) fields.set(id, (fields.get(id) ?? new Set()).add(field)); };
  for (const key of clip.keys) { note(key.bones); note(asset.poses.find((pose) => pose.id === key.pose)?.bones); }
  return Array.from({ length: count }, (_, j) => {
    const t = round((j * clip.durationS) / count, 6), offsets = sampleClip(asset, clip, t).offsets;
    const source = [...clip.keys].reverse().find((key) => key.t <= t + 1e-9) ?? clip.keys[0]!;
    return { t, pose: source.pose, ease: "smooth", bones: Object.fromEntries([...fields].map(([id, set]) => [id, Object.fromEntries([...set].map((field) => [field, round(offsets[id]![field], field.startsWith("d") ? 6 : 5)]))])) } as ClipKey;
  });
}

/** 🪶️ The pitch (radians) by which a flat foot keeps its heel pad clear of the ground (a tenth of a millimetre at the heel) and the extension by which the toe pads stay clear of it: the ball alone decides the height of the body while the foot is flat, so the lowest contact does not flicker between pads.  */
export const FLAT_BIAS = 5e-4, TOE_BIAS = 2e-3;

/** 👣️ The pose of a foot at the time `t` in the plan: pitch (radians, toes up positive), toe extension (radians), the places of ankle, heel pad and ball (ahead, up) and whether it stands. */
export type FootPose = { readonly theta: number; readonly toe: number; readonly ankle: readonly [number, number]; readonly heel: readonly [number, number]; readonly ball: readonly [number, number]; readonly stance: boolean; readonly tau: number; readonly cycle: number };

/** 🦶️ The path of one foot over the cycle `T` for the stride `L`: see the module comment, step 2. */
export function footPath(leg: Pick<Leg, "hs" | "ff" | "ho" | "to" | "heelL" | "ballL" | "jointL" | "d" | "xh" | "thetaH" | "thetaT">, T: number, L: number, clearanceM: number, pushOff = 1.6, swingNode = 0.6, toeTilt = Infinity): (t: number) => FootPose {
  const tFF = leg.ff - leg.hs, tHO = leg.ho - leg.hs, tTO = leg.to - leg.hs, d = leg.d, tSwing = T - tTO, tNode = tTO + swingNode * tSwing;
  const thetaH = tFF > 1e-6 ? leg.thetaH : 0, thetaT = tTO - tHO > 1e-6 ? leg.thetaT : 0;
  const slopeT = thetaT > 0 ? (-pushOff * thetaT) / (tTO - tHO) : 0, slopeN = (1.5 * (thetaH + 0.15 * thetaT)) / ((1 - swingNode) * tSwing);
  const strike = quintic(0, Math.max(tFF, 1e-9), thetaH, 0, 0, 0, 0, 0);
  const rise = quintic(tHO, Math.max(tTO, tHO + 1e-9), -(tHO - tFF > 1e-6 ? FLAT_BIAS : 0), 0, 0, -thetaT, slopeT, 0);
  const early = quintic(tTO, tNode, -thetaT, slopeT, 0, -0.15 * thetaT, slopeN, 0), late = quintic(tNode, T, -0.15 * thetaT, slopeN, 0, thetaH, 0, 0);
  const settle = Math.min(0.05, (tHO - tFF) / 2), bias = tHO - tFF > 1e-6 ? FLAT_BIAS : 0;
  const theta = (tau: number): number => (tau < tFF ? strike(tau) : tau < tHO ? -bias * smoother((tau - tFF) / Math.max(settle, 1e-9)) : tau < tTO ? rise(tau) : tau < tNode ? early(tau) : late(tau));
  const jx = leg.jointL[0] - leg.ballL[0], jy = leg.jointL[1] - leg.ballL[1], reach: [number, number] = [leg.jointL[0] - leg.heelL[0], leg.jointL[1] - leg.heelL[1]];
  const swingX = quintic(tTO, T, d + jx, 0, 0, L + reach[0] * Math.cos(thetaH) - reach[1] * Math.sin(thetaH), 0, 0), swingY = quintic(tTO, T, jy, 0, 0, reach[0] * Math.sin(thetaH) + reach[1] * Math.cos(thetaH), 0, 0);
  const toeBack = quintic(tTO, tTO + 0.5 * tSwing, thetaT + TOE_BIAS, -slopeT, 0, 0, 0, 0);
  const local = (point: readonly [number, number], rad: number): [number, number] => [point[0] * Math.cos(rad) - point[1] * Math.sin(rad), point[0] * Math.sin(rad) + point[1] * Math.cos(rad)];
  return (t) => {
    const cycle = Math.floor((t - leg.hs) / T + 1e-12), tau = t - leg.hs - cycle * T, rad = theta(tau), base = leg.xh + cycle * L;
    const heelR = local(leg.heelL, rad), ballR = local(leg.ballL, rad), jointR = local(leg.jointL, rad);
    let ankle: [number, number];
    if (tau < tFF) ankle = [base - heelR[0], -heelR[1]];
    else if (tau < tTO) ankle = [base + d + jx - jointR[0], jy - jointR[1]];
    else {
      const s = (tau - tTO) / tSwing, lift = clearanceM * 64 * s * s * s * (1 - s) * (1 - s) * (1 - s);
      ankle = [base + swingX(tau) - jointR[0], swingY(tau) + lift - jointR[1]];
    }
    const free = tau >= tFF && tau < tTO ? -rad + TOE_BIAS : tau >= tTO ? Math.max(0, toeBack(tau)) : 0, toe = Math.max(-rad - toeTilt, Math.min(-rad + toeTilt, free));
    return { theta: rad, toe, ankle, heel: [ankle[0] + heelR[0], ankle[1] + heelR[1]], ball: tau >= tFF && tau < tTO ? [base + d, 0] : [ankle[0] + ballR[0], ankle[1] + ballR[1]], stance: tau < tTO, tau, cycle };
  };
}

/** 🩺️ What the whole body asks of the ground at one instant: centre of pressure on the ground plane, centre of mass, the yaw moment about the centre of pressure and the verdict of the rule. */
export function measure(asset: Asset, clip: string, t: number) {
  const state = evaluate(asset, { kind: "clip", clip, timeS: t });
  const structure = solveStructure(state);
  let fy = 0, sx = 0, sz = 0;
  const forces = [...structure.segmentWeights, ...structure.inertialForces, ...structure.applied];
  for (const f of forces) { fy += f.fyN; sx += f.at.x * f.fyN - f.at.y * f.fxN + f.mzNm; sz += f.z * f.fyN - f.at.y * f.fzN - f.mxNm; }
  const cop = { x: sx / fy, z: sz / fy };
  const yawNm = forces.reduce((sum, f) => sum + (f.z - cop.z) * f.fxN - (f.at.x - cop.x) * f.fzN + f.myNm, 0);
  return { t, cop, com: structure.centreOfMass, yawNm, normalN: -fy, state, balance: momentBalanceOf(asset, t, state, structure) };
}

/** 🚶️ Re-keys the clip in place (keys, contacts, advance) and the asset (patches, sideways channel of the root); returns the report lines. */
export function keyGait(asset: Asset, clipId: string, params: GaitParams, iterations: number, samples: number, say: (line: string) => void): { readonly failing: number; readonly instants: number; readonly force: number; readonly missM: number; readonly legBones: readonly string[]; readonly toes: readonly string[] } {
  const clip = asset.clips.find((candidate) => candidate.id === clipId) as { -readonly [K in keyof Clip]: Clip[K] };
  if (!clip.loop) throw new Error(`clip ${clipId} does not loop: the procedure keys a cycle`);
  const T = clip.durationS, bones = new Map(asset.rig.bones.map((bone) => [bone.id, bone])), rootId = asset.rig.root;
  const anchors = asset.anchors as Anchor[];
  const pose0 = asset.poses.find((pose) => pose.id === clip.keys[0]!.pose)!;
  const rootAngle = pose0.root?.angleDeg ?? 0;
  const contactAnchors = anchors.filter((anchor) => anchor.kind === "contact" && clip.contacts.some((span) => span.anchor === anchor.id));
  const toeOf = (foot: string): Bone | null => asset.rig.bones.find((bone) => bone.parent === foot && bone.id.startsWith("toe")) ?? null;
  const ownOf = (foot: string): Anchor[] => contactAnchors.filter((anchor) => anchor.bone === foot || (anchor.bone === toeOf(foot)?.id && !anchor.id.startsWith("toes-")));
  const footBones = asset.rig.bones.map((bone) => bone.id).filter((bone) => contactAnchors.some((anchor) => anchor.bone === bone) && ownOf(bone).length >= 2 && bones.get(bones.get(bone)!.parent ?? "")?.parent != null);
  if (footBones.length !== 2) throw new Error(`clip ${clipId}: expected two feet with a heel and a ball contact, found ${footBones.join(", ") || "none"}`);
  const rest = solveChain(asset.rig, {}, { x: 0, y: 0, angleDeg: rootAngle });
  const closedBefore = clip.keys[clip.keys.length - 1]!.t >= T - 1e-9, before = (closedBefore ? clip.keys.slice(0, -1) : clip.keys) as ClipKey[];
  const even = before.length > 1 && !before.some((key, at) => Math.abs(key.t - (before[0]!.t + (at * T) / before.length)) > 1e-6);
  const wanted = params.keyCount ?? Math.round(T / 0.025);
  if (!even || wanted !== before.length) {
    clip.keys = resampled(asset, clip, wanted);
    say(`keys: ${before.length}${closedBefore ? " and a closing key" : ""} become ${clip.keys.length} evenly spaced keys (every bone the clip moves is sampled from the old keys)`);
  }
  const closed = clip.keys[clip.keys.length - 1]!.t >= T - 1e-9;
  const existing = (closed ? clip.keys.slice(0, -1) : clip.keys) as ClipKey[];
  const stepS = T / existing.length;
  const N = existing.length, times = existing.map((key) => key.t);
  const L = clip.advanceM ?? 0, speed = L / T, quasi = asset.structure.dynamics !== "inertial";
  const legsRaw = footBones.map((foot) => {
    const own = ownOf(foot);
    const frame = rest[foot]!.frame;
    const world = (anchor: Anchor): V3 => { const home = rest[anchor.bone]!.frame; return [0, 1, 2].map((axis) => home.o[axis]! + anchor.x * home.u[axis]! + anchor.y * home.v[axis]! + (anchor.z ?? 0) * home.w[axis]!) as V3; };
    const sorted = [...own].sort((a, b) => world(a)[0] - world(b)[0]);
    const heel = sorted[0]!, ball = sorted[sorted.length - 1]! as { -readonly [K in keyof Anchor]: Anchor[K] };
    const toe = toeOf(foot), toeFrame = toe === null ? null : rest[toe.id]!.frame;
    const hW = world(heel);
    if (toeFrame !== null && ball.bone === foot && (Math.abs(world(ball)[0] - toeFrame.o[0]) > 0.005 || Math.abs(world(ball)[1] - toeFrame.o[1]) > 0.002)) {
      const at: V3 = [toeFrame.o[0] - world(ball)[0], 0, 0];
      const moved = world(ball).map((value, axis) => value + at[axis]! - toeFrame.o[axis]!);
      say(`anchor ${ball.id}: moved from ${ball.bone} (${ball.x}, ${ball.y}) to the sole under the toe joint on ${toe!.id}, the metatarsal heads; a foot that rolls over them leaves the toes flat on the ground`);
      ball.bone = toe!.id;
      ball.x = round(moved[0]! * toeFrame.u[0] + moved[1]! * toeFrame.u[1] + moved[2]! * toeFrame.u[2]);
      ball.y = round(moved[0]! * toeFrame.v[0] + moved[1]! * toeFrame.v[1] + moved[2]! * toeFrame.v[2]);
    }
    const bW = world(ball), jW: V3 = toeFrame === null ? bW : [toeFrame.o[0], toeFrame.o[1], toeFrame.o[2]], tilt = Math.atan2(bW[1] - hW[1], bW[0] - hW[0]);
    const rel = (p: V3): [number, number] => { const r = rotZ([p[0] - frame.o[0], p[1] - frame.o[1], 0], -tilt); return [r[0], r[1]]; };
    const padY = toeFrame === null ? 0 : (bW[0] - toeFrame.o[0]) * toeFrame.v[0] + (bW[1] - toeFrame.o[1]) * toeFrame.v[1];
    const shank = bones.get(foot)!.parent!, thigh = bones.get(shank)!.parent!;
    const chain: Bone[] = [];
    for (let id: string | null = toe?.id ?? foot; id !== null; id = bones.get(id)!.parent) chain.unshift(bones.get(id)!);
    const heelSpan = intervalOf(clip.contacts, heel.id, T)!, ballSpan = intervalOf(clip.contacts, ball.id, T)!;
    const given = params.supportTimes?.[foot];
    const heelFirst = mod(ballSpan[0] - heelSpan[0], T) < T / 2;
    const snap = (t: number): number => round(Math.round(t / stepS) * stepS, 6);
    const hs = snap(given?.[0] ?? (heelFirst ? heelSpan[0] : ballSpan[0]));
    const ff = given?.[1] !== undefined ? snap(given[1]) : heelFirst ? Math.max(hs + stepS, snap(hs + mod(ballSpan[0] - hs, T))) : hs;
    const to = snap(given?.[3] ?? hs + mod(ballSpan[1] - hs - 1e-9, T) + 1e-9);
    const ho = given?.[2] ?? (heelFirst ? NaN : Math.min(to, hs + mod(heelSpan[1] - hs - 1e-9, T) + 1e-9));
    const kMin = (params.kneeMinDeg ?? 6) * RAD, a = bones.get(shank)!, f = bones.get(foot)!;
    const l1 = Math.hypot(a.x, a.y), l2 = Math.hypot(f.x, f.y);
    const hip = chain.find((bone) => bone.parent !== null && Math.abs(rest[bone.parent]!.frame.w[2]) > 0.9999)?.id;
    if (hip === undefined) throw new Error(`clip ${clipId}: no joint of the leg of ${foot} has a sideways axis`);
    return { side: Math.sign(frame.o[2]) || 1, chain, hip, thigh, shank, foot, toe: toe?.id ?? null, heel: heel.id, ball: ball.id, pad: null as string | null, hs, ff, ho, to, heelL: rel(hW), ballL: rel(bW), jointL: rel(jW), padY, d: Math.hypot(bW[0] - hW[0], bW[1] - hW[1]), flat: { u: rotZ(frame.u, -tilt), w: rotZ(frame.w, -tilt) }, toeFlatDeg: toeFrame === null ? 0 : -(Math.atan2(toeFrame.u[1], toeFrame.u[0]) - tilt) / RAD, toeLengthM: toe?.lengthM ?? 0, restZ: frame.o[2], reach: Math.sqrt(l1 * l1 + l2 * l2 + 2 * l1 * l2 * Math.cos(kMin)) };
  }).sort((a, b) => a.hs - b.hs).map((leg) => {
    if (!quasi || params.supportTimes?.[leg.foot] !== undefined || !(leg.ff - leg.hs > 1e-6) || !(speed > 0)) return leg;
    const alone = Math.max(2 * stepS, Math.floor((leg.d * (1 + 0.055 / 0.215)) / speed / stepS + 1e-9) * stepS), to = Math.max(leg.to, round(leg.hs + T - alone, 6));
    const both = to - leg.hs - T / 2;
    return { ...leg, to, ff: round(leg.hs + Math.max(stepS, Math.min(leg.ff - leg.hs, Math.floor(both / 2 / stepS + 1e-9) * stepS)), 6) };
  }).map((leg, i, all) => {
    if (!Number.isNaN(leg.ho)) return { ...leg, ho: Math.max(leg.ho, leg.ff), other: leg.hs + mod(all[1 - i]!.hs - leg.hs, T) };
    const other = leg.hs + mod(all[1 - i]!.hs - leg.hs, T), wanted = Math.min(other < leg.to - 1e-6 ? other : Infinity, leg.hs + (params.heelOffShare ?? 0.63) * (leg.to - leg.hs)) - (params.heelLeadS ?? 0);
    return { ...leg, ho: round(Math.max(leg.ff + stepS, Math.min(leg.to - stepS, leg.hs + Math.round((wanted - leg.hs) / stepS) * stepS)), 6), other };
  });
  const stepLength = (speed * T) / 2, legLength = legsRaw[0]!.reach;
  const legs: Leg[] = legsRaw.map((leg) => ({ ...leg, xh: speed * (leg.hs - legsRaw[0]!.hs), thetaH: (params.heelStrikeDeg ?? Math.min(20, 30 * (stepLength / legLength))) * RAD, thetaT: (params.toeOffDeg ?? Math.min(55, 75 * (stepLength / legLength))) * RAD }));
  for (const leg of legs) say(`leg ${leg.foot}: heel strike ${leg.hs.toFixed(3)} flat ${leg.ff.toFixed(3)} heel-off ${leg.ho.toFixed(3)} toe-off ${leg.to.toFixed(3)} s, heel-ball ${(leg.d * 1000).toFixed(0)} mm, rest z ${(leg.restZ * 1000).toFixed(0)} mm, strike ${(leg.thetaH / RAD).toFixed(1)} deg, toe-off ${(leg.thetaT / RAD).toFixed(1)} deg`);

  if (params.patches !== false) {
    for (const leg of legs) {
      const k = leg.d / 0.215;
      const heel = anchors.find((anchor) => anchor.id === leg.heel)! as { -readonly [K in keyof Anchor]: Anchor[K] }, ball = anchors.find((anchor) => anchor.id === leg.ball)! as { -readonly [K in keyof Anchor]: Anchor[K] };
      heel.footprintLengthM = round(0.06 * k, 4);
      heel.footprintWidthM = round(0.06 * k, 4);
      ball.footprintLengthM = round(0.04 * k, 4);
      ball.footprintWidthM = round(0.09 * k, 4);
      if (leg.toe !== null && params.toePads !== false) {
        const id = `toes-${leg.foot.split("-").slice(1).join("-") || leg.foot}`;
        const side = leg.side > 0 ? { en: "Left", de: "Linke" } : { en: "Right", de: "Rechte" };
        if (!anchors.some((anchor) => anchor.id === id)) anchors.splice(anchors.indexOf(ball) + 1, 0, { id, bone: leg.toe, x: round(Math.min(0.035 * k, leg.toeLengthM / 2 + 0.0025), 4), y: round(leg.padY), kind: "contact", title: { en: `${side.en} toe pads`, de: `${side.de} Zehenballen` }, support: "contact", normalDeg: 90, footprintLengthM: round(0.05 * k, 4), footprintWidthM: round(0.08 * k, 4), frictionCoefficient: ball.frictionCoefficient ?? 0.9 } as Anchor);
        (leg as { pad: string | null }).pad = id;
      }
    }
  } else for (const leg of legs) (leg as { pad: string | null }).pad = anchors.find((anchor) => anchor.bone === leg.toe && anchor.kind === "contact" && anchor.id.startsWith("toes-"))?.id ?? null;
  if (params.toeTiltDeg !== undefined) for (const leg of legs) if (leg.toe !== null) { const joint = bones.get(leg.toe)!.joint as { minDeg?: number }, least = Math.floor(leg.toeFlatDeg + params.toeTiltDeg - leg.thetaH / RAD - 1); if (least < (joint.minDeg ?? 0)) joint.minDeg = Math.max(-30, least); }
  for (const leg of legs) Object.assign(bones.get(leg.hip)!.joint, { swayMinM: -0.12, swayMaxM: 0.12 });
  const rootJoint = bones.get(rootId)!.joint as { swayMinM?: number; swayMaxM?: number };
  const swayLimit = params.swayLimitM ?? 0.08;
  rootJoint.swayMinM = Math.min(rootJoint.swayMinM ?? 0, -swayLimit);
  rootJoint.swayMaxM = Math.max(rootJoint.swayMaxM ?? 0, swayLimit);

  const spans = (anchor: string, from: number, to: number): ContactSpan[] => { const a = round(mod(from, T), 6), b = round(a + mod(to - from - 1e-9, T) + 1e-9, 6); return b <= T + 1e-9 ? [{ anchor, fromS: a, toS: Math.min(T, b) }] : [{ anchor, fromS: a, toS: T }, { anchor, fromS: 0, toS: round(b - T, 6) }]; };
  {
    const own = new Map(legs.flatMap((leg) => [[leg.heel, spans(leg.heel, leg.hs, leg.ho)], ...(leg.ff - leg.hs > 1e-6 ? [[leg.ball, spans(leg.ball, leg.ff, leg.to)] as [string, ContactSpan[]]] : [])] as [string, ContactSpan[]][]));
    const seen = new Set<string>();
    clip.contacts = clip.contacts.flatMap((span) => (!own.has(span.anchor) ? [span] : seen.has(span.anchor) ? [] : (seen.add(span.anchor), own.get(span.anchor)!)));
    const snap = (t: number): number => round(Math.min(T, Math.max(0, Math.round(t / stepS) * stepS)), 6);
    if (clip.events !== undefined) clip.events = clip.events.map((event) => {
      const target = (event as { target?: string }).target, leg = legs.find((candidate) => candidate.heel === target || candidate.ball === target);
      const t = leg === undefined || (event.kind !== "contact-on" && event.kind !== "contact-off") ? snap(event.t) : round(mod(target === leg.heel ? (event.kind === "contact-on" ? leg.hs : leg.ho) : event.kind === "contact-on" ? leg.ff : leg.to, T), 6);
      return t === event.t ? event : { ...event, t };
    }).sort((a, b) => a.t - b.t);
    if (clip.phases !== undefined) clip.phases = clip.phases.map((phase) => (snap(phase.fromS) === phase.fromS && snap(phase.toS) === phase.toS ? phase : { ...phase, fromS: snap(phase.fromS), toS: snap(phase.toS) }));
  }
  const padFrom = (leg: Leg): number => (quasi ? leg.ho : Math.max(leg.ho, Math.min(leg.other + (params.padDelayKeys ?? 2) * stepS, leg.to - stepS)));
  const padSpans = legs.flatMap((leg) => (leg.pad === null ? [] : leg.to - leg.ho > 1e-6 && leg.ff - leg.hs > 1e-6 ? spans(leg.pad, padFrom(leg), leg.to) : clip.contacts.filter((span) => span.anchor === leg.ball).map((span) => ({ ...span, anchor: leg.pad! }))));
  clip.contacts = [...clip.contacts.filter((span) => !legs.some((leg) => leg.pad === span.anchor)), ...padSpans];

  const half = params.halfWidthM ?? Math.min(0.05, Math.abs(legs[0]!.restZ)), inward = params.inwardM ?? 0.02, inwardBall = params.inwardBallM ?? 0.03;
  const inwardAt = (leg: Leg, tau: number): number => inward + (inwardBall - inward) * smoother((tau - (leg.ff - leg.hs)) / Math.max(1e-9, leg.ho - leg.ff));
  const paths = legs.map((leg) => footPath(leg, T, L, params.clearanceM ?? 0.02, params.pushOff, params.swingNode, params.toeTiltDeg === undefined ? Infinity : params.toeTiltDeg * RAD));
  const a0 = params.heelStartM ?? 0, a1 = params.flatStartM ?? 0.01, a2 = params.heelOffM ?? 0, a3 = params.toeOffM ?? 0.03;
  const along = legs.map((leg) => {
    const heelFirst = leg.ff - leg.hs > 1e-6, heelRise = leg.to - leg.ho > 1e-6;
    const share = padFrom(leg) - leg.hs, points: [number, number][] = [[0, heelFirst ? a0 : 0.3 * leg.d], ...(heelFirst ? [[leg.ff - leg.hs, a1] as [number, number]] : []), ...(heelRise ? [[leg.ho - leg.hs, leg.d + a2] as [number, number], ...(share > leg.ho - leg.hs + 1e-6 && share < leg.to - leg.hs - 1e-6 ? [[share, leg.d + a2] as [number, number]] : [])] : []), [leg.to - leg.hs, heelRise ? leg.d + a3 : 0.75 * leg.d]];
    if (quasi && heelFirst && heelRise) { const k = leg.d / 0.215, alone = mod(legs[1 - legs.indexOf(leg)]!.to - leg.hs, T); points.splice(0, points.length, [0, 0], [alone, -0.015 * k], [Math.max(alone + stepS, leg.ho - leg.hs), leg.d], [leg.other - leg.hs, leg.d + 0.04 * k], [leg.to - leg.hs, leg.d + 0.04 * k]); }
    return (tau: number): number => {
      if (tau <= points[0]![0]) return points[0]![1];
      for (let i = 1; i < points.length; i++) if (tau <= points[i]![0]) return points[i - 1]![1] + ((points[i]![1] - points[i - 1]![1]) * (tau - points[i - 1]![0])) / Math.max(1e-9, points[i]![0] - points[i - 1]![0]);
      return points[points.length - 1]![1];
    };
  });
  const weightsAt = (t: number): number[] => {
    const poses = paths.map((path) => path(t)), standing = poses.map((pose) => pose.stance);
    if (standing.filter(Boolean).length < 2) return standing.map((on) => (on ? 1 : 0));
    const lead = poses[0]!.tau < poses[1]!.tau ? 0 : 1, trail = 1 - lead;
    const w = smoother(poses[lead]!.tau / Math.max(1e-9, poses[lead]!.tau + (legs[trail]!.to - legs[trail]!.hs - poses[trail]!.tau)));
    return lead === 0 ? [w, 1 - w] : [1 - w, w];
  };
  const targetRaw = (t: number): { x: number; z: number } => {
    const w = weightsAt(t);
    let x = 0, z = 0;
    legs.forEach((leg, i) => { const pose = paths[i]!(t); x += w[i]! * (leg.xh + pose.cycle * L + along[i]!(pose.tau)); z += w[i]! * leg.side * (half - inwardAt(leg, pose.tau)); });
    return { x, z };
  };
  const FINE = 480, sigma = params.smoothS ?? 0.012;
  const kernel = (omega: number): number => Math.exp(-0.5 * omega * omega * sigma * sigma);
  const fineTimes = Array.from({ length: FINE }, (_, j) => (j * T) / FINE);
  const targetX = series(fineTimes.map((t) => targetRaw(t).x - speed * t), 0, T), targetZ = series(fineTimes.map((t) => targetRaw(t).z), 0, T);
  const target = (t: number): { x: number; z: number } => ({ x: speed * t + targetX(t, kernel) + (params.forwardM ?? 0), z: targetZ(t, kernel) });

  const subRigs = legs.map((leg) => ({ kind: asset.rig.kind, root: rootId, bones: leg.chain }) as unknown as Asset["rig"]);
  const merged = (key: ClipKey, bone: string): BoneOffset => ({ ...asset.poses.find((pose) => pose.id === key.pose)?.bones[bone], ...key.bones?.[bone] });
  const hipRel = legs.map((leg, i) => existing.map((key) => {
    const offsets = Object.fromEntries(leg.chain.map((bone) => [bone.id, bone.id === rootId ? { ...merged(key, bone.id), dz: 0 } : merged(key, bone.id)]));
    return solveChain(subRigs[i]!, offsets, { x: 0, y: 0, angleDeg: rootAngle })[leg.thigh]!.frame.o;
  }));
  const UNKNOWN: readonly (readonly ["hip" | "thigh" | "shank" | "foot", keyof BoneOffset])[] = [["thigh", "angleDeg"], ["hip", "dz"], ["shank", "angleDeg"], ["foot", "angleDeg"]];
  const limits = legs.map((leg) => UNKNOWN.map(([part, field]) => { const joint = bones.get(leg[part])!.joint; return field === "angleDeg" ? [(joint.minDeg ?? -180) + (part === "shank" ? 0 : 0), (joint.maxDeg ?? 180) - (part === "shank" ? 2 : 0)] : field === "twistDeg" ? [joint.twistMinDeg ?? -60, joint.twistMaxDeg ?? 60] : [-0.12, 0.12]; }));
  const solutions: number[][][] = legs.map((leg) => existing.map((key) => UNKNOWN.map(([part, field]) => merged(key, leg[part])[field] ?? 0)));
  const solveLeg = (i: number, k: number, pelvis: V3, start: number[]): { q: number[]; miss: number } => {
    const leg = legs[i]!, key = existing[k]!, pose = paths[i]!(times[k]!);
    const goal: V3 = [pose.ankle[0], pose.ankle[1], leg.side * half], u = rotZ(leg.flat.u, pose.theta), pitch = Math.atan2(u[1], u[0]);
    const residual = (q: number[]): number[] => {
      const offsets: Record<string, BoneOffset> = Object.fromEntries(leg.chain.map((bone) => [bone.id, bone.id === rootId ? { ...merged(key, bone.id), dz: 0 } : merged(key, bone.id)]));
      UNKNOWN.forEach(([part, field], n) => { offsets[leg[part]] = { ...offsets[leg[part]], [field]: q[n]! }; });
      const f = solveChain(subRigs[i]!, offsets, { x: pelvis[0], y: pelvis[1], z: pelvis[2], angleDeg: rootAngle })[leg.foot]!.frame;
      return [f.o[0] - goal[0], f.o[1] - goal[1], f.o[2] - goal[2], 0.3 * Math.atan2(Math.sin(Math.atan2(f.u[1], f.u[0]) - pitch), Math.cos(Math.atan2(f.u[1], f.u[0]) - pitch))];
    };
    let q = [...start], r = residual(q), size = Math.hypot(...r), lambda = 1e-9;
    for (let pass = 0; pass < 60 && size > 1e-11; pass++) {
      const jac = UNKNOWN.map((_, n) => { const probe = [...q]; probe[n]! += 1e-4; return residual(probe).map((value, m) => (value - r[m]!) / 1e-4); });
      let moved = false;
      for (let attempt = 0; attempt < 12 && !moved; attempt++) {
        const normal = UNKNOWN.map((_, a) => UNKNOWN.map((__, b) => jac[a]!.reduce((sum, value, m) => sum + value * jac[b]![m]!, 0) + (a === b ? lambda * (1e-12 + jac[a]!.reduce((sum, value) => sum + value * value, 0)) : 0)));
        const step = solveLinear(normal, UNKNOWN.map((_, a) => -jac[a]!.reduce((sum, value, m) => sum + value * r[m]!, 0)));
        const trial = q.map((value, n) => Math.max(limits[i]![n]![0]!, Math.min(limits[i]![n]![1]!, value + Math.max(-20, Math.min(20, step[n]!)))));
        const next = residual(trial), nextSize = Math.hypot(...next);
        if (nextSize < size) { q = trial; r = next; size = nextSize; lambda = Math.max(1e-12, lambda / 4); moved = true; } else lambda = Math.max(1e-6, lambda * 10);
      }
      if (!moved) break;
    }
    return { q, miss: Math.hypot(r[0]!, r[1]!, r[2]!) };
  };

  const share = params.heightShare ?? (quasi ? 1 : 0.6), harmonics = params.heightHarmonics ?? (quasi ? 6 : 2.5);
  const gravity = asset.structure.gravityMS2;
  const cart0 = (omega: number): number => kernel(omega) / (1 + (quasi ? 0 : (bones.get(rootId)!.y || 1) / gravity) * omega * omega);
  let px = times.map((t) => speed * t + targetX(t, cart0) + (params.forwardM ?? 0)), pz = times.map((t) => targetZ(t, cart0)), py = times.map(() => 0);
  const keysNow = existing.map((key) => ({ ...key, bones: { ...key.bones } as Record<string, BoneOffset> }));
  const snapshot = (): Asset => ({ ...asset, clips: asset.clips.map((candidate) => (candidate.id === clipId ? { ...clip, keys: closed ? [...keysNow, { ...clip.keys[clip.keys.length - 1]!, bones: { ...keysNow[0]!.bones } }] : keysNow.map((key) => ({ ...key })) } : candidate)) }) as Asset;
  let where = "";
  const place = (): number => {
    const env = times.map((t, k) => Math.min(...legs.map((leg, i) => { const pose = paths[i]!(t), hip = hipRel[i]![k]!; const flat = leg.reach * leg.reach - (px[k]! + hip[0] - pose.ankle[0]) ** 2; return pose.ankle[1] + Math.sqrt(Math.max(1e-4, flat)) - hip[1]; })));
    const smooth = series(env, times[0]!, T), cut = (omega: number): number => (omega <= (2 * Math.PI * harmonics) / T + 1e-9 ? 1 : 0);
    const bounce = params.bounce ?? [0, 0];
    const shape = times.map((t) => share * smooth(t, cut) - bounce[0]! * Math.cos((8 * Math.PI * (t - bounce[1]!)) / T));
    py = shape.map((value) => value + Math.min(...env.map((limit, k) => limit - shape[k]!)) - 0.002 - (params.heightDropM ?? 0));
    let worst = 0;
    where = "";
    legs.forEach((leg, i) => {
      for (let k = 0; k < N; k++) {
        const solved = solveLeg(i, k, [px[k]!, py[k]!, pz[k]!], solutions[i]![k]!);
        const again = k > 0 && solved.miss > 1e-7 ? solveLeg(i, k, [px[k]!, py[k]!, pz[k]!], solutions[i]![k - 1]!) : solved;
        const best = again.miss < solved.miss ? again : solved;
        solutions[i]![k] = best.q;
        if (best.miss > worst) { worst = best.miss; where = `${leg.foot}@${times[k]!.toFixed(3)} q ${best.q.map((value) => value.toFixed(1)).join("/")}`; }
        const pose = paths[i]!(times[k]!), own = keysNow[k]!.bones;
        UNKNOWN.forEach(([part, field], n) => { own[leg[part]] = { ...own[leg[part]], [field]: round(best.q[n]!) }; });
        if (leg.toe !== null) own[leg.toe] = { ...own[leg.toe], angleDeg: round(Math.max(bones.get(leg.toe)!.joint.minDeg ?? 0, Math.min(bones.get(leg.toe)!.joint.maxDeg ?? 90, leg.toeFlatDeg + pose.toe / RAD))) };
      }
    });
    for (let k = 0; k < N; k++) keysNow[k]!.bones[rootId] = { ...keysNow[k]!.bones[rootId], dz: round(pz[k]!, 6) };
    return worst;
  };
  const offsets = [stepS / 2];
  const shiftOf = (m: ReturnType<typeof measure>): number => {
    const found = legs.map((leg, i) => ({ leg, pose: paths[i]!(m.t) })).filter(({ pose }) => pose.stance).sort((a, b) => b.pose.tau - a.pose.tau)[0];
    if (found === undefined) return 0;
    const planted = found.pose.tau >= found.leg.ff - found.leg.hs ? found.leg.ball : found.leg.heel;
    return m.state.anchors[planted]!.at.x - (planted === found.leg.ball ? found.pose.ball[0] : found.pose.heel[0]);
  };
  let best = { score: Infinity, pass: -1, px: [] as number[], pz: [] as number[] };
  let height = 1, verdict = { failing: -1, instants: 0, worst: 0, force: 0 };
  const judge = (subject: Asset, list: boolean): { failing: number; instants: number; worst: number; force: number } => {
    const instants = momentInstants(subject.clips.find((candidate) => candidate.id === clipId)!, samples);
    let failing = 0, count = 0, worst = 0;
    for (const t of instants) {
      const m = measure(subject, clipId, t);
      if (m.balance === null) continue;
      count++;
      worst = Math.max(worst, m.balance.normNm);
      if (m.balance.cause !== undefined) failing++;
      if (list) { const shift = shiftOf(m), goal = target(t); say(`  ${m.balance.cause ? "fail" : "ok  "} ${t.toFixed(4)} [${m.state.contacts.join(" ")}] cop ${((m.cop.x - shift) * 1000).toFixed(1)}/${(m.cop.z * 1000).toFixed(1)} target ${(goal.x * 1000).toFixed(1)}/${(goal.z * 1000).toFixed(1)} mm, yaw ${m.yawNm.toFixed(1)} N·m, N ${m.normalN.toFixed(0)} N, shortfall ${m.balance.normNm.toFixed(2)}${m.balance.cause ? ` ${m.balance.cause}` : ""}`); }
    }
    const unbalanced = balanceProblems(subject, subject.clips.find((candidate) => candidate.id === clipId)!, balanceInstants(subject.clips.find((candidate) => candidate.id === clipId)!, samples));
    if (list) for (const line of unbalanced.slice(0, 12)) say(`  force ${line}`);
    return { failing, instants: count, worst, force: unbalanced.length };
  };
  for (let pass = 0; pass <= iterations; pass++) {
    const miss = place();
    const subject = snapshot();
    const sets = offsets.map((offset) => { const taken = times.map((t) => measure(subject, clipId, t + offset)), moved = taken.map(shiftOf); return { offset, taken, moved, ex: taken.map((m, k) => target(m.t).x - (m.cop.x - moved[k]!)), ez: taken.map((m) => target(m.t).z - m.cop.z) }; });
    const measured = sets.flatMap((set) => set.taken), shifts = sets.flatMap((set) => set.moved), ex = sets.flatMap((set) => set.ex), ez = sets.flatMap((set) => set.ez);
    height = measured.reduce((sum, m) => sum + m.com.y, 0) / measured.length;
    const cart = (omega: number): number => { const half = (omega * stepS) / 2, lever = quasi ? 0 : height / gravity, smooth = 1 + lever * omega * omega, keyed = (9 * Math.cos(half) - Math.cos(3 * half)) / 8 + (lever * (Math.cos(half) - Math.cos(3 * half))) / (stepS * stepS); return keyed / (keyed * keyed + (0.2 * smooth) ** 2); };
    verdict = judge(subject, false);
    say(`pass ${pass}: foot miss ${(miss * 1000).toFixed(3)} mm${miss > 1e-6 ? ` (${where})` : ""}, pelvis height ${(Math.min(...py) * 1000).toFixed(0)}..${(Math.max(...py) * 1000).toFixed(0)} mm, sway ${(Math.min(...pz) * 1000).toFixed(1)}..${(Math.max(...pz) * 1000).toFixed(1)} mm, cop error ahead ${(Math.max(...ex.map(Math.abs)) * 1000).toFixed(1)} mm sideways ${(Math.max(...ez.map(Math.abs)) * 1000).toFixed(1)} mm, plant spread ${((Math.max(...shifts) - Math.min(...shifts)) * 1000).toFixed(3)} mm, normal force ${Math.min(...measured.map((m) => m.normalN)).toFixed(0)}..${Math.max(...measured.map((m) => m.normalN)).toFixed(0)} N, yaw up to ${Math.max(...measured.map((m) => Math.abs(m.yawNm))).toFixed(1)} N·m, rule failing ${verdict.failing}/${verdict.instants} worst ${verdict.worst.toFixed(2)} N·m, forces unbalanced at ${verdict.force} instants`);
    const off = Math.max(...ex.map(Math.abs), ...ez.map(Math.abs)), score = (verdict.failing + verdict.force) * 1e3 + verdict.worst + off;
    if (score < best.score) best = { score, pass, px: [...px], pz: [...pz] };
    if (pass === iterations || (verdict.failing === 0 && verdict.force === 0 && off < 0.004)) break;
    const gain = params.gain ?? 1;
    const fixes = sets.map((set) => ({ x: series(set.ex, times[0]! + set.offset, T), z: series(set.ez, times[0]! + set.offset, T) }));
    px = px.map((value, k) => value + (gain * fixes.reduce((sum, fix) => sum + fix.x(times[k]!, cart), 0)) / fixes.length);
    pz = pz.map((value, k) => Math.max(-swayLimit, Math.min(swayLimit, value + (gain * fixes.reduce((sum, fix) => sum + fix.z(times[k]!, cart), 0)) / fixes.length)));
  }
  let missed = 0;
  if (best.pass >= 0 && best.score < Infinity) { px = best.px; pz = best.pz; missed = place(); say(`kept pass ${best.pass}, foot miss ${(missed * 1000).toFixed(3)} mm`); }
  const final = snapshot();
  const advance = (() => {
    const before = evaluate(final, { kind: "clip", clip: clipId, timeS: T - 1e-7 }).root.x, start = evaluate(final, { kind: "clip", clip: clipId, timeS: 0 }).root.x;
    return round(before - start, 9);
  })();
  clip.keys = final.clips.find((candidate) => candidate.id === clipId)!.keys;
  clip.advanceM = advance;
  const result = judge(asset, true);
  const top = momentInstants(clip as Clip, samples).map((t) => measure(asset, clipId, t)).filter((m) => m.balance !== null).sort((a, b) => Math.abs(b.yawNm) - Math.abs(a.yawNm))[0];
  if (top !== undefined) {
    const structure = solveStructure(top.state);
    const parts = [...structure.inertialForces, ...structure.applied].map((f) => ({ id: f.id, yaw: (f.z - top.cop.z) * f.fxN - (f.at.x - top.cop.x) * f.fzN + f.myNm, fx: f.fxN, fz: f.fzN, z: f.z })).sort((a, b) => Math.abs(b.yaw) - Math.abs(a.yaw)).slice(0, 9);
    say(`largest yaw ${top.yawNm.toFixed(1)} N·m at ${top.t.toFixed(4)} s, cop z ${(top.cop.z * 1000).toFixed(0)} mm: ${parts.map((part) => `${part.id} ${part.yaw.toFixed(1)} (fx ${part.fx.toFixed(0)} fz ${part.fz.toFixed(0)} z ${(part.z * 1000).toFixed(0)})`).join(", ")}`);
  }
  say(`${asset.id} ${clipId}: advance ${advance} m per cycle (was ${L}), rule failing ${result.failing}/${result.instants}, worst ${result.worst.toFixed(2)} N·m, forces unbalanced at ${result.force} instants`);
  const drawnIn = Math.max(...solutions.flat().map((q) => Math.abs(q[1]!))), hipSway = Math.ceil(drawnIn * 100 + 0.5) / 100;
  for (const leg of legs) { const joint = bones.get(leg.hip)!.joint as { swayMinM?: number; swayMaxM?: number }; joint.swayMinM = -hipSway; joint.swayMaxM = hipSway; }
  say(`legs drawn in up to ${(drawnIn * 1000).toFixed(1)} mm at a half step width of ${(half * 1000).toFixed(0)} mm (sideways channel of the hips ±${hipSway} m)`);
  return { ...result, missM: missed, legBones: legs.flatMap((leg) => [leg.thigh, leg.shank, leg.foot]), toes: legs.flatMap((leg) => (leg.toe === null ? [] : [leg.toe])) };
}

if (import.meta.main) {
  const { values } = parseArgs({ options: { asset: { type: "string" }, clip: { type: "string" }, file: { type: "string" }, out: { type: "string" }, params: { type: "string" }, iterations: { type: "string", default: "14" }, samples: { type: "string", default: "9" } } });
  const path = values.file ?? (await assetPathsFromFiles(DEFAULT_CATALOG_ROOT)).find((entry) => entry.folder === values.asset)!.path;
  const text = readFileSync(path, "utf8"), document = JSON.parse(text) as AssetDocument;
  let next = structuredClone(document);
  const given = JSON.parse(values.params ?? "{}") as Record<string, GaitParams> | GaitParams;
  const known = new Set(validateAsset(document.asset).filter((issue) => issue.code === "lateral-ambiguous").map((issue) => String(issue.data?.bone)));
  let drawn: GaitParams = {}, reached: ReturnType<typeof keyGait>[] = [];
  for (let turn = 0; turn < 8; turn++) {
    next = structuredClone(document);
    const results = (reached = values.clip!.split(",").map((clip) => keyGait(next.asset, clip, { ...(((given as Record<string, GaitParams>)[clip] ?? given) as GaitParams), ...drawn }, Number(values.iterations), Number(values.samples), (line) => console.log(line))));
    const issues = validateAsset(next.asset).filter((issue) => issue.code === "lateral-ambiguous" && !known.has(String(issue.data?.bone)));
    if (issues.length === 0) { console.log(`drawings: no flat shape is turned further than it prints${Object.keys(drawn).length > 0 ? ` with ${JSON.stringify(drawn)}` : ""}`); break; }
    let toeTilt = drawn.toeTiltDeg;
    for (const issue of issues) {
      const data = issue.data as { bone: string; bands: readonly string[]; thetaMaxDeg: number; errorMm: number };
      const allowed = Math.asin((Math.sin(data.thetaMaxDeg * RAD) * 0.2) / data.errorMm) / RAD;
      console.log(`drawings: ${data.bone} turns ${data.thetaMaxDeg} deg in ${data.bands.join(", ")} and prints ${data.errorMm} mm wrong: at most ${allowed.toFixed(2)} deg`);
      if (results[0]!.toes.includes(data.bone) && data.bands.some((band) => band.endsWith("plan"))) toeTilt = Math.min(toeTilt ?? 90, drawn.toeTiltDeg === undefined ? 0.85 * allowed : (drawn.toeTiltDeg * 0.9 * allowed) / data.thetaMaxDeg);
      else console.log(`drawings: the gait cannot help ${data.bone}`);
    }
    const before = JSON.stringify(drawn);
    drawn = toeTilt === undefined ? {} : { toeTiltDeg: round2(toeTilt) };
    if (JSON.stringify(drawn) === before) { console.log("drawings: the gait has no further answer"); break; }
    console.log(`drawings: keying again with ${JSON.stringify(drawn)}`);
  }
  if (reached.some((result) => result.missM > 5e-5)) { console.log("REFUSED: a foot does not reach its place (joint limit or leg length); no candidate is written"); process.exit(2); }
  if (values.out) {
    const unit = /^\{\n( +)"/.exec(text)?.[1]!.length ?? 0;
    const out = applyEdits(text, textEdits(text, unit, document, next, []), next);
    writeFileSync(values.out, out);
    console.log(`candidate ${values.out} (${out.length - text.length} characters more)`);
  }
}

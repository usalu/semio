/** 🦿️ The tools a gait is keyed by hand with, shared by the keyers of this folder (one per person, each with its own hand-set numbers): the forward kinematics of the engine itself (`solveChain`), a Newton solve that turns stated foot, hand and pelvis placements into joint angles, the smooth profiles the placements follow, the stance and swing of one foot, the trial copy of a catalog file with one clip re-keyed, and the measure of that copy (force balance on the fine grid, sliding of planted anchors, knee flexion). Nothing here writes a catalog file.
 *
 * Why a gait keyed this way has no force excess: the engine holds the earliest planted contact anchor still and puts the lowest contact on the ground, so the pelvis path is what the joint angles give. A foot turns about its heel from strike to flat and about its ball from heel-off to toe-off, and the profiles reach every change of the pivot with no angular speed, so the root path has no step in speed there; heel and ball are in contact together only while the foot is exactly flat (flat keys around both ends of the overlap).
 *
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts — planted root motion, `smooth` keys
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts — the check the copy has to pass
 * @see https://doi.org/10.1523/JNEUROSCI.05-07-01688.1985 — the minimum-jerk profile (Flash and Hogan) */
import { readFileSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { apply, solveChain } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

/** 📐️ Joint angle offsets in degrees by bone. */
export type Angles = Record<string, number>;

/** 📍️ A point of the sagittal plane in metres. */
export type At = { readonly x: number; readonly y: number };

/** 🌊️ The minimum-jerk profile from 0 to 1: no speed and no acceleration at both ends. */
export const minJerk = (u: number): number => {
  const c = Math.min(Math.max(u, 0), 1);
  return c * c * c * (10 - 15 * c + 6 * c * c);
};

/** ⛰️ A lift from 0 over 1 back to 0 with no speed and no acceleration at both ends. */
export const bump = (u: number): number => {
  const c = Math.min(Math.max(u, 0), 1);
  return 64 * c * c * c * (1 - c) * (1 - c) * (1 - c);
};

/** 🔢️ A number rounded to the decimals a key states. */
export const round = (value: number, decimals = 5): number => {
  const rounded = Number(value.toFixed(decimals));
  return rounded === 0 ? 0 : rounded;
};

/** 🧍️ The body of an asset in the frame of its root, posed by a base pose and angle offsets on top of it. */
export type Body = {
  readonly asset: any;
  readonly base: Angles;
  readonly anchor: (angles: Angles, id: string) => At;
  readonly origin: (angles: Angles, bone: string) => At;
  readonly angleDeg: (angles: Angles, bone: string) => number;
};

/** 🧍️ The body of the asset as its named pose places it; `angles` passed to its functions replace the pose's angle of a bone. */
export function bodyOf(asset: any, poseId: string): Body {
  const pose = asset.poses.find((p: any) => p.id === poseId);
  const base: Angles = Object.fromEntries(Object.entries(pose.bones).map(([id, offset]: [string, any]) => [id, offset.angleDeg ?? 0]));
  const frames = (angles: Angles) => solveChain(asset.rig, Object.fromEntries(asset.rig.bones.map((bone: any) => [bone.id, { ...pose.bones[bone.id], ...(angles[bone.id] === undefined ? {} : { angleDeg: angles[bone.id] }) }])), { x: 0, y: 0, angleDeg: pose.root?.angleDeg ?? 0 });
  return {
    asset,
    base,
    anchor: (angles, id) => {
      const anchor = asset.anchors.find((a: any) => a.id === id);
      const solved = frames(angles)[anchor.bone]!;
      const flat = apply(solved.affine, anchor.x, anchor.y);
      return { x: flat.x + (anchor.z ?? 0) * solved.frame.w[0], y: flat.y + (anchor.z ?? 0) * solved.frame.w[1] };
    },
    origin: (angles, bone) => apply(frames(angles)[bone]!.affine, 0, 0),
    angleDeg: (angles, bone) => {
      const affine = frames(angles)[bone]!.affine;
      return (Math.atan2(affine[1], affine[0]) * 180) / Math.PI;
    },
  };
}

/** 🎯️ The angles of `bones` that make every residual vanish (Newton with a numeric Jacobian, steps limited to 15°), started at `guess`; throws when it does not converge, so a placement out of reach is never keyed. */
export function solve(bones: readonly string[], guess: Angles, residual: (angles: Angles) => number[], label = ""): Angles {
  let angles = { ...guess };
  for (let iteration = 0; iteration < 60; iteration++) {
    const f = residual(angles);
    if (Math.hypot(...f) < 1e-11) return angles;
    const jacobian = bones.map((bone) => {
      const d = 1e-4;
      const plus = residual({ ...angles, [bone]: angles[bone]! + d });
      const minus = residual({ ...angles, [bone]: angles[bone]! - d });
      return plus.map((value, i) => (value - minus[i]!) / (2 * d));
    });
    const n = bones.length;
    const m = Array.from({ length: n }, (_, row) => [...Array.from({ length: n }, (_, column) => jacobian[column]![row]!), -f[row]!]);
    for (let column = 0; column < n; column++) {
      let pivot = column;
      for (let row = column + 1; row < n; row++) if (Math.abs(m[row]![column]!) > Math.abs(m[pivot]![column]!)) pivot = row;
      [m[column], m[pivot]] = [m[pivot]!, m[column]!];
      if (Math.abs(m[column]![column]!) < 1e-14) throw new Error(`singular placement ${label}`);
      for (let row = 0; row < n; row++) {
        if (row === column) continue;
        const factor = m[row]![column]! / m[column]![column]!;
        for (let k = column; k <= n; k++) m[row]![k]! -= factor * m[column]![k]!;
      }
    }
    const step = m.map((row, i) => row[n]! / row[i]!);
    const scale = Math.min(1, 15 / Math.max(...step.map(Math.abs)));
    angles = { ...angles };
    bones.forEach((bone, i) => (angles[bone] = angles[bone]! + scale * step[i]!));
  }
  throw new Error(`no convergence ${label}: residual ${residual(angles).map((value) => value.toExponential(2)).join(", ")}`);
}

/** 🦵️ The bones and contact anchors of one leg. */
export type Leg = { readonly thigh: string; readonly shank: string; readonly foot: string; readonly toe: string; readonly heel: string; readonly ball: string };

/** 👣️ The hand-set numbers of one walking cycle: times in seconds from the heel strike of a foot, lengths in metres, angles in degrees. `flatS` is when the foot has turned about its heel to the ground, `riseS` when it starts to turn about its ball, `toeOffS` when the ball leaves; the swing lasts to `durationS`. `strikeDeg` is the toe-up angle at heel strike, `pushDeg` the heel-up angle at toe-off, `clearanceM` the lift of the ball in mid swing, `leadM` how far the heel strikes ahead of the root, `strideM` the advance of one cycle. */
export type Stride = { readonly durationS: number; readonly strideM: number; readonly leadM: number; readonly flatS: number; readonly riseS: number; readonly toeOffS: number; readonly strikeDeg: number; readonly pushDeg: number; readonly clearanceM: number; readonly toeHoldS: number };

/** 🦶️ Where one foot is at a time: the anchor that is placed, its place in the world, the world angle of the foot and the angle of the toe joint. */
export type Footing = { readonly pivot: "heel" | "ball"; readonly at: At; readonly footDeg: number; readonly toeDeg: number };

/** 🦶️ The foot of a leg whose heel strikes at `phaseS` (0 for the leading leg, half a cycle for the other) at the absolute time `timeS`: on the heel turning down to flat, flat, on the ball turning up to toe-off, then swinging on a minimum-jerk path with a lift to the next heel strike. `flatDeg` is the world angle of the flat foot and `heelToBall` the vector from heel to ball in the frame of the foot. */
export function footing(stride: Stride, phaseS: number, timeS: number, flatDeg: number, heelToBall: At): Footing {
  const cycle = Math.floor((timeS - phaseS) / stride.durationS + 1e-9);
  const s = timeS - phaseS - cycle * stride.durationS;
  const heelX = stride.leadM + (stride.strideM * phaseS) / stride.durationS + cycle * stride.strideM;
  const turned = (deg: number): At => {
    const rad = (deg * Math.PI) / 180;
    return { x: heelToBall.x * Math.cos(rad) - heelToBall.y * Math.sin(rad), y: heelToBall.x * Math.sin(rad) + heelToBall.y * Math.cos(rad) };
  };
  const span = turned(flatDeg).x;
  if (s <= stride.flatS) return { pivot: "heel", at: { x: heelX, y: 0 }, footDeg: flatDeg + stride.strikeDeg * (1 - minJerk(s / stride.flatS)), toeDeg: 0 };
  if (s <= stride.riseS) return { pivot: "heel", at: { x: heelX, y: 0 }, footDeg: flatDeg, toeDeg: 0 };
  if (s <= stride.toeOffS) {
    const up = stride.pushDeg * minJerk((s - stride.riseS) / (stride.toeOffS - stride.riseS));
    return { pivot: "ball", at: { x: heelX + span, y: 0 }, footDeg: flatDeg - up, toeDeg: up };
  }
  const u = (s - stride.toeOffS) / (stride.durationS - stride.toeOffS);
  const strike = turned(flatDeg + stride.strikeDeg);
  const from: At = { x: heelX + span, y: 0 };
  const to: At = { x: heelX + stride.strideM + strike.x, y: strike.y };
  const w = minJerk(u);
  return { pivot: "ball", at: { x: from.x + (to.x - from.x) * w, y: from.y + (to.y - from.y) * w + stride.clearanceM * bump(u) }, footDeg: flatDeg - stride.pushDeg + (stride.pushDeg + stride.strikeDeg) * w, toeDeg: stride.pushDeg * (1 - minJerk((s - stride.toeOffS) / stride.toeHoldS)) };
}

/** 🦵️ The thigh, shank, foot and toe angles that put the foot of a leg where `foot` says, seen from a root at `root`; `guess` starts the solve (the previous key). The foot angle is stated so that the sum of the three joint angles is the same number for every flat key. */
export function legAngles(body: Body, leg: Leg, foot: Footing, root: At, guess: Angles): Angles {
  const target: At = { x: foot.at.x - root.x, y: foot.at.y - root.y };
  const anchor = foot.pivot === "heel" ? leg.heel : leg.ball;
  const wrap = (deg: number): number => deg - 360 * Math.round(deg / 360);
  const solved = solve([leg.thigh, leg.shank, leg.foot], guess, (angles) => {
    const at = body.anchor({ ...angles, [leg.toe]: 0 }, anchor);
    return [at.x - target.x, at.y - target.y, (wrap(body.angleDeg(angles, leg.foot) - foot.footDeg) * Math.PI) / 180 / 5];
  }, `${anchor} at ${target.x.toFixed(4)}, ${target.y.toFixed(4)}`);
  const thigh = round(solved[leg.thigh]!);
  const shank = round(solved[leg.shank]!);
  const sum = round(solved[leg.thigh]! + solved[leg.shank]! + solved[leg.foot]!);
  return { ...guess, [leg.thigh]: thigh, [leg.shank]: shank, [leg.foot]: round(sum - thigh - shank), [leg.toe]: round(foot.toeDeg) };
}

/** 📄️ A catalog file read for a trial copy: its text, its document and the first sixteen digits of its digest. */
export type Read = { readonly file: string; readonly text: string; readonly doc: { asset: any }; readonly digest: string; readonly indent: number };

/** 📖️ Reads a catalog file and proves that writing its document back with its indent (two spaces or one) gives the same bytes, so a trial copy differs from it only where it was edited. */
export function read(file: string): Read {
  const text = readFileSync(file, "utf8");
  const doc = JSON.parse(text);
  const indent = [2, 1].find((width) => `${JSON.stringify(doc, null, width)}\n` === text);
  if (indent === undefined) throw new Error(`${file} is not written as JSON.stringify(doc, null, 2 or 1): a trial copy would reformat it`);
  return { file, text, doc, digest: createHash("sha256").update(readFileSync(file)).digest("hex").slice(0, 16), indent };
}

/** 💾️ Writes the trial copy `<out>` with the digest of its base in `<out without .json>.base`, after proving that the asset differs from the base only in the named top-level members and, inside `clips`, only in the named clips. */
export function writeTrial(base: Read, asset: any, out: string, allowed: { readonly members: readonly string[]; readonly clips: readonly string[] }): void {
  const before = JSON.parse(base.text).asset;
  for (const key of new Set([...Object.keys(before), ...Object.keys(asset)])) {
    if (key === "clips") continue;
    if (!allowed.members.includes(key) && JSON.stringify(before[key]) !== JSON.stringify(asset[key])) throw new Error(`member "${key}" changed`);
  }
  if (before.clips.length !== asset.clips.length) throw new Error("clip count changed");
  before.clips.forEach((clip: any, i: number) => {
    if (clip.id !== asset.clips[i].id) throw new Error("clip order changed");
    if (!allowed.clips.includes(clip.id) && JSON.stringify(clip) !== JSON.stringify(asset.clips[i])) throw new Error(`clip "${clip.id}" changed`);
  });
  writeFileSync(out, `${JSON.stringify({ ...base.doc, asset }, null, base.indent)}\n`);
  writeFileSync(out.replace(/\.json$/, ".base"), `${base.digest}\n`);
}

/** ⏱️ The times the force balance of a clip is measured at: every key, contact, phase and event time and the midpoints between them. */
export function fineTimes(clip: any): number[] {
  const marks = [0, clip.durationS, ...clip.keys.map((k: any) => k.t), ...clip.contacts.flatMap((s: any) => [s.fromS, s.toS]), ...clip.phases.flatMap((p: any) => [p.fromS, p.toS]), ...(clip.events ?? []).map((e: any) => e.t)].filter((t: number) => t >= 0 && t <= clip.durationS);
  const sorted = [...new Set(marks)].sort((a, b) => a - b);
  return sorted.flatMap((t, i) => (i === 0 ? [t] : [(sorted[i - 1]! + t) / 2, t]));
}

/** 🩺️ The measure of a clip of an asset in memory, printed: the advance of the planted root over one cycle, per grid (9, 17, 33 evenly spaced times, the fine times and 481 evenly spaced times) the times above the tolerance of the check CLI, the largest d'Alembert sums, the largest share of the friction the active contacts can hold and the smallest total normal reaction; the largest drift of every contact anchor while it is in contact (sliding) and its lowest height; and the range of the named joint angles over 481 times. */
export function measure(asset: any, clipId: string, joints: readonly string[] = []): { readonly above: number; readonly advanceM: number } {
  const clip = asset.clips.find((c: any) => c.id === clipId);
  const x = (timeS: number): number => (evaluate(asset, { kind: "clip", clip: clipId, timeS } as any) as any).root.x;
  const advanceM = clip.rootMotion === "plant" ? x(clip.durationS - 1e-9) + (x(clip.durationS - 1e-9) - x(clip.durationS - 2e-9)) - x(0) : 0;
  console.log(`${asset.id} ${clipId}: planted advance of one cycle ${advanceM.toFixed(9)} m, stated ${clip.advanceM}`);
  let total = 0;
  const even = (count: number): number[] => Array.from({ length: count }, (_, i) => (clip.durationS * i) / (count - 1));
  for (const [name, times] of [["9", even(9)], ["17", even(17)], ["33", even(33)], ["fine", fineTimes(clip)], ["481", even(481)]] as const) {
    const above: string[] = [];
    let [fx, fy, share, normal] = [0, 0, 0, Number.POSITIVE_INFINITY];
    for (const timeS of times) {
      const state = evaluate(asset, { kind: "clip", clip: clipId, timeS } as any) as any;
      const s = solveStructure(state) as any;
      const tolerance = Math.max(1e-6, s.totalMassKg * s.gravityMS2 * 1e-6);
      const active = s.reactions.filter((r: any) => r.active);
      const flight = clip.phases.some((p: any) => p.id === state.phase && p.ballistic === true);
      if (active.length ? Math.abs(s.residual.fxN) > tolerance || Math.abs(s.residual.fyN) > tolerance : !flight) above.push(`${timeS.toFixed(4)}:${s.residual.fxN.toFixed(1)},${s.residual.fyN.toFixed(1)}`);
      fx = Math.max(fx, Math.abs(s.inertialForces.reduce((sum: number, f: any) => sum + f.fxN, 0)));
      fy = Math.max(fy, Math.abs(s.inertialForces.reduce((sum: number, f: any) => sum + f.fyN, 0)));
      const hold = active.reduce((sum: number, r: any) => sum + (asset.anchors.find((a: any) => a.id === r.anchor).frictionCoefficient ?? 0.6) * Math.max(r.fyN, 0), 0);
      share = Math.max(share, hold > 0 ? Math.abs(active.reduce((sum: number, r: any) => sum + r.fxN, 0)) / hold : 0);
      normal = Math.min(normal, active.reduce((sum: number, r: any) => sum + r.fyN, 0));
    }
    total += name === "481" ? 0 : above.length;
    console.log(`  ${name}: ${above.length} of ${times.length} above${above.length ? ` (${above.slice(0, 8).join(" ")})` : ""}; inertia at most ${fx.toFixed(0)} N along, ${fy.toFixed(0)} N up; friction used at most ${(share * 100).toFixed(0)} %; normal at least ${normal.toFixed(0)} N`);
  }
  const ranges: Record<string, [number, number]> = Object.fromEntries(joints.map((joint) => [joint, [Number.POSITIVE_INFINITY, Number.NEGATIVE_INFINITY]]));
  const spans: Record<string, { x: number; low: number; high: number; ground: number; lift: number }[]> = {};
  let previous: readonly string[] = [];
  for (const timeS of even(481).slice(0, -1)) {
    const state = evaluate(asset, { kind: "clip", clip: clipId, timeS } as any) as any;
    for (const id of state.contacts as string[]) {
      const at = state.anchors[id].at;
      if (!previous.includes(id)) (spans[id] ??= []).push({ x: at.x, low: 0, high: 0, ground: at.y, lift: at.y });
      const span = spans[id]![spans[id]!.length - 1]!;
      span.low = Math.min(span.low, at.x - span.x);
      span.high = Math.max(span.high, at.x - span.x);
      span.ground = Math.min(span.ground, at.y);
      span.lift = Math.max(span.lift, at.y);
    }
    previous = state.contacts;
    for (const joint of joints) ranges[joint] = [Math.min(ranges[joint]![0], state.bones[joint].offset.angleDeg), Math.max(ranges[joint]![1], state.bones[joint].offset.angleDeg)];
  }
  for (const [id, list] of Object.entries(spans)) console.log(`  ${id}: ${list.map((span) => `slides ${(span.low * 1000).toFixed(3)} to ${(span.high * 1000).toFixed(3)} mm, height ${(span.ground * 1000).toFixed(3)} to ${(span.lift * 1000).toFixed(3)} mm`).join("; ")}`);
  for (const joint of joints) console.log(`  ${joint}: ${ranges[joint]![0].toFixed(2)}° to ${ranges[joint]![1].toFixed(2)}°`);
  return { above: total, advanceM };
}

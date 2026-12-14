/** 👣️ The heel-to-toe walk of a person who pulls or pushes something on wheels, keyed by hand numbers: the pelvis runs on one smooth path (lowest in double support, highest in mid-stance), each foot turns about its heel from strike to flat, is flat, turns about its ball to toe-off and swings on a minimum-jerk path (the stance and swing of `gait.ts`), so heel and ball are in contact together only while the foot is exactly flat and the planted root has no step of speed at a change of the pivot. Trunk, arms and head keep the path the clip had; what hangs from the pelvis is put back in place at every key by `settle`.
 * @see /Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts — stance, swing and the leg solve
 * @see ./lab.ts — the bench */
import { bodyOf, footing, legAngles, type Angles, type Stride } from "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts";
import type { Bench } from "./lab.ts";

type Offsets = ReturnType<Bench["was"]>;
type Root = { readonly x: number; readonly y: number; readonly angleDeg: number };
/** 🧮️ The hand-set numbers of one walk: the stride, when the ball meets the floor and the heel leaves it, the key step, the pelvis path (mean height under standing, half rise, time of the highest point, half run ahead and behind the mean, time of the fastest point), the pose of the keys and the old times of contacts, phases and events with their new ones. */
export type Plan = { readonly stride: Stride; readonly ballOnS: number; readonly heelOffS: number; readonly stepS: number; readonly pelvis: { readonly meanM: number; readonly bobM: number; readonly highS: number; readonly swayM: number; readonly fastS: number }; readonly pose: string; readonly moved: Readonly<Record<string, number>> };

/** 🎯️ Changes the named channels of `offsets` in place until every residual vanishes (Newton with a numeric Jacobian, steps limited to 5° and 50 mm); throws when it does not converge. */
export function settle(offsets: Offsets, unknowns: readonly (readonly [string, "angleDeg" | "dx" | "dy"])[], residual: () => number[]): void {
  const n = unknowns.length;
  for (let iteration = 0; iteration < 50; iteration++) {
    const f = residual();
    if (Math.hypot(...f) < 1e-11) return;
    const columns = unknowns.map(([bone, channel]) => {
      const d = 1e-5;
      const was = offsets[bone]![channel];
      offsets[bone]![channel] = was + d;
      const plus = residual();
      offsets[bone]![channel] = was - d;
      const minus = residual();
      offsets[bone]![channel] = was;
      return plus.map((value, i) => (value - minus[i]!) / (2 * d));
    });
    const m = Array.from({ length: n }, (_, row) => [...columns.map((column) => column[row]!), -f[row]!]);
    for (let column = 0; column < n; column++) {
      let pivot = column;
      for (let row = column + 1; row < n; row++) if (Math.abs(m[row]![column]!) > Math.abs(m[pivot]![column]!)) pivot = row;
      [m[column], m[pivot]] = [m[pivot]!, m[column]!];
      if (Math.abs(m[column]![column]!) < 1e-14) throw new Error(`singular placement in step ${iteration} at ${unknowns.map(([bone, channel]) => offsets[bone]![channel].toFixed(4)).join(", ")}, residual ${f.map((value) => value.toExponential(2)).join(", ")} of ${unknowns.map(([bone, channel], i) => `${bone}.${channel} (${columns[i]!.map((value) => value.toExponential(2)).join(", ")})`).join(" and ")}`);
      for (let row = 0; row < n; row++) {
        if (row === column) continue;
        const factor = m[row]![column]! / m[column]![column]!;
        for (let k = column; k <= n; k++) m[row]![k]! -= factor * m[column]![k]!;
      }
    }
    const steps = unknowns.map(([, channel], i) => m[i]![n]! / m[i]![i]! / (channel === "angleDeg" ? 5 : 0.05));
    const scale = 1 / Math.max(1, ...steps.map(Math.abs));
    unknowns.forEach(([bone, channel], i) => (offsets[bone]![channel] += scale * steps[i]! * (channel === "angleDeg" ? 5 : 0.05)));
  }
  throw new Error(`no convergence: ${residual().map((value) => value.toExponential(2)).join(", ")}`);
}

/** 🚶️ Re-keys the clip of the bench as the walk of `plan`; `carry(t, offsets, root, was)` puts what hangs from the pelvis in place at each key (`was` are the offsets the clip had at that time, `root` the pelvis of the new walk in the world). */
export function walk({ asset, clip, before, was, key, round }: Bench, plan: Plan, carry: (timeS: number, offsets: Offsets, root: Root, was: Offsets) => void): void {
  const { stride, pelvis } = plan;
  const ball = asset.anchors.some((a: any) => a.id === "ball-l") ? "ball" : "contact";
  const legs = [
    { thigh: "thigh-l", shank: "shank-l", foot: "foot-l", toe: "toe-l", heel: "heel-l", ball: `${ball}-l`, phaseS: 0 },
    { thigh: "thigh-r", shank: "shank-r", foot: "foot-r", toe: "toe-r", heel: "heel-r", ball: `${ball}-r`, phaseS: stride.durationS / 2 },
  ];
  const body = bodyOf(asset, plan.pose);
  const anchorOf = (id: string) => asset.anchors.find((a: any) => a.id === id);
  const heelToBall = { x: anchorOf(`${ball}-l`).x - anchorOf("heel-l").x, y: anchorOf(`${ball}-l`).y - anchorOf("heel-l").y };
  const flatDeg = (-Math.atan2(heelToBall.y, heelToBall.x) * 180) / Math.PI;
  const turn = (timeS: number, zeroS: number): number => (4 * Math.PI * (timeS - zeroS)) / stride.durationS;
  const rootAt = (timeS: number): Root => ({ x: (stride.strideM * timeS) / stride.durationS + pelvis.swayM * (Math.sin(turn(timeS, pelvis.fastS)) - Math.sin(turn(0, pelvis.fastS))), y: pelvis.meanM + pelvis.bobM * Math.cos(turn(timeS, pelvis.highS)), angleDeg: asset.poses.find((p: any) => p.id === plan.pose).root?.angleDeg ?? 0 });
  const first = before.keys[0].bones;
  const last = before.keys[before.keys.length - 1];
  const guesses: Angles[] = legs.map((leg) => ({ [leg.thigh]: first[leg.thigh].angleDeg, [leg.shank]: Math.min(first[leg.shank].angleDeg, -10), [leg.foot]: first[leg.foot].angleDeg }));
  const count = Math.round(stride.durationS / plan.stepS);
  const keys = [];
  for (let k = 0; k <= count; k++) {
    const t = k === count ? stride.durationS : round(k * plan.stepS, 6);
    const then = structuredClone(was(k === count ? 0 : t));
    if (k === count && last.t >= stride.durationS) for (const [bone, stated] of Object.entries(last.bones ?? {}) as [string, Record<string, number>][]) Object.assign(then[bone]!, stated);
    const offsets = structuredClone(then);
    const root = rootAt(t);
    legs.forEach((leg, i) => {
      const angles = legAngles(body, leg, footing(stride, leg.phaseS, t, flatDeg, heelToBall), root, guesses[i]!);
      guesses[i] = { [leg.thigh]: angles[leg.thigh]!, [leg.shank]: angles[leg.shank]!, [leg.foot]: angles[leg.foot]! };
      for (const bone of [leg.thigh, leg.shank, leg.foot, leg.toe]) offsets[bone]!.angleDeg = angles[bone]!;
    });
    carry(t, offsets, root, then);
    keys.push(key(t, plan.pose, offsets));
  }
  clip.keys = keys;
  const half = stride.durationS / 2;
  clip.contacts = [
    { anchor: "heel-l", fromS: 0, toS: plan.heelOffS },
    { anchor: `${ball}-l`, fromS: plan.ballOnS, toS: stride.toeOffS },
    { anchor: "heel-r", fromS: half, toS: round(half + plan.heelOffS, 6) },
    { anchor: `${ball}-r`, fromS: stride.toeOffS, toS: stride.durationS },
    { anchor: `${ball}-r`, fromS: 0, toS: plan.ballOnS },
  ];
  const at = (t: number): number => plan.moved[String(t)] ?? t;
  clip.phases = clip.phases.map((phase: any) => ({ ...phase, fromS: at(phase.fromS), toS: at(phase.toS) }));
  clip.events = clip.events.map((event: any) => ({ ...event, t: at(event.t) }));
  clip.advanceM = stride.strideM;
}

/** 🛞️ What rolls with the walker: the contact anchor of its wheel, the two sliding joints that place it against the pelvis (up and along), its handle, the anchor of the hand that holds it, the two bones whose angles reach (two of the arm, or one of the arm and the tilt of what is held), the bones of the other arm that take the same angles when both hands hold, and whether the hand closes on the handle exactly instead of keeping the distance the clip had. */
export type Rolling = { readonly wheel: string; readonly lift: readonly [string, "dx" | "dy"]; readonly reach: readonly [string, "dx" | "dy"]; readonly handle: string; readonly grip: string; readonly arm: readonly [string, string]; readonly both?: readonly [string, string]; readonly closed?: boolean };

/** 🧲️ The `carry` of `walk` that lets the wheels roll on the ground at the steady speed of the walk while the pelvis rises, falls and runs ahead and behind: the two sliding joints take the pelvis path out, and the reaching bones turn so that the hand stays on the handle, as far from it as the clip had it at that time or exactly on it. */
export function steady({ anchor }: Bench, speedMS: number, rolling: Rolling): (timeS: number, offsets: Offsets, root: Root, was: Offsets) => void {
  let startX: number | undefined;
  return (timeS, offsets, root, was) => {
    startX ??= anchor(was, rolling.wheel, root).x - root.x;
    settle(offsets, [rolling.lift, rolling.reach], () => {
      const at = anchor(offsets, rolling.wheel, root);
      return [at.x - (startX! + speedMS * timeS), at.y];
    });
    const gap = (o: Offsets): [number, number] => [anchor(o, rolling.grip).x - anchor(o, rolling.handle).x, anchor(o, rolling.grip).y - anchor(o, rolling.handle).y];
    const [gx, gy] = rolling.closed ? [0, 0] : gap(was);
    settle(offsets, rolling.arm.map((bone) => [bone, "angleDeg"] as const), () => [gap(offsets)[0] - gx, gap(offsets)[1] - gy]);
    rolling.both?.forEach((bone, i) => (offsets[bone]!.angleDeg = offsets[rolling.arm[i]!]!.angleDeg));
  };
}

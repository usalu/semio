/** 🎹️ The centre-of-mass sway keyer: keys the sideways channel of the root joint so that the lateral place of the centre of mass is the stance target, deterministically.
 *
 * `repo tools exec bun -- <this file> --asset <id> [--clip <id>] [--limit 0.06] [--reach 1] [--step-half-width 0.07] [--feet foot-l,foot-r] [--along-limit 0.1] [--along-passes 6] [--ramp 0.1] [--samples 9] [--list] [--probe t1,t2] [--write]`
 *
 * The stance target comes from the declared contact spans, never from the solved load sharing: every foot (the bone of a contact anchor) stands for the interval its anchors are in contact; with one foot on the ground the target is the lateral place of that foot (drawn in to `--step-half-width`), in double support the mean of the two, blended by a smoother step across the overlap of the two intervals ({@link stanceWeights}). That target is the zero-moment point; the centre of mass that realises it is the inverse of the cart-table model ({@link pendulumCentre}), so the body sways by a third of the foot offset and its lateral acceleration does not push the resultant off the foot.
 * Per key the keyer opens `swayMinM`/`swayMaxM` on the root joint, finds the sway `dz` that puts the centre of mass there (clamped to the channel, so the sway never leaves the joint limits) and solves every leg (hip abduction, twist and angle, knee, foot angle and roll) by damped Gauss-Newton so that the foot keeps its place and attitude while the pelvis moves; the height of the stance foot is only held where both feet are on the ground. The request and the report are described by `./🧬️schema/🔣️.json`. Deterministic: same asset, same keys. Refuses a clip that is keyed already (the leg angles are changed in place).
 *
 * @see ../🟦️.ts — the moment rule this keyer serves
 * @see ./🧬️schema/🔣️.json — request and report schema
 * @see https://en.wikipedia.org/wiki/Levenberg%E2%80%93Marquardt_algorithm — the damped step of the leg solver */
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";
import type { Asset, AssetDocument, BoneOffset, Clip, ClipKey, ContactSpan } from "../../../../../🧬️schema/🟦️.ts";
import type { StructuralResult } from "../../../../🔗️contracts/🟦️.ts";
import { evaluate } from "../../../../🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../🏗️structure/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles, writeJsonAtomic } from "../../../📥️files/🟦️.ts";
import { measureClips, momentBalances, momentInstants, momentResidual } from "../🟦️.ts";

/** 🎛️ What the keyer needs besides the asset (schema `SwayKeyerOptions`). */
export type SwayKeyerOptions = { readonly limitM?: number; readonly reach?: number; readonly stepHalfWidthM?: number; readonly feet?: readonly string[]; readonly clip?: string; readonly alongLimitM?: number; readonly alongPasses?: number; readonly rampS?: number };

/** 📋️ One keyed key (schema `SwayKeyedKey`). */
export type SwayKeyedKey = { readonly clip: string; readonly t: number; readonly targetM: number; readonly dzM: number; readonly comZM: number; readonly footZM: readonly number[]; readonly missM: number; readonly dxM: number; readonly copErrorM: number };

/** 📋️ The keyed keys of an asset (schema `SwayKeyerReport`). */
export type SwayKeyerReport = { readonly asset: string; readonly keys: readonly SwayKeyedKey[] };

/** 🦶️ The interval of a foot, in clip time; `toS` may exceed the duration of a looping clip (the interval wraps). */
export type FootInterval = { readonly foot: string; readonly fromS: number; readonly toS: number };

/** 🧮️ The smoother step `6u⁵ − 15u⁴ + 10u³` of `u` clamped to `[0, 1]`: zero slope and curvature at both ends. */
export const smootherStep = (u: number): number => {
  const x = Math.min(1, Math.max(0, u));
  return x * x * x * (x * (6 * x - 15) + 10);
};

/** 🦶️ The intervals of every foot: the declared spans of the anchors of a foot, merged where they touch or overlap; in a looping clip a span that ends at the duration joins one that starts at 0. */
export function footIntervals(spans: readonly ContactSpan[], footOf: Readonly<Record<string, string>>, durationS: number, loop: boolean): FootInterval[] {
  const feet = [...new Set(spans.map((span) => footOf[span.anchor]!))];
  return feet.flatMap((foot) => {
    const sorted = spans.filter((span) => footOf[span.anchor] === foot).map((span) => ({ fromS: span.fromS, toS: span.toS })).sort((a, b) => a.fromS - b.fromS);
    const merged: { fromS: number; toS: number }[] = [];
    for (const span of sorted) {
      const last = merged[merged.length - 1];
      if (last !== undefined && span.fromS <= last.toS + 1e-9) last.toS = Math.max(last.toS, span.toS);
      else merged.push({ ...span });
    }
    const first = merged[0], last = merged[merged.length - 1];
    if (loop && merged.length > 1 && first!.fromS <= 1e-9 && last!.toS >= durationS - 1e-9) {
      merged.pop();
      merged[0] = { fromS: last!.fromS - durationS, toS: first!.toS };
    }
    return merged.map((interval) => ({ foot, ...interval }));
  });
}

/** ⚖️ The weight of each foot at the clip time `t`: 1 for the only foot on the ground, 0 for the others; in double support the foot that lands rises and the foot that leaves falls by {@link smootherStep} across the overlap of the two intervals. Weights sum to 1; an instant with no foot weighs all feet 0. */
export function stanceWeights(intervals: readonly FootInterval[], durationS: number, loop: boolean, t: number): Readonly<Record<string, number>> {
  const feet = [...new Set(intervals.map((interval) => interval.foot))];
  const weights: Record<string, number> = Object.fromEntries(feet.map((foot) => [foot, 0]));
  const shifts = loop ? [-durationS, 0, durationS] : [0];
  const active = new Map<string, FootInterval>();
  for (const interval of intervals)
    for (const shift of shifts) {
      const shifted = { foot: interval.foot, fromS: interval.fromS + shift, toS: interval.toS + shift };
      if (t >= shifted.fromS - 1e-9 && t <= shifted.toS + 1e-9) active.set(interval.foot, shifted);
    }
  if (active.size === 0) return weights;
  const lo = Math.max(...[...active.values()].map((interval) => interval.fromS));
  const hi = Math.min(...[...active.values()].map((interval) => interval.toS));
  const u = hi - lo > 1e-9 ? (t - lo) / (hi - lo) : 0.5;
  const rise = smootherStep(u);
  for (const [foot, interval] of active) weights[foot] = (active.size > 1 && Math.abs(interval.fromS - lo) < 1e-9 ? rise : 1) * (active.size > 1 && Math.abs(interval.toS - hi) < 1e-9 ? 1 - rise : 1);
  const sum = Object.values(weights).reduce((total, weight) => total + weight, 0);
  if (sum <= 1e-12) for (const foot of active.keys()) weights[foot] = 1 / active.size;
  else for (const foot of feet) weights[foot] = weights[foot]! / sum;
  return weights;
}

/** ⏱️ Whether the clip time `t` lies in the declared span, with the wrap of a looping clip. */
export const inSpan = (span: ContactSpan, t: number, durationS: number, loop: boolean): boolean => [0, ...(loop ? [-durationS, durationS] : [])].some((shift) => t + shift >= span.fromS - 1e-9 && t + shift <= span.toS + 1e-9);

/** 🪀️ The lateral place of the centre of mass whose zero-moment point is `zmpAt`: the cart-table model `zmp = c − (h/g) c″` solved for `c`. A looping clip is periodic; any other clip holds its first and last target for `padS` seconds beyond its ends. The target is sampled {@link PENDULUM_SAMPLES} times, every harmonic is divided by `1 + (h/g) ω²`, and the series is summed at any `t`.
 * The foot can only carry a resultant that lies inside its patch, and a body that sways with acceleration `c″` shifts the resultant by `(h/g) c″` away from the centre of mass, so the centre of mass has to swing less than the stance foot is wide. */
export function pendulumCentre(zmpAt: (t: number) => number, durationS: number, loop: boolean, heightM: number, gravityMS2: number, padS = 4): (t: number) => number {
  const span = loop ? durationS : durationS + 2 * padS, origin = loop ? 0 : -padS;
  const samples = Array.from({ length: PENDULUM_SAMPLES }, (_, j) => zmpAt(Math.min(durationS, Math.max(0, origin + (j * span) / PENDULUM_SAMPLES))));
  const harmonics = Array.from({ length: PENDULUM_SAMPLES / 2 + 1 }, (_, n) => {
    const omega = (2 * Math.PI * n) / span;
    const scale = (n === 0 || n === PENDULUM_SAMPLES / 2 ? 1 : 2) / PENDULUM_SAMPLES / (1 + (heightM / gravityMS2) * omega * omega);
    let cos = 0, sin = 0;
    samples.forEach((value, j) => { const angle = (2 * Math.PI * n * j) / PENDULUM_SAMPLES; cos += value * Math.cos(angle); sin += value * Math.sin(angle); });
    return { omega, cos: cos * scale, sin: sin * scale };
  });
  return (t) => harmonics.reduce((sum, { omega, cos, sin }, n) => sum + cos * Math.cos(omega * (t - origin)) + (n === PENDULUM_SAMPLES / 2 ? 0 : sin * Math.sin(omega * (t - origin))), 0);
}

/** 🔢️ The samples of a clip's zero-moment-point target that {@link pendulumCentre} transforms (a power of two). */
export const PENDULUM_SAMPLES = 256;

/** 🎯️ The stance target of the centre of mass, lateral: the weighted mean of the lateral places of the feet, `reach` of the way. */
export function stanceTarget(weights: Readonly<Record<string, number>>, footZ: Readonly<Record<string, number>>, reach: number): number {
  return reach * Object.entries(weights).reduce((total, [foot, weight]) => total + weight * footZ[foot]!, 0);
}

/** 🎚️ The weight of every anchor at the clip time `t`: the smoothed on or off of its declared spans, rising and falling by {@link smootherStep} across `rampS` centred on the span edges (with the wrap of a looping clip). */
export function anchorWeights(spans: readonly ContactSpan[], durationS: number, loop: boolean, rampS: number, t: number): Readonly<Record<string, number>> {
  const weights: Record<string, number> = {};
  for (const span of spans)
    for (const shift of loop ? [-durationS, 0, durationS] : [0])
      weights[span.anchor] = Math.max(weights[span.anchor] ?? 0, Math.min(smootherStep((t + shift - span.fromS) / rampS + 0.5), smootherStep((span.toS - t - shift) / rampS + 0.5)));
  return weights;
}

/** 🎯️ The fore-aft stance target of the zero-moment point: the mean place of the loaded anchors, each weighing its smoothed span times the weight of its foot, so the resultant stands over the heel at strike and over the ball at toe-off. `null` when no anchor is loaded. */
export function alongTarget(footWeights: Readonly<Record<string, number>>, footOf: Readonly<Record<string, string>>, anchorWeight: Readonly<Record<string, number>>, anchorX: Readonly<Record<string, number>>): number | null {
  let total = 0, sum = 0;
  for (const anchor of Object.keys(anchorWeight)) {
    const weight = (footWeights[footOf[anchor]!] ?? 0) * anchorWeight[anchor]!;
    total += weight;
    sum += weight * anchorX[anchor]!;
  }
  return total > 1e-12 ? sum / total : null;
}

/** 📈️ The linear interpolation of `values` at the key times `times` at `t`; a looping clip wraps, any other holds its ends. */
function interpolate(times: readonly number[], values: readonly number[], t: number, durationS: number, loop: boolean): number {
  const n = times.length;
  const xs = loop ? [times[n - 1]! - durationS, ...times, times[0]! + durationS] : [...times], ys = loop ? [values[n - 1]!, ...values, values[0]!] : [...values];
  const at = loop ? ((t % durationS) + durationS) % durationS : t;
  const hi = xs.findIndex((x) => x > at);
  if (hi <= 0) return hi === 0 ? ys[0]! : ys[ys.length - 1]!;
  const w = (at - xs[hi - 1]!) / (xs[hi]! - xs[hi - 1]!);
  return ys[hi - 1]! * (1 - w) + ys[hi]! * w;
}

/** 🧭️ The fore-aft place of the centre of pressure that the solved wrench needs: `c_x + (M_z + (y_ground − c_y)·R_x) / R_y` of the reaction `R` that balances the weights, inertia and applied loads about the centre of mass; `null` without support. */
function copAlong(structure: StructuralResult): number | null {
  const c = structure.centreOfMass;
  let fx = 0, mz = 0;
  for (const f of [...structure.segmentWeights, ...structure.inertialForces, ...structure.applied]) {
    fx += f.fxN;
    mz += (f.at.x - c.x) * f.fyN - (f.at.y - c.y) * f.fxN + f.mzNm;
  }
  const active = structure.reactions.filter((reaction) => reaction.active);
  const load = active.reduce((sum, reaction) => sum + Math.abs(reaction.fyN), 0);
  if (active.length === 0) return null;
  const ground = load > 0 ? active.reduce((sum, reaction) => sum + Math.abs(reaction.fyN) * reaction.at.y, 0) / load : active[0]!.at.y;
  return c.x + (-mz - (ground - c.y) * fx) / (structure.totalMassKg * structure.gravityMS2);
}

/** 📏️ A foot drawn in to the largest lateral place `halfWidthM`. */
export const drawnIn = (z: number, halfWidthM: number): number => Math.max(-halfWidthM, Math.min(halfWidthM, z));

/** 📐️ The hip abduction in degrees that carries a straight leg of length `legM` sideways by `shiftM`: `asin(shift / length)`. */
export const hipAbductionDeg = (shiftM: number, legM: number): number => (Math.asin(Math.max(-1, Math.min(1, shiftM / legM))) * 180) / Math.PI;

const UNKNOWNS = ["abductionDeg", "angleDeg:hip", "twistDeg:hip", "angleDeg:knee", "angleDeg:foot", "twistDeg:foot"] as const;

function solveLinear(matrix: number[][], rhs: number[]): number[] {
  const n = rhs.length;
  const a = matrix.map((row, i) => [...row, rhs[i]!]);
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

const round = (value: number): number => Math.round(value * 1e5) / 1e5 + 0;

/** 🦴️ The bone offsets of a key, created where the key has none; the keyer edits them in place. */
const bonesOf = (key: ClipKey): Record<string, BoneOffset> => ((key as { bones?: Record<string, BoneOffset> }).bones ??= {});

/** 🎹️ Keys every clip of the asset (in place) and reports each key. Throws when the asset has no root joint to open or no contacts to take the stance from. */
export function keySway(asset: Asset, options: SwayKeyerOptions = {}): SwayKeyerReport {
  const alongOn = options.alongLimitM !== 0, alongLimit = options.alongLimitM ?? 0.1, passes = options.alongPasses ?? 6, ramp = options.rampS ?? 0.1;
  const limit = options.limitM ?? 0.06, reach = options.reach ?? 1, half = options.stepHalfWidthM ?? 0.07;
  const bones = new Map(asset.rig.bones.map((bone) => [bone.id, bone]));
  const root = bones.get(asset.rig.root)!;
  (root.joint as { swayMinM?: number; swayMaxM?: number }).swayMinM = -limit;
  (root.joint as { swayMinM?: number; swayMaxM?: number }).swayMaxM = limit;
  const anchorBone = new Map(asset.anchors.map((anchor) => [anchor.id, anchor.bone]));
  const report: SwayKeyedKey[] = [];
  for (const clip of asset.clips as Clip[]) {
    if ((options.clip !== undefined && clip.id !== options.clip) || clip.contacts.length === 0) continue;
    const footOf = Object.fromEntries(clip.contacts.map((span) => [span.anchor, anchorBone.get(span.anchor)!]));
    const intervals = footIntervals(clip.contacts, footOf, clip.durationS, clip.loop);
    const feet = options.feet ?? [...new Set(intervals.map((interval) => interval.foot))];
    const legs = feet.map((foot) => ({ foot, knee: bones.get(foot)!.parent!, hip: bones.get(bones.get(foot)!.parent!)!.parent! }));
    const closed = clip.loop && clip.keys[clip.keys.length - 1]!.t >= clip.durationS - 1e-9;
    const keys = (closed ? clip.keys.slice(0, -1) : clip.keys) as ClipKey[];
    for (const key of keys) {
      const own = bonesOf(key);
      if (own[asset.rig.root]?.dz !== undefined) throw new Error(`clip ${clip.id} is keyed already: key a clean asset (the leg angles are changed in place)`);
    }
    const measured = keys.map((key) => { const state = evaluate(asset, { kind: "clip", clip: clip.id, timeS: key.t }); const structure = solveStructure(state); return { feet: legs.map((leg) => state.bones[leg.foot]!.frame.o.z), heightM: structure.centreOfMass.y, gravityMS2: structure.gravityMS2 }; });
    const mean = (values: readonly number[]): number => values.reduce((sum, value) => sum + value, 0) / values.length;
    const placed = Object.fromEntries(legs.map((leg, i) => [leg.foot, drawnIn(mean(measured.map((m) => m.feet[i]!)), half)]));
    const zmpAt = (t: number): number => stanceTarget(stanceWeights(intervals, clip.durationS, clip.loop, t), placed, reach);
    const centreAt = pendulumCentre(zmpAt, clip.durationS, clip.loop, mean(measured.map((m) => m.heightM)), measured[0]!.gravityMS2);
    const fitters = keys.map((key, index) => {
      const own = bonesOf(key);
      let dx = 0;
      const put = (bone: string, patch: BoneOffset): void => void (own[bone] = { ...own[bone], ...patch });
      const read = () => evaluate(asset, { kind: "clip", clip: clip.id, timeS: key.t });
      const base = read();
      const baseRel = legs.map((leg) => { const f = base.bones[leg.foot]!.frame, p = base.bones[asset.rig.root]!.frame; return { o: [f.o.x - p.o.x, f.o.y - p.o.y, f.o.z - p.o.z], u: f.u, v: f.v, w: f.w }; });
      const raw = stanceWeights(intervals, clip.durationS, clip.loop, key.t);
      const lengthWeight = legs.map((leg) => 1 - smootherStep(((raw[leg.foot] ?? 0) - 0.5) / 0.5));
      const footZ = placed;
      const target = centreAt(key.t);
      const owner = (name: (typeof UNKNOWNS)[number], leg: (typeof legs)[number]): [string, keyof BoneOffset] => {
        const [field, who] = name.split(":") as [keyof BoneOffset, string | undefined];
        return [who === "knee" ? leg.knee : who === "foot" ? leg.foot : leg.hip, field];
      };
      const setLegs = (q: number[][]): void => legs.forEach((leg, i) => UNKNOWNS.forEach((name, k) => { const [bone, field] = owner(name, leg); put(bone, { [field]: q[i]![k]! } as BoneOffset); }));
      const zero = legs.map(() => new Array<number>(UNKNOWNS.length).fill(0));
      const startAngles = legs.map((leg) => UNKNOWNS.map((name) => { const [bone, field] = owner(name, leg); return field === "angleDeg" ? (own[bone]?.angleDeg ?? 0) : 0; }));
      const residual = (i: number, dz: number, q: number[][]): number[] => {
        put(asset.rig.root, { dz });
        setLegs(q.map((row, j) => row.map((value, k) => value + startAngles[j]![k]!)));
        const state = read();
        const leg = legs[i]!, f = state.bones[leg.foot]!.frame, p = state.bones[asset.rig.root]!.frame, b = baseRel[i]!;
        return [f.o.x - p.o.x - b.o[0]! + dx, (f.o.y - p.o.y - b.o[1]!) * lengthWeight[i]!, f.o.z - footZ[leg.foot]!, ...(["u", "w"] as const).flatMap((axis) => [f[axis].x - b[axis].x, f[axis].y - b[axis].y, f[axis].z - b[axis].z])];
      };
      const jacobians = legs.map((_, i) => {
        const r0 = residual(i, 0, zero);
        const jac = UNKNOWNS.map((__, k) => { const probe = zero.map((row) => [...row]); probe[i]![k] = 0.5; return residual(i, 0, probe).map((v, m) => (v - r0[m]!) / 0.5); });
        const normal = UNKNOWNS.map((__, a) => UNKNOWNS.map((___, b) => jac[a]!.reduce((sum, v, m) => sum + v * jac[b]![m]!, 0) + (a === b ? 1e-6 : 0)));
        return { jac, normal };
      });
      const bounds = legs.map((leg) => UNKNOWNS.map((name, k) => { const [bone, field] = owner(name, leg); const joint = bones.get(bone)!.joint; return field === "angleDeg" ? [(joint.minDeg ?? -180) - startAngles[legs.indexOf(leg)]![k]!, (joint.maxDeg ?? 180) - startAngles[legs.indexOf(leg)]![k]!] as const : ([-60, 60] as const); }));
      const within = (i: number, row: number[]): number[] => row.map((value, k) => Math.max(bounds[i]![k]![0], Math.min(bounds[i]![k]![1], value)));
      const norm = (i: number, dz: number, q: number[][]): number => Math.hypot(...residual(i, dz, q));
      const solveLeg = (i: number, dz: number, q: number[][]): void => {
        const { jac, normal } = jacobians[i]!;
        for (let round = 0; round < 8; round++) {
          const r = residual(i, dz, q);
          if (Math.hypot(...r) < 2e-7) return;
          const step = solveLinear(normal, UNKNOWNS.map((_, a) => -jac[a]!.reduce((sum, v, m) => sum + v * r[m]!, 0)));
          q[i] = within(i, q[i]!.map((v, k) => v + Math.max(-8, Math.min(8, step[k]!))));
        }
        let lambda = 1e-3;
        for (let round = 0; round < 40 && norm(i, dz, q) > 2e-7; round++) {
          const r0 = residual(i, dz, q);
          const fresh = UNKNOWNS.map((_, k) => { const probe = q.map((row) => [...row]); probe[i]![k]! += 0.05; return residual(i, dz, probe).map((v, m) => (v - r0[m]!) / 0.05); });
          for (let attempt = 0; attempt < 10; attempt++) {
            const damped = UNKNOWNS.map((_, a) => UNKNOWNS.map((__, c) => fresh[a]!.reduce((sum, v, m) => sum + v * fresh[c]![m]!, 0) + (a === c ? lambda * (fresh[a]!.reduce((sum, v) => sum + v * v, 0) + 1e-9) : 0)));
            const step = solveLinear(damped, UNKNOWNS.map((_, a) => -fresh[a]!.reduce((sum, v, m) => sum + v * r0[m]!, 0)));
            const trial = q.map((row) => [...row]);
            trial[i] = within(i, q[i]!.map((v, k) => v + step[k]!));
            if (norm(i, dz, trial) < Math.hypot(...r0)) { q[i] = trial[i]!; lambda = Math.max(1e-7, lambda / 3); break; }
            lambda *= 4;
          }
        }
      };
      const comAt = (dz: number, q: number[][]): number => {
        legs.forEach((_, i) => solveLeg(i, dz, q));
        residual(0, dz, q);
        return solveStructure(read()).centreOfMass.z;
      };
      const q = zero.map((row) => [...row]);
      const probe = 0.02;
      let dz = 0, slope = 0, started = false;
      const settle = (): void => {
        let c = comAt(dz, q);
        for (let pass = 0; pass < 2 && Math.abs(c - target) > 2e-4; pass++) {
          dz = Math.max(-limit, Math.min(limit, dz + (target - c) / slope));
          c = comAt(dz, q);
        }
      };
      const fit = (shiftM: number): void => {
        dx = shiftM;
        if (!started) {
          started = true;
          const c0 = comAt(0, q), c1 = comAt(probe, q);
          slope = (c1 - c0) / probe;
          dz = Math.max(-limit, Math.min(limit, probe * ((target - c0) / (c1 - c0))));
        }
        settle();
      };
      const nextS = index + 1 < keys.length ? keys[index + 1]!.t : clip.loop ? keys[0]!.t + clip.durationS : key.t, midS = (key.t + nextS) / 2;
      const copError = (): number => {
        const t = midS, state = evaluate(asset, { kind: "clip", clip: clip.id, timeS: t }), cop = copAlong(solveStructure(state));
        const x = alongTarget(stanceWeights(intervals, clip.durationS, clip.loop, t), footOf, anchorWeights(clip.contacts, clip.durationS, clip.loop, ramp, t), Object.fromEntries(Object.keys(footOf).map((anchor) => [anchor, state.anchors[anchor]!.at.x])));
        return cop === null || x === null ? 0 : Math.max(-0.2, Math.min(0.2, x - cop));
      };
      const miss = (): number => Math.max(...legs.map((_, i) => Math.hypot(...residual(i, dz, q).slice(0, 3))));
      const finish = (): void => {
        const missM = miss();
        const done = read();
        report.push({ clip: clip.id, t: key.t, targetM: round(target), dzM: round(dz), comZM: round(solveStructure(done).centreOfMass.z), footZM: legs.map((leg) => round(done.bones[leg.foot]!.frame.o.z)), missM: round(missM), dxM: round(dx), copErrorM: round(copError()) });
        put(asset.rig.root, { dz: round(dz) });
        legs.forEach((leg, i) => UNKNOWNS.forEach((name, k) => { const [bone, field] = owner(name, leg); put(bone, { [field]: round(q[i]![k]! + (field === "angleDeg" ? startAngles[i]![k]! : 0)) } as BoneOffset); }));
      };
      fit(0);
      return { fit, copError, finish, miss, key, midS };
    });
    if (alongOn) {
      const shifts = fitters.map(() => 0);
      const times = fitters.map((fitter) => fitter.midS), keyTimes = fitters.map((fitter) => fitter.key.t);
      for (let pass = 0; pass < passes; pass++) {
        const errors = fitters.map((fitter) => fitter.copError());
        const errorAt = (t: number): number => interpolate(times, errors, t, clip.durationS, clip.loop);
        const shiftAt = pendulumCentre(errorAt, clip.durationS, clip.loop, mean(measured.map((m) => m.heightM)), measured[0]!.gravityMS2);
        let change = 0;
        fitters.forEach((fitter, i) => {
          const next = Math.max(-alongLimit, Math.min(alongLimit, shifts[i]! + shiftAt(keyTimes[i]!)));
          change = Math.max(change, Math.abs(next - shifts[i]!));
          shifts[i] = next;
          fitter.fit(next);
        });
        if (change < 5e-4) break;
      }
    }
    fitters.forEach((fitter) => fitter.finish());
    if (closed) {
      const head = clip.keys[0] as ClipKey, last = clip.keys[clip.keys.length - 1] as ClipKey;
      const closing = bonesOf(last);
      for (const bone of Object.keys(head.bones ?? {})) closing[bone] = { ...closing[bone], ...head.bones![bone] };
    }
  }
  return { asset: asset.id, keys: report };
}

if (import.meta.main) {
  const { values } = parseArgs({ options: { "along-limit": { type: "string" }, "along-passes": { type: "string" }, ramp: { type: "string" }, asset: { type: "string" }, clip: { type: "string" }, limit: { type: "string" }, reach: { type: "string" }, "step-half-width": { type: "string" }, feet: { type: "string" }, samples: { type: "string", default: "9" }, probe: { type: "string" }, list: { type: "boolean", default: false }, write: { type: "boolean", default: false }, json: { type: "boolean", default: false } } });
  const entry = (await assetPathsFromFiles(DEFAULT_CATALOG_ROOT)).find((candidate) => candidate.folder === values.asset)!;
  const doc = JSON.parse(readFileSync(entry.path, "utf8")) as AssetDocument;
  const asset = doc.asset;
  const summary = (label: string, subject: Asset): void => {
    for (const row of measureClips(subject, Number(values.samples))) if (values.clip === undefined || row.clip === values.clip) console.log(`${label} ${row.clip}: ${row.failing}/${row.instants} over tolerance, worst ${row.worst ? `${row.worst.normNm.toFixed(2)} N·m of ${row.worst.toleranceNm.toFixed(2)} (x ${row.worst.mxNm.toFixed(1)}, z ${row.worst.mzNm.toFixed(1)}) at ${row.worst.timeS.toFixed(3)} s` : "none"}, causes lateral ${row.causes.lateral} along ${row.causes.along} yaw ${row.causes.yaw} friction ${row.causes.friction}`);
  };
  summary("before", asset);
  const report = keySway(asset, { ...(values.clip ? { clip: values.clip } : {}), ...(values.limit ? { limitM: Number(values.limit) } : {}), ...(values.reach ? { reach: Number(values.reach) } : {}), ...(values["step-half-width"] ? { stepHalfWidthM: Number(values["step-half-width"]) } : {}), ...(values.feet ? { feet: values.feet.split(",") } : {}), ...(values["along-limit"] ? { alongLimitM: Number(values["along-limit"]) } : {}), ...(values["along-passes"] ? { alongPasses: Number(values["along-passes"]) } : {}), ...(values.ramp ? { rampS: Number(values.ramp) } : {}) });
  for (const key of report.keys) console.log(`${key.clip}@${key.t.toFixed(3)} target ${(key.targetM * 1000).toFixed(1)} mm, sway ${(key.dzM * 1000).toFixed(1)} mm, com ${(key.comZM * 1000).toFixed(1)} mm, feet ${key.footZM.map((z) => (z * 1000).toFixed(1)).join("/")} mm, foot miss ${(key.missM * 1000).toFixed(2)} mm, dx ${(key.dxM * 1000).toFixed(1)} mm, cop error ${(key.copErrorM * 1000).toFixed(1)} mm`);
  summary("after", asset);
  if (values.list) for (const clip of asset.clips) if (values.clip === undefined || clip.id === values.clip) for (const b of momentBalances(asset, clip, momentInstants(clip, Number(values.samples)))) if (b.cause !== undefined) console.log(`fail ${clip.id}@${b.timeS.toFixed(4)} ${b.cause} ${b.normNm.toFixed(1)} of ${b.toleranceNm.toFixed(2)} N·m (x ${b.mxNm.toFixed(1)}, y ${b.myNm.toFixed(1)}, z ${b.mzNm.toFixed(1)})`);
  for (const t of (values.probe ?? "").split(",").filter(Boolean)) {
    const state = evaluate(asset, { kind: "clip", clip: values.clip!, timeS: Number(t) });
    const structure = solveStructure(state);
    const [mx, my, mz] = momentResidual(structure);
    console.log(`root x/y around ${t}: ` + [-3, -2, -1, 0, 1, 2, 3].map((k) => { const r = evaluate(asset, { kind: "clip", clip: values.clip!, timeS: Number(t) + k / 240 }).root; return `${r.x.toFixed(5)}/${r.y.toFixed(5)}`; }).join(" "));
    console.log(`probe ${t}: com (${structure.centreOfMass.x.toFixed(3)}, ${structure.centreOfMass.z.toFixed(3)}) active ${structure.reactions.filter((r) => r.active).map((r) => `${r.anchor} ${r.fyN.toFixed(0)} N at (${r.at.x.toFixed(3)}, ${r.z.toFixed(3)})`).join("; ")} residual F (${structure.residual.fxN.toFixed(2)}, ${structure.residual.fyN.toFixed(2)}, ${structure.residual.fzN.toFixed(2)}) M (${mx.toFixed(1)}, ${my.toFixed(1)}, ${mz.toFixed(1)}) notes ${structure.notes.map((n) => n.en).join(" | ").slice(0, 200)}`);
  }
  if (values.write) await writeJsonAtomic(entry.path, doc);
}

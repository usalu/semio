/** 🏃️ Motion authoring of the volleyball player: a clip is designed as independent keyframe tracks (hip path, pelvis pitch, yaw and roll, trunk, both
 * feet, both hands) in metres, degrees and seconds; the tracks are interpolated without overshoot (monotone cubic), airborne hip paths are replaced by
 * the ballistic parabola, and every sampled instant is solved for joint offsets by inverse kinematics on the rig (seeded by the previous instant).
 * @see ../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/lib.ts — solvePose */
import { at, clone, framesOf, r, solvePose, type Goal, type Json, type Offsets } from "../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/lib.ts";
import { SEED, anchorPoint, legVars } from "../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/athlete.ts";

export type V3 = [number, number, number];
export type Side = "l" | "r";
/** 🦶️ A foot keyframe: the ball of the foot at world (`b` = x, z; `y` above the floor) or relative to the hip in the facing frame (`rel`), the sole pitched by `heel` degrees (heel up) and turned by `yaw` (toes to the left). */
export type Foot = { b?: [number, number]; y?: number; rel?: V3; heel?: number; yaw?: number };
/** 🖐️ A hand keyframe: the palm centre relative to the mid-shoulder point in the facing frame; optional palm normal, finger direction, elbow position, `plat` (forearm platform, radial-volar side up) and `open` (finger extension 0..1). */
export type Hand = { m: V3; palm?: V3; fingers?: V3; elbow?: V3; plat?: boolean; open?: number };
export type Trunk = { t?: number; c?: number; n?: number; h?: number; tt?: number; ct?: number; nt?: number; ht?: number; ts?: number; cs?: number };
export type Track<X> = [number, X][];
export type Design = {
  id: string; durationS: number; loop: boolean; dt?: number;
  hip: Track<V3>; pitch: Track<number>; yaw?: Track<number>; roll?: Track<number>; trunk: Track<Trunk>;
  L: Track<Foot>; R: Track<Foot>; lh: Track<Hand>; rh: Track<Hand>;
  flights?: [number, number][]; extra?: number[];
};

const G = 9.80665, RAD = Math.PI / 180;
const TRUNK_KEYS = ["t", "c", "n", "h", "tt", "ct", "nt", "ht", "ts", "cs"] as const;

/** 📈️ Monotone cubic (Fritsch-Carlson) through (ts, vs): C1, no overshoot, flat where neighbours are equal; periodic tangents for loops. */
export function pchip(ts: number[], vs: number[], t: number, loop = false): number {
  const n = ts.length;
  if (n === 1 || t <= ts[0]!) return vs[0]!;
  if (t >= ts[n - 1]!) return vs[n - 1]!;
  let i = 0;
  while (i < n - 2 && t > ts[i + 1]!) i++;
  const h = (k: number) => ts[k + 1]! - ts[k]!, d = (k: number) => (vs[k + 1]! - vs[k]!) / h(k);
  const tangent = (k: number): number => {
    let dp: number, dn: number, hp: number, hn: number;
    if (k === 0) { if (!loop) return 0; dp = d(n - 2); hp = h(n - 2); dn = d(0); hn = h(0); }
    else if (k === n - 1) { if (!loop) return 0; dp = d(n - 2); hp = h(n - 2); dn = d(0); hn = h(0); }
    else { dp = d(k - 1); hp = h(k - 1); dn = d(k); hn = h(k); }
    if (dp * dn <= 0) return 0;
    const w1 = 2 * hn + hp, w2 = hn + 2 * hp;
    return (w1 + w2) / (w1 / dp + w2 / dn);
  };
  const hh = h(i), s = (t - ts[i]!) / hh, m0 = tangent(i), m1 = tangent(i + 1);
  const s2 = s * s, s3 = s2 * s;
  return (2 * s3 - 3 * s2 + 1) * vs[i]! + (s3 - 2 * s2 + s) * hh * m0 + (-2 * s3 + 3 * s2) * vs[i + 1]! + (s3 - s2) * hh * m1;
}
const vecAt = (track: Track<number[]>, t: number, loop: boolean): number[] => track[0]![1].map((_, k) => pchip(track.map((x) => x[0]), track.map((x) => x[1][k]!), t, loop));
const numAt = (track: Track<number> | undefined, t: number, loop: boolean): number => (track?.length ? pchip(track.map((x) => x[0]), track.map((x) => x[1]), t, loop) : 0);
const yawed = (v: V3, yawDeg: number): V3 => { const c = Math.cos(yawDeg * RAD), s = Math.sin(yawDeg * RAD); return [v[0] * c - v[2] * s, v[1], v[0] * s + v[2] * c]; };
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const len = (a: number[]): number => Math.hypot(...a);
const unit = (a: V3): V3 => { const l = len(a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

/** 🪂️ The hip position at `t`: the track, with every flight replaced by the parabola between its take-off and landing keyframes. */
export function hipAt(d: Design, t: number): V3 {
  for (const [t0, t1] of d.flights ?? []) if (t > t0 && t < t1) {
    const a = vecAt(d.hip, t0, d.loop), b = vecAt(d.hip, t1, d.loop), T = t1 - t0, s = (t - t0) / T;
    return [a[0]! + (b[0]! - a[0]!) * s, a[1]! + (b[1]! - a[1]!) * s + (G / 2) * T * T * s * (1 - s), a[2]! + (b[2]! - a[2]!) * s];
  }
  return vecAt(d.hip, t, d.loop) as V3;
}
export const yawAt = (d: Design, t: number): number => numAt(d.yaw, t, d.loop);

type FootState = { p: V3; heel: number; yaw: number };
function footAt(d: Design, side: Side, t: number): FootState {
  const track = side === "l" ? d.L : d.R, toe = side === "l" ? 8 : -8;
  const world = track.map(([tk, f]): [number, number[]] => {
    const hip = hipAt(d, tk), yaw = yawAt(d, tk);
    const p: V3 = f.rel ? add(hip, yawed(f.rel, yaw)) : [f.b![0], f.y ?? 0, f.b![1]];
    return [tk, [...p, f.heel ?? 0, f.yaw ?? (f.rel ? yaw + toe : toe)]];
  });
  const rel = track.map(([tk, f], k): [number, number[]] => { const hip = hipAt(d, tk), yaw = yawAt(d, tk), w = world[k]![1]; return [tk, [...(f.rel ?? yawed(sub([w[0]!, w[1]!, w[2]!], hip), -yaw)), w[3]!, w[4]! - yaw]]; });
  let i = 0;
  while (i < track.length - 2 && t > track[i + 1]![0]) i++;
  const bothRel = track.length > 1 && !!track[i]![1].rel && !!track[i + 1]![1].rel;
  if (bothRel) { const v = vecAt(rel, t, d.loop), yaw = yawAt(d, t); return { p: add(hipAt(d, t), yawed([v[0]!, v[1]!, v[2]!], yaw)), heel: v[3]!, yaw: v[4]! + yaw }; }
  const v = vecAt(world, t, d.loop);
  return { p: [v[0]!, Math.max(0, v[1]!), v[2]!], heel: v[3]!, yaw: v[4]! };
}

/** 🦶️ The spans in which the ball (`contact-*`) and the heel (`heel-*`) of a foot stand still on the floor: between consecutive world keyframes at the same floor point. */
export function footSpans(d: Design): { anchor: string; fromS: number; toS: number }[] {
  const out: { anchor: string; fromS: number; toS: number }[] = [];
  for (const side of ["l", "r"] as const) {
    const track = side === "l" ? d.L : d.R;
    for (const part of ["contact", "heel"] as const) {
      let open: [number, number] | null = null;
      const flush = () => { if (open && open[1] - open[0] > 1e-6) out.push({ anchor: `${part}-${side}`, fromS: r(open[0], 4), toS: r(open[1], 4) }); open = null; };
      for (let k = 0; k + 1 < track.length; k++) {
        const [ta, a] = track[k]!, [tb, b] = track[k + 1]!;
        const still = !!a.b && !!b.b && (a.y ?? 0) === 0 && (b.y ?? 0) === 0 && a.b[0] === b.b[0] && a.b[1] === b.b[1] && (part === "contact" || (Math.abs(a.heel ?? 0) <= 4 && Math.abs(b.heel ?? 0) <= 4));
        if (still) open = open ? [open[0], tb] : [ta, tb]; else flush();
      }
      flush();
    }
  }
  return out;
}

type HandState = { m: V3; reach: number; palm: V3 | null; wPalm: number; fingers: V3 | null; wFingers: number; elbow: V3 | null; wElbow: number; plat: number; open: number };
function handAt(d: Design, side: Side, t: number, shoulderM: V3): HandState {
  const track = side === "l" ? d.lh : d.rh, ts = track.map((x) => x[0]);
  const m = vecAt(track.map(([tk, h]) => [tk, h.m]), t, d.loop) as V3;
  const reach = pchip(ts, track.map(([, h]) => len(sub(h.m, shoulderM))), t, d.loop);
  const optional = (key: "palm" | "fingers" | "elbow"): [V3 | null, number] => {
    if (!track.some(([, h]) => h[key])) return [null, 0];
    let last: V3 = track.find(([, h]) => h[key])![1][key]!;
    const filled = track.map(([tk, h]): [number, number[]] => { if (h[key]) last = h[key]!; return [tk, last]; });
    return [vecAt(filled, t, d.loop) as V3, pchip(ts, track.map(([, h]) => (h[key] ? 1 : 0)), t, d.loop)];
  };
  const [palm, wPalm] = optional("palm"), [fingers, wFingers] = optional("fingers"), [elbow, wElbow] = optional("elbow");
  return { m, reach, palm, wPalm, fingers, wFingers, elbow, wElbow, plat: pchip(ts, track.map(([, h]) => (h.plat ? 1 : 0)), t, d.loop), open: pchip(ts, track.map(([, h]) => h.open ?? 0), t, d.loop) };
}

export type Rigging = { asset: Json; armReach: number; upperArm: number; foreArm: number; thigh: number; shank: number; openDeg: number };
export type Solved = { offsets: Offsets; legError: number; armError: number; feet: Record<Side, FootState> };

/** 🧮️ The joint offsets of the design at `t`, solved from `seed` (the previous instant) so consecutive instants stay on one branch. */
export function solveAt(rig: Rigging, d: Design, t: number, seed: Offsets | null): Solved {
  const a = rig.asset, hip = hipAt(d, t), yaw = yawAt(d, t), root = { x: 0, y: 0, angleDeg: 0 };
  const tr = Object.fromEntries(TRUNK_KEYS.map((k) => [k, pchip(d.trunk.map((x) => x[0]), d.trunk.map((x) => x[1][k] ?? 0), t, d.loop)])) as Record<(typeof TRUNK_KEYS)[number], number>;
  const base: Offsets = {
    ...clone(seed ?? SEED),
    "hip-lift": { dy: r(hip[1], 5) }, "hip-shift": { dx: r(hip[0], 5) }, "hip-side": { dx: r(hip[2], 5) }, "hip-yaw": { abductionDeg: r(yaw, 2) },
    pelvis: { angleDeg: r(numAt(d.pitch, t, d.loop), 2), abductionDeg: r(numAt(d.roll, t, d.loop), 2) },
    torso: { angleDeg: r(tr.t, 2), twistDeg: r(tr.tt, 2), abductionDeg: r(tr.ts, 2) }, chest: { angleDeg: r(tr.c, 2), twistDeg: r(tr.ct, 2), abductionDeg: r(tr.cs, 2) },
    neck: { angleDeg: r(tr.n, 2), twistDeg: r(tr.nt, 2) }, head: { angleDeg: r(tr.h, 2), twistDeg: r(tr.ht, 2) },
  };
  let offsets = base, legError = 0, armError = 0;
  const feet = { l: footAt(d, "l", t), r: footAt(d, "r", t) };
  for (const side of ["l", "r"] as const) {
    const f = feet[side], h = f.heel * RAD, y = f.yaw * RAD;
    const planted = f.p[1] < 0.03 && f.heel > 0 ? 1 - Math.min(1, f.p[1] / 0.03) : 0;
    offsets[`toe-${side}`] = { angleDeg: r(Math.min(70, Math.max(0, f.heel)) * planted, 2) };
    const goals: Goal[] = [
      { kind: "point", bone: `foot-${side}`, p: anchorPoint(a, `contact-${side}`), target: f.p, weight: 6 },
      { kind: "axis", bone: `foot-${side}`, axis: "u", dir: [Math.cos(h) * Math.cos(y), -Math.sin(h), Math.cos(h) * Math.sin(y)], weight: 0.6 },
      { kind: "axis", bone: `foot-${side}`, axis: "v", dir: [Math.sin(h) * Math.cos(y), Math.cos(h), Math.sin(h) * Math.sin(y)], weight: 0.6 },
    ];
    {
      const u: V3 = [Math.cos(h) * Math.cos(y), -Math.sin(h), Math.cos(h) * Math.sin(y)], v: V3 = [Math.sin(h) * Math.cos(y), Math.cos(h), Math.sin(h) * Math.sin(y)], c = anchorPoint(a, `contact-${side}`);
      const ankle: V3 = [f.p[0] - c[0] * u[0] - c[1] * v[0], f.p[1] - c[0] * u[1] - c[1] * v[1], f.p[2] - c[0] * u[2] - c[1] * v[2]];
      const hipJoint = framesOf(a, offsets, root).frames[`thigh-${side}`]!.o, line = sub(ankle, hipJoint), dist = Math.min(len(line), rig.thigh + rig.shank - 1e-4), n = unit(line);
      const a1 = (rig.thigh ** 2 - rig.shank ** 2 + dist * dist) / (2 * dist), hh = Math.sqrt(Math.max(0, rig.thigh ** 2 - a1 * a1));
      const out = side === "l" ? 1 : -1, pole: V3 = [0.5 * Math.cos(yaw * RAD) + Math.cos(y) - 0.3 * out * Math.sin(yaw * RAD), 0.15, 0.5 * Math.sin(yaw * RAD) + Math.sin(y) + 0.3 * out * Math.cos(yaw * RAD)], along = pole[0] * n[0] + pole[1] * n[1] + pole[2] * n[2], perp = unit([pole[0] - along * n[0], pole[1] - along * n[1], pole[2] - along * n[2]]);
      goals.push({ kind: "point", bone: `shank-${side}`, p: [0, 0, 0], target: [hipJoint[0] + n[0] * a1 + perp[0] * hh, hipJoint[1] + n[1] * a1 + perp[1] * hh, hipJoint[2] + n[2] * a1 + perp[2] * hh], weight: 2 });
    }
    const res = solvePose(a, offsets, legVars([side]), goals, { root, iterations: seed ? 150 : 400, reg: 1e-5 });
    offsets = res.offsets;
    const { frames } = framesOf(a, offsets, root);
    legError = Math.max(legError, len(sub(at(frames[`foot-${side}`]!, anchorPoint(a, `contact-${side}`)), f.p)));
  }
  for (const side of ["l", "r"] as const) {
    const zero: Offsets = { ...offsets, [`clavicle-${side}`]: {} };
    const { frames } = framesOf(a, zero, root);
    const sl = frames["upper-arm-l"]!.o, sr = frames["upper-arm-r"]!.o, mid: V3 = [(sl[0] + sr[0]) / 2, (sl[1] + sr[1]) / 2, (sl[2] + sr[2]) / 2];
    const shoulder = side === "l" ? sl : sr, shoulderM = yawed(sub(shoulder, mid), -yaw);
    const hs = handAt(d, side, t, shoulderM);
    let v = sub(hs.m, shoulderM);
    const l = len(v), want = Math.min(rig.armReach, hs.reach);
    if (l > 1e-6 && (l > rig.armReach || Math.abs(l - want) > 1e-6)) v = [v[0] * (want / l), v[1] * (want / l), v[2] * (want / l)];
    const target = add(shoulder, yawed(v, yaw));
    const goals: Goal[] = [{ kind: "point", bone: `hand-${side}`, p: anchorPoint(a, `grip-${side}`), target, weight: 3 }];
    const sign = side === "r" ? 1 : -1;
    if (hs.palm && hs.wPalm > 0.02) { const p = unit(yawed(hs.palm, yaw)); goals.push({ kind: "axis", bone: `hand-${side}`, axis: "w", dir: [p[0] * sign, p[1] * sign, p[2] * sign], weight: 0.4 * hs.wPalm }); }
    if (hs.fingers && hs.wFingers > 0.02) goals.push({ kind: "axis", bone: `hand-${side}`, axis: "u", dir: unit(yawed(hs.fingers, yaw)), weight: 0.3 * hs.wFingers });
    {
      const d = len(v), n = unit(v), a1 = (rig.upperArm ** 2 - rig.foreArm ** 2 + d * d) / (2 * d), h = Math.sqrt(Math.max(0, rig.upperArm ** 2 - a1 * a1));
      const rest: V3 = [-0.3, -1, side === "l" ? 0.5 : -0.5], hint = hs.elbow ? sub(hs.elbow, shoulderM) : rest, w = hs.elbow ? hs.wElbow : 0;
      const pole: V3 = [hint[0] * w + rest[0] * (1 - w), hint[1] * w + rest[1] * (1 - w), hint[2] * w + rest[2] * (1 - w)];
      const along = pole[0] * n[0] + pole[1] * n[1] + pole[2] * n[2], perp = unit([pole[0] - along * n[0], pole[1] - along * n[1], pole[2] - along * n[2]]);
      const elbow: V3 = [n[0] * a1 + perp[0] * h, n[1] * a1 + perp[1] * h, n[2] * a1 + perp[2] * h];
      goals.push({ kind: "point", bone: `forearm-${side}`, p: [0, 0, 0], target: add(shoulder, yawed(elbow, yaw)), weight: 2 });
    }
    if (hs.plat > 0.02) {
      const f = unit(yawed(v, yaw)), side3 = unit(cross(f, [0, 1, 0])), n = unit(cross(side3, f)), q = side === "r" ? cross(n, f) : cross(f, n);
      goals.push({ kind: "axis", bone: `forearm-${side}`, axis: "v", dir: unit(add(n, q)), weight: 1.2 * hs.plat }, { kind: "axis", bone: `hand-${side}`, axis: "u", dir: unit(add(f, [0, -0.35, 0])), weight: 0.6 * hs.plat });
    }
    offsets[`fingers-${side}`] = { angleDeg: r(rig.openDeg * hs.open, 2) };
    const res = solvePose(a, offsets, [[`clavicle-${side}`, "angleDeg", 25], [`upper-arm-${side}`, "angleDeg"], [`upper-arm-${side}`, "abductionDeg"], [`upper-arm-${side}`, "twistDeg", 5], [`forearm-${side}`, "angleDeg"], [`forearm-${side}`, "twistDeg", 3], [`hand-${side}`, "angleDeg", 2]], goals, { root, iterations: seed ? 150 : 500, reg: seed ? 1e-3 : 1e-5 });
    offsets = res.offsets;
    const g = framesOf(a, offsets, root).frames;
    armError = Math.max(armError, len(sub(at(g[`hand-${side}`]!, anchorPoint(a, `grip-${side}`)), target)));
  }
  for (const o of Object.values(offsets)) for (const k of Object.keys(o) as (keyof typeof o)[]) if (o[k] === 0) delete o[k];
  return { offsets, legError, armError, feet };
}

/** ⏱️ The sample times of a design: a uniform grid of `dt`, completed by every keyframe time that starts or ends a flight or a foot plant and by the `extra` instants (ball contacts); grid times closer than 0.03 s to such an instant give way to it. */
export function sampleTimes(d: Design): number[] {
  const dt = d.dt ?? 1 / 15, must = new Set<number>([0]);
  for (const [a, b] of d.flights ?? []) { must.add(a); must.add(b); }
  for (const s of footSpans(d)) { must.add(s.fromS); must.add(s.toS); }
  for (const x of d.extra ?? []) must.add(x);
  if (!d.loop) must.add(d.durationS);
  const fixed = [...must].filter((x) => x >= 0 && (d.loop ? x < d.durationS - 1e-6 : x <= d.durationS + 1e-9)).sort((p, q) => p - q);
  const out = [...fixed];
  for (let k = 0; k * dt < d.durationS - 1e-6; k++) { const t = r(k * dt, 4); if (!fixed.some((x) => Math.abs(x - t) < 0.03) && (d.loop || d.durationS - t >= 0.03)) out.push(t); }
  return out.sort((p, q) => p - q).map((x) => r(x, 4));
}

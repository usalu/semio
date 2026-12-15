/** 🏃️ Player kinematics of the choreographer: a mover that walks a floor point through time with bounded speed and acceleration.
 *
 * Every leg is a trapezoid speed profile along a path (accelerate with `accel`, cruise, brake with `decel`) that starts at `v0` and ends at `ve`; when more time is available than the fastest leg needs, the cruise speed is lowered until the leg takes exactly that time (a smooth walk instead of a sprint and a wait). A leg that cannot make its arrival time is arrived at late and the lateness is recorded, so a plan that asks too much is visible in the tests instead of hidden by teleporting.
 * Paths with waypoints are rounded at the corners (quadratic Bezier), so a walk around the net post has no kink. Positions are floor points (`y = 0`).
 *
 * @see ../🎭️choreograph/🟦️.ts — the consumer */
import type { Vec3 } from "../../📐️units/🟦️.ts";

/** ⚙️ Speed and acceleration limits in m/s and m/s²: the fastest sprint of a volleyball player is about 6 m/s. */
export interface Limits {
  readonly vmax: number;
  readonly accel: number;
  readonly decel: number;
}

/** ⚙️ The default limits: 5.6 m/s, 6.5 m/s² to speed up, 8 m/s² to brake. */
export const LIMITS: Limits = { vmax: 5.6, accel: 6.5, decel: 8 };

const hypot2 = (a: Vec3, b: Vec3): number => Math.hypot(a.x - b.x, a.z - b.z);

/** 🧵️ A polyline of floor points parameterised by arc length. */
export class Path {
  readonly points: readonly Vec3[];
  readonly cum: readonly number[];
  readonly length: number;
  constructor(points: readonly Vec3[]) {
    const cum = [0];
    for (let i = 1; i < points.length; i++) cum.push(cum[i - 1]! + hypot2(points[i - 1]!, points[i]!));
    this.points = points;
    this.cum = cum;
    this.length = cum[cum.length - 1]!;
  }
  /** 📍️ The point at arc length `s`, clamped to the ends. */
  at(s: number): Vec3 {
    const p = this.points;
    if (s <= 0 || this.length < 1e-9) return p[0]!;
    if (s >= this.length) return p[p.length - 1]!;
    let lo = 0, hi = p.length - 1;
    while (hi - lo > 1) {
      const m = (lo + hi) >> 1;
      if (this.cum[m]! <= s) lo = m; else hi = m;
    }
    const u = (s - this.cum[lo]!) / (this.cum[hi]! - this.cum[lo]!);
    return { x: p[lo]!.x + (p[hi]!.x - p[lo]!.x) * u, y: 0, z: p[lo]!.z + (p[hi]!.z - p[lo]!.z) * u };
  }
  /** 🧭️ The unit direction at arc length `s`. */
  direction(s: number): Vec3 {
    const p = this.points;
    let i = 1;
    while (i < p.length - 1 && this.cum[i]! <= s) i++;
    const d = hypot2(p[i - 1]!, p[i]!) || 1;
    return { x: (p[i]!.x - p[i - 1]!.x) / d, y: 0, z: (p[i]!.z - p[i - 1]!.z) / d };
  }
}

/** 🧵️ A path through `via` rounded at every corner with a radius of `radius` metres. */
export const roundedPath = (points: readonly Vec3[], radius = 1.6): Path => {
  if (points.length < 3) return new Path(points);
  const out: Vec3[] = [points[0]!];
  for (let i = 1; i < points.length - 1; i++) {
    const a = points[i - 1]!, b = points[i]!, c = points[i + 1]!;
    const r = Math.min(radius, hypot2(a, b) / 2, hypot2(b, c) / 2);
    const ab = { x: (a.x - b.x) / (hypot2(a, b) || 1), z: (a.z - b.z) / (hypot2(a, b) || 1) };
    const cb = { x: (c.x - b.x) / (hypot2(c, b) || 1), z: (c.z - b.z) / (hypot2(c, b) || 1) };
    const p0 = { x: b.x + ab.x * r, y: 0, z: b.z + ab.z * r };
    const p1 = { x: b.x + cb.x * r, y: 0, z: b.z + cb.z * r };
    for (let k = 0; k <= 10; k++) {
      const u = k / 10;
      out.push({ x: (1 - u) ** 2 * p0.x + 2 * u * (1 - u) * b.x + u * u * p1.x, y: 0, z: (1 - u) ** 2 * p0.z + 2 * u * (1 - u) * b.z + u * u * p1.z });
    }
  }
  out.push(points[points.length - 1]!);
  return new Path(out);
};

/** 📈️ A speed profile over a distance. */
export interface Profile {
  readonly total: number;
  readonly wait: number;
  s(t: number): number;
  v(t: number): number;
}

const legTime = (D: number, v0: number, vc: number, ve: number, k: Limits): number => D / vc + (vc - v0) ** 2 / (2 * k.accel * vc) + (vc - ve) ** 2 / (2 * k.decel * vc);
const peak = (D: number, v0: number, ve: number, k: Limits): number => Math.sqrt((2 * k.accel * k.decel * D + k.decel * v0 * v0 + k.accel * ve * ve) / (k.accel + k.decel));

/** ⏱️ The shortest time to cover `D` metres from speed `v0` to speed `ve` within the limits. */
export const minTime = (D: number, v0: number, ve: number, k: Limits = LIMITS): number => {
  if (D < 1e-9) return 0;
  const vc = Math.min(k.vmax, peak(D, v0, ve, k));
  return legTime(D, v0, Math.max(vc, v0, ve), ve, k);
};

/** 📈️ The profile that covers `D` metres in `T` seconds (at least {@link minTime}) from speed `v0` to speed `ve`. A longer `T` lowers the cruise speed; below the slowest cruise the player waits first. */
export const profile = (D: number, T: number, v0: number, ve: number, k: Limits = LIMITS): Profile => {
  const lo = Math.max(v0, ve, 0.25);
  const hiCap = Math.min(k.vmax, peak(D, v0, ve, k));
  const hi = Math.max(lo, hiCap);
  const tmin = legTime(D, v0, hi, ve, k);
  let vc = hi;
  let wait = 0;
  let total = Math.max(T, tmin);
  if (total > tmin + 1e-9) {
    const tSlow = legTime(D, v0, lo, ve, k);
    if (total >= tSlow) {
      wait = total - tSlow;
      vc = lo;
    } else {
      let a = lo, b = hi;
      for (let i = 0; i < 60; i++) {
        const m = (a + b) / 2;
        if (legTime(D, v0, m, ve, k) > total) a = m; else b = m;
      }
      vc = (a + b) / 2;
    }
  }
  const s1 = (vc * vc - v0 * v0) / (2 * k.accel), s3 = (vc * vc - ve * ve) / (2 * k.decel);
  const t1 = (vc - v0) / k.accel, t3 = (vc - ve) / k.decel;
  const cruise = Math.max(0, D - s1 - s3);
  const t2 = cruise / vc;
  const span = t1 + t2 + t3;
  const sAt = (t: number): number => {
    const u = t - wait;
    if (u <= 0) return 0;
    if (u < t1) return v0 * u + 0.5 * k.accel * u * u;
    if (u < t1 + t2) return s1 + vc * (u - t1);
    if (u < span) {
      const w = u - t1 - t2;
      return s1 + cruise + vc * w - 0.5 * k.decel * w * w;
    }
    return D;
  };
  const vAt = (t: number): number => {
    const u = t - wait;
    if (u <= 0 || u >= span) return u <= 0 ? v0 : ve;
    if (u < t1) return v0 + k.accel * u;
    if (u < t1 + t2) return vc;
    return vc - k.decel * (u - t1 - t2);
  };
  return { total: wait + span, wait, s: sAt, v: vAt };
};

interface Segment {
  readonly t0: number;
  readonly t1: number;
  pos(t: number): Vec3;
  speed(t: number): number;
}

/** 🏃️ One player's walk through time: legs are appended in order, queries are random access. */
export class Mover {
  private readonly segs: Segment[] = [];
  private t = 0;
  private p: Vec3;
  private v = 0;
  private dir: Vec3 = { x: 1, y: 0, z: 0 };
  /** ⏳️ The largest number of seconds a leg arrived after its requested time. */
  lateness = 0;
  readonly limits: Limits;
  constructor(start: Vec3, limits: Limits = LIMITS) {
    this.limits = limits;
    this.p = { x: start.x, y: 0, z: start.z };
  }

  get time(): number {
    return this.t;
  }
  get position(): Vec3 {
    return this.p;
  }
  get speed(): number {
    return this.v;
  }

  /** ⏸️ Stays where it is until `until`. */
  hold(until: number): void {
    if (until <= this.t) return;
    const p = this.p;
    this.segs.push({ t0: this.t, t1: until, pos: () => p, speed: () => 0 });
    this.t = until;
  }

  /** 🚶️ Walks to `target` (through `via`) so that it arrives at `arrive` with speed `ve` (along the last leg); from rest unless it carries speed. A leg that is too short for the limits arrives late. `plus` adds a displacement (a clip's pelvis travel) to every position of the leg. */
  goto(target: Vec3, arrive: number, options: { readonly ve?: number; readonly via?: readonly Vec3[]; readonly vmax?: number; readonly plus?: (t: number) => Vec3 } = {}): void {
    const k = options.vmax ? { ...this.limits, vmax: options.vmax } : this.limits;
    const path = options.via && options.via.length ? roundedPath([this.p, ...options.via, target]) : new Path([this.p, target]);
    const ve = options.ve ?? 0;
    const D = path.length;
    if (D < 1e-6 && ve === 0 && this.v === 0) return this.hold(arrive);
    const T = arrive - this.t;
    const need = minTime(D, this.v, ve, k);
    if (T < need - 1e-6) { this.lateness = Math.max(this.lateness, need - T); }
    const prof = profile(D, Math.max(T, need), this.v, ve, k);
    const t0 = this.t;
    const dirEnd = path.direction(D);
    const plus = options.plus;
    this.segs.push({ t0, t1: t0 + prof.total, pos: plus ? (t) => { const q = path.at(prof.s(t - t0)), o = plus(t); return { x: q.x + o.x, y: 0, z: q.z + o.z }; } : (t) => path.at(prof.s(t - t0)), speed: (t) => prof.v(t - t0) });
    this.t = t0 + prof.total;
    this.p = path.at(D);
    this.v = ve;
    if (D > 1e-6) this.dir = dirEnd;
  }

  /** 🎞️ Follows a path given by a clip until `until`: `pos(t)` is the position and `speed(t)` the speed in m/s at absolute time `t`; the mover starts from rest at `pos(now)` (the caller has placed it there) and ends where `pos(until)` is, carrying the speed of the path (call {@link brake} to come to rest). The speed and acceleration limits are the clip's own, not the mover's. */
  script(until: number, pos: (t: number) => Vec3, speed: (t: number) => number): void {
    if (until <= this.t) return;
    const t0 = this.t, end = pos(until);
    this.segs.push({ t0, t1: until, pos: (t) => pos(t), speed: (t) => speed(t) });
    const before = pos(until - 1e-3);
    const d = Math.hypot(end.x - before.x, end.z - before.z);
    if (d > 1e-9) this.dir = { x: (end.x - before.x) / d, y: 0, z: (end.z - before.z) / d };
    this.t = until;
    this.p = { x: end.x, y: 0, z: end.z };
    this.v = d > 1e-9 ? Math.min(speed(until), this.limits.vmax) : 0;
  }

  /** ➡️ Keeps its speed and direction for `duration` seconds (a flight). */
  coast(duration: number): void {
    const p0 = this.p, d = this.dir, v = this.v, t0 = this.t;
    this.segs.push({ t0, t1: t0 + duration, pos: (t) => ({ x: p0.x + d.x * v * (t - t0), y: 0, z: p0.z + d.z * v * (t - t0) }), speed: () => v });
    this.t = t0 + duration;
    this.p = { x: p0.x + d.x * v * duration, y: 0, z: p0.z + d.z * v * duration };
  }

  /** 🛑️ Brakes to rest along the current direction. */
  brake(): void {
    if (this.v < 1e-6) return;
    const p0 = this.p, d = this.dir, v0 = this.v, t0 = this.t, a = this.limits.decel;
    const T = v0 / a;
    this.segs.push({ t0, t1: t0 + T, pos: (t) => { const u = t - t0; const s = v0 * u - 0.5 * a * u * u; return { x: p0.x + d.x * s, y: 0, z: p0.z + d.z * s }; }, speed: (t) => v0 - a * (t - t0) });
    this.t = t0 + T;
    this.p = { x: p0.x + d.x * (v0 * T - 0.5 * a * T * T), y: 0, z: p0.z + d.z * (v0 * T - 0.5 * a * T * T) };
    this.v = 0;
  }

  private find(t: number): Segment | undefined {
    const s = this.segs;
    if (s.length === 0 || t < s[0]!.t0) return undefined;
    let lo = 0, hi = s.length - 1;
    while (lo < hi) {
      const m = (lo + hi + 1) >> 1;
      if (s[m]!.t0 <= t) lo = m; else hi = m - 1;
    }
    return s[lo];
  }

  private start: Vec3 | undefined;
  /** 📍️ The position at `t`: the start before the first leg, the end after the last. */
  posAt(t: number): Vec3 {
    this.start ??= this.segs[0]?.pos(this.segs[0].t0) ?? this.p;
    const seg = this.find(t);
    if (!seg) return this.start;
    return t >= seg.t1 ? seg.pos(seg.t1) : seg.pos(t);
  }
  /** 🏃️ The speed at `t` in m/s. */
  speedAt(t: number): number {
    const seg = this.find(t);
    return seg && t < seg.t1 ? seg.speed(t) : 0;
  }
}

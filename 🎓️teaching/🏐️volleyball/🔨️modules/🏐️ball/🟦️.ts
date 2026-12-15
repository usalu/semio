/** 🏐️ Deterministic ball flight: gravity with buoyancy and added mass, Reynolds-dependent drag with the drag crisis, Magnus lift from the spin parameter,
 * the knuckle force of a seeded wake for non-spinning balls, quadratic spin decay, fixed-step RK4, floor and sand impact, net and antenna crossing, and
 * the inverse problem `solveLaunch`.
 *
 * Model (all SI, `y` up, `x` along the court toward the opponent, `z` to the right of a player facing the net, wind constant, `v = velocity − wind`, `s = |v|`, `A = π r²`, `V = 4/3 π r³`):
 * - `(m + ρV/2) a = (m − ρV) g + F_drag + F_magnus + F_float`
 * - `F_drag = −½ ρ A Cd(Re) s v`, `Re = 2 r s / ν`, Cd falls from the subcritical to the supercritical value by a smoothstep in `log Re` over the critical band
 * - `F_magnus = ½ ρ A CL s (ω̂ × v)`, `CL = S / (a S + b)`, `S = r |ω| / s`
 * - `F_float = ½ ρ A s² Cf / (1 + (S/S0)²) (sin φ₁ e₁ + κ sin φ₂ e₂)`, `e₁ = ŷ × v̂`, `e₂ = v̂ × e₁`, `dφ₁/dt = 2π St s / (2 r)`, `dφ₂/dt = ratio · dφ₁/dt`; φ₁, φ₂, κ come from the seed
 * - `dω/dt = −k ω |ω|`, `k = 3π ρ cs r³ / (4 m)` (skin friction on a thin shell, `I = ⅔ m r²`)
 *
 * Frame: the canonical frame of the subject (see README): metres, origin at the court centre on the floor, net plane `x = 0`, floor `y = 0`.
 * @see ../../🧬️schema/🏐️ball/🟦️.ts — the sourced coefficients
 * @see ../../🗂️catalog/🏐️balls/🔣️.json — the FIVB balls
 * @see https://doi.org/10.1080/02640410310001641502 — Bray & Kerwin lift model
 */
import catalog from "../../🗂️catalog/🏐️balls/🔣️.json" with { type: "json" };
import type { BallCatalog, BallSpec } from "../../🧬️schema/🏐️ball/🟦️.ts";
import { AIR_DENSITY, GRAVITY, KINEMATIC_VISCOSITY, ZERO, add, cross, dot, norm, normalize, scale, seededRandom, smoothstep, solveLinear, sub, vec, type Vec3 } from "../📐️units/🟦️.ts";

/** 🏟️ Contact coefficients of a ground. */
export interface ContactModel {
  readonly restitution: number;
  readonly friction: number;
  readonly sink: number;
}

/** 🏐️ The flat numeric model of one ball. */
export interface BallModel {
  readonly radiusM: number;
  readonly massKg: number;
  readonly cdSubcritical: number;
  readonly cdSupercritical: number;
  readonly reynoldsLow: number;
  readonly reynoldsHigh: number;
  readonly liftSlope: number;
  readonly liftSaturation: number;
  readonly floatAmplitude: number;
  readonly floatStrouhal: number;
  readonly floatRatio: number;
  readonly floatSpinCutoff: number;
  readonly spinTorque: number;
  readonly floor: ContactModel;
  readonly sand: ContactModel;
}

/** 🌪️ The seeded wake of the knuckle force. */
export interface Wake {
  readonly seed: number;
  readonly phase1: number;
  readonly phase2: number;
  readonly vertical: number;
}

/** 🏐️ Full dynamic state of the ball. */
export interface BallState {
  readonly time: number;
  readonly position: Vec3;
  readonly velocity: Vec3;
  readonly angularVelocity: Vec3;
  readonly wake: Wake;
}

/** 🌬️ Medium and ball of a flight; omitted fields take the 20 °C sea-level defaults and no wind. */
export interface FlightEnvironment {
  readonly ball: BallModel;
  readonly airDensity?: number;
  readonly kinematicViscosity?: number;
  readonly gravity?: number;
  readonly wind?: Vec3;
}

/** 🕸️ The net: tape height, antenna half width (distance of the antenna axis from the centre), plane `x = netX`. */
export interface NetGeometry {
  readonly netHeightM: number;
  readonly halfWidthM: number;
  readonly netX?: number;
  readonly antennaHeightM?: number;
  readonly bandM?: number;
  readonly restitution?: number;
}

/** 🏁️ What happened at the net plane. */
export type NetResult = "over" | "net" | "antenna" | "outside";

/** 🔔️ A discrete event of a flight. */
export type BallEvent =
  | { readonly kind: "net"; readonly time: number; readonly position: Vec3; readonly clearanceM: number; readonly result: NetResult }
  | { readonly kind: "bounce"; readonly time: number; readonly position: Vec3; readonly speed: number; readonly surface: "floor" | "sand" }
  | { readonly kind: "rest"; readonly time: number; readonly position: Vec3 };

/** 🎛️ Options of `simulate`. */
export interface SimulateOptions {
  readonly duration: number;
  readonly dt?: number;
  readonly surface?: "floor" | "sand" | ContactModel;
  readonly net?: NetGeometry;
  readonly netContact?: "deflect" | "stop" | "pass";
  readonly maxBounces?: number;
  readonly signal?: AbortSignal;
  readonly progress?: (fraction: number) => void;
}

/** 📈️ A simulated flight: samples at every step and impact, and the events. */
export interface Trajectory {
  readonly dt: number;
  readonly samples: readonly BallState[];
  readonly events: readonly BallEvent[];
  readonly end: "duration" | "bounces" | "rest" | "net";
}

/** 🎯️ Request of the inverse problem. */
export interface LaunchRequest {
  readonly from: Vec3;
  readonly to: Vec3;
  readonly spin: Vec3;
  readonly env: FlightEnvironment;
  readonly flightTime?: number;
  readonly apexHeight?: number;
  readonly wake?: Wake;
  readonly dt?: number;
  readonly toleranceM?: number;
  readonly maxIterations?: number;
  readonly signal?: AbortSignal;
}

/** 🎯️ Solution of the inverse problem. */
export interface LaunchSolution {
  readonly velocity: Vec3;
  readonly flightTime: number;
  readonly apexHeight: number;
  readonly errorM: number;
  readonly iterations: number;
  readonly converged: boolean;
}

/** 📦️ One batch job. */
export interface BatchJob {
  readonly start: BallState;
  readonly env: FlightEnvironment;
  readonly options: SimulateOptions;
}

/** ⏱️ Default RK4 step in seconds. */
export const DEFAULT_DT = 0.002;

/** 📚️ The catalog specs by id. */
export const BALL_SPECS: Readonly<Record<string, BallSpec>> = Object.fromEntries((catalog as unknown as BallCatalog).balls.map(b => [b.id, b]));

/** 🏐️ Flattens a catalog entry into the numeric model; the radius is the nominal circumference over 2π. */
export const ballModel = (spec: BallSpec): BallModel => {
  const a = spec.aerodynamics;
  const contact = (s: BallSpec["surfaces"]["floor"]): ContactModel => ({ restitution: s.restitution.value, friction: s.friction.value, sink: s.sink.value });
  return {
    radiusM: spec.circumference.nominal / (2 * Math.PI),
    massKg: spec.mass.nominal,
    cdSubcritical: a.dragSubcritical.value,
    cdSupercritical: a.dragSupercritical.value,
    reynoldsLow: a.reynoldsCriticalLow.value,
    reynoldsHigh: a.reynoldsCriticalHigh.value,
    liftSlope: a.liftSpinSlope.value,
    liftSaturation: a.liftSaturation.value,
    floatAmplitude: a.floatAmplitude.value,
    floatStrouhal: a.floatStrouhal.value,
    floatRatio: a.floatFrequencyRatio.value,
    floatSpinCutoff: a.floatSpinCutoff.value,
    spinTorque: a.spinTorque.value,
    floor: contact(spec.surfaces.floor),
    sand: contact(spec.surfaces.sand),
  };
};

/** 🏐️ The numeric models of the catalog by id (`fivb-indoor`, `fivb-beach`). */
export const BALLS: Readonly<Record<string, BallModel>> = Object.fromEntries(Object.entries(BALL_SPECS).map(([id, s]) => [id, ballModel(s)]));

/** 🌪️ A wake from a seed: two phases and the vertical weight, identical on every platform. */
export const createWake = (seed: number): Wake => {
  const u = seededRandom(seed);
  return { seed, phase1: 2 * Math.PI * u(), phase2: 2 * Math.PI * u(), vertical: 0.4 + 0.4 * u() };
};

/** 🏐️ A state at `time 0`; the wake defaults to seed 0. */
export const createBall = (position: Vec3, velocity: Vec3, angularVelocity: Vec3 = ZERO, wake: Wake = createWake(0), time = 0): BallState => ({ time, position, velocity, angularVelocity, wake });

/** 📉️ Drag coefficient: subcritical, smoothstep in `log Re` over the critical band, supercritical. */
export const dragCoefficient = (reynolds: number, m: BallModel): number => {
  const lo = Math.log(m.reynoldsLow);
  const t = smoothstep((Math.log(Math.max(reynolds, 1)) - lo) / (Math.log(m.reynoldsHigh) - lo));
  return m.cdSubcritical + (m.cdSupercritical - m.cdSubcritical) * t;
};

/** 🌀️ Lift coefficient `S / (a S + b)` of the spin parameter `S = r ω / v`. */
export const liftCoefficient = (spinParameter: number, m: BallModel): number => spinParameter / (m.liftSlope * spinParameter + m.liftSaturation);

/** 🌪️ Fraction of the knuckle force that survives a spin parameter. */
export const floatAttenuation = (spinParameter: number, m: BallModel): number => 1 / (1 + (spinParameter / m.floatSpinCutoff) ** 2);

/** ⚡️ Conserved quantity of drag-free flight in joules: `½ (m + ρV/2) v² + (m − ρV) g z`, with the added mass and buoyancy of the model. */
export const mechanicalEnergy = (s: BallState, env: FlightEnvironment): number => {
  const p = prepare(env);
  return 0.5 * p.mEff * dot(s.velocity, s.velocity) + p.mEff * p.gEff * s.position.y;
};

/** 📏️ Speed of a state in m/s. */
export const speedOf = (s: BallState): number => norm(s.velocity);

/** 🧭️ Unit direction of the Magnus force for a spin and a velocity (`ω̂ × v̂`). */
export const magnusDirection = (angularVelocity: Vec3, velocity: Vec3): Vec3 => normalize(cross(angularVelocity, velocity));

interface Prepared {
  readonly m: BallModel;
  readonly rho: number;
  readonly nu: number;
  readonly wx: number;
  readonly wy: number;
  readonly wz: number;
  readonly area: number;
  readonly mEff: number;
  readonly gEff: number;
  readonly kTorque: number;
}

const N = 11;

const prepare = (env: FlightEnvironment): Prepared => {
  const m = env.ball;
  const rho = env.airDensity ?? AIR_DENSITY;
  const volume = (4 / 3) * Math.PI * m.radiusM ** 3;
  const wind = env.wind ?? ZERO;
  return {
    m,
    rho,
    nu: env.kinematicViscosity ?? KINEMATIC_VISCOSITY,
    wx: wind.x,
    wy: wind.y,
    wz: wind.z,
    area: Math.PI * m.radiusM ** 2,
    mEff: m.massKg + 0.5 * rho * volume,
    gEff: ((env.gravity ?? GRAVITY) * (m.massKg - rho * volume)) / (m.massKg + 0.5 * rho * volume),
    kTorque: (3 * Math.PI * rho * m.spinTorque * m.radiusM ** 3) / (4 * m.massKg),
  };
};

const pack = (s: BallState, y: Float64Array): Float64Array => {
  y[0] = s.position.x; y[1] = s.position.y; y[2] = s.position.z;
  y[3] = s.velocity.x; y[4] = s.velocity.y; y[5] = s.velocity.z;
  y[6] = s.angularVelocity.x; y[7] = s.angularVelocity.y; y[8] = s.angularVelocity.z;
  y[9] = s.wake.phase1; y[10] = s.wake.phase2;
  return y;
};

const unpack = (y: Float64Array, t: number, wake: Wake): BallState => ({
  time: t,
  position: vec(y[0]!, y[1]!, y[2]!),
  velocity: vec(y[3]!, y[4]!, y[5]!),
  angularVelocity: vec(y[6]!, y[7]!, y[8]!),
  wake: { seed: wake.seed, phase1: y[9]!, phase2: y[10]!, vertical: wake.vertical },
});

const derivative = (y: Float64Array, o: Float64Array, p: Prepared, kappa: number): void => {
  const m = p.m;
  const vx = y[3]! - p.wx, vy = y[4]! - p.wy, vz = y[5]! - p.wz;
  const wx = y[6]!, wy = y[7]!, wz = y[8]!;
  const s = Math.hypot(vx, vy, vz);
  const w = Math.hypot(wx, wy, wz);
  const q = 0.5 * p.rho * p.area;
  let fx = 0, fy = 0, fz = 0;
  if (s > 1e-9) {
    const re = (2 * m.radiusM * s) / p.nu;
    const lo = Math.log(m.reynoldsLow);
    const t = smoothstep((Math.log(Math.max(re, 1)) - lo) / (Math.log(m.reynoldsHigh) - lo));
    const kd = -q * (m.cdSubcritical + (m.cdSupercritical - m.cdSubcritical) * t) * s;
    fx = kd * vx; fy = kd * vy; fz = kd * vz;
    if (w > 1e-12) {
      const km = (q * (m.radiusM * w * s)) / (m.liftSlope * m.radiusM * w + m.liftSaturation * s) / w;
      fx += km * (wy * vz - wz * vy); fy += km * (wz * vx - wx * vz); fz += km * (wx * vy - wy * vx);
    }
    const spin = (m.radiusM * w) / s;
    const amp = (q * s * s * m.floatAmplitude) / (1 + (spin / m.floatSpinCutoff) ** 2);
    if (amp > 0) {
      const ux = vx / s, uy = vy / s, uz = vz / s;
      let ex = uz, ey = 0, ez = -ux;
      let en = Math.hypot(ex, ez);
      if (en < 1e-6) { ex = 0; ey = -uz; ez = uy; en = Math.hypot(ey, ez); }
      ex /= en; ey /= en; ez /= en;
      const gx = uy * ez - uz * ey, gy = uz * ex - ux * ez, gz = ux * ey - uy * ex;
      const a1 = amp * Math.sin(y[9]!), a2 = amp * kappa * Math.sin(y[10]!);
      fx += a1 * ex + a2 * gx; fy += a1 * ey + a2 * gy; fz += a1 * ez + a2 * gz;
    }
  }
  const dphi = (2 * Math.PI * m.floatStrouhal * s) / (2 * m.radiusM);
  o[0] = y[3]!; o[1] = y[4]!; o[2] = y[5]!;
  o[3] = fx / p.mEff; o[4] = fy / p.mEff - p.gEff; o[5] = fz / p.mEff;
  const k = -p.kTorque * w;
  o[6] = k * wx; o[7] = k * wy; o[8] = k * wz;
  o[9] = dphi; o[10] = dphi * m.floatRatio;
};

class Stepper {
  private readonly k = [0, 1, 2, 3].map(() => new Float64Array(N));
  private readonly t = new Float64Array(N);
  readonly p: Prepared;readonly kappa: number;
  constructor(p: Prepared, kappa: number) {this.p=p;this.kappa=kappa;}
  step(y: Float64Array, h: number, out: Float64Array = y): void {
    const [k1, k2, k3, k4] = this.k as [Float64Array, Float64Array, Float64Array, Float64Array];
    const t = this.t;
    derivative(y, k1, this.p, this.kappa);
    for (let i = 0; i < N; i++) t[i] = y[i]! + 0.5 * h * k1[i]!;
    derivative(t, k2, this.p, this.kappa);
    for (let i = 0; i < N; i++) t[i] = y[i]! + 0.5 * h * k2[i]!;
    derivative(t, k3, this.p, this.kappa);
    for (let i = 0; i < N; i++) t[i] = y[i]! + h * k3[i]!;
    derivative(t, k4, this.p, this.kappa);
    for (let i = 0; i < N; i++) out[i] = y[i]! + (h / 6) * (k1[i]! + 2 * k2[i]! + 2 * k3[i]! + k4[i]!);
  }
}

/** 🧮️ Linear and angular acceleration of a state, for inspection and tests. */
export const accelerationOf = (state: BallState, env: FlightEnvironment): { readonly linear: Vec3; readonly angular: Vec3 } => {
  const o = new Float64Array(N);
  derivative(pack(state, new Float64Array(N)), o, prepare(env), state.wake.vertical);
  return { linear: vec(o[3]!, o[4]!, o[5]!), angular: vec(o[6]!, o[7]!, o[8]!) };
};

/** 👣️ One RK4 step of `dt` seconds. */
export const stepBall = (state: BallState, env: FlightEnvironment, dt: number): BallState => {
  const y = pack(state, new Float64Array(N));
  new Stepper(prepare(env), state.wake.vertical).step(y, dt);
  return unpack(y, state.time + dt, state.wake);
};

const contactOf = (surface: SimulateOptions["surface"], m: BallModel): { model: ContactModel; name: "floor" | "sand" } =>
  typeof surface === "object" ? { model: surface, name: "floor" } : surface === "sand" ? { model: m.sand, name: "sand" } : { model: m.floor, name: "floor" };

const impact = (y: Float64Array, m: BallModel, c: ContactModel): void => {
  const r = m.radiusM;
  const vn = y[4]!;
  const ux = y[3]! + r * y[8]!, uz = y[5]! - r * y[6]!;
  const us = Math.hypot(ux, uz);
  const jn = -(1 + c.restitution) * vn;
  const jt = Math.min(c.friction * jn, 0.4 * us);
  if (us > 1e-12) {
    const dx = -ux / us, dz = -uz / us;
    y[3] += jt * dx; y[5] += jt * dz;
    const k = (1.5 * jt) / r;
    y[8] += k * dx; y[6] -= k * dz;
  }
  y[4] = -c.restitution * vn;
};

const hermite = (p0: number, p1: number, v0: number, v1: number, h: number, u: number): number => {
  const u2 = u * u, u3 = u2 * u;
  return (2 * u3 - 3 * u2 + 1) * p0 + (u3 - 2 * u2 + u) * h * v0 + (-2 * u3 + 3 * u2) * p1 + (u3 - u2) * h * v1;
};

const classify = (p: Vec3, r: number, net: NetGeometry): { clearanceM: number; result: NetResult } => {
  const clearance = p.y - r - net.netHeightM;
  const ax = Math.abs(p.z);
  const top = net.netHeightM + (net.antennaHeightM ?? 0.8);
  if (ax > net.halfWidthM + r) return { clearanceM: clearance, result: "outside" };
  if (ax > net.halfWidthM - r && p.y - r < top && p.y + r > net.netHeightM) return { clearanceM: clearance, result: "antenna" };
  if (clearance < 0 && p.y + r > net.netHeightM - (net.bandM ?? 1)) return { clearanceM: clearance, result: "net" };
  return { clearanceM: clearance, result: "over" };
};

/** 🚀️ Integrates a flight with fixed-step RK4, locating floor or sand impacts and net crossings inside the step; deterministic for identical inputs. Honours `signal` and reports `progress`. */
export const simulate = (start: BallState, env: FlightEnvironment, options: SimulateOptions): Trajectory => {
  const dt = options.dt ?? DEFAULT_DT;
  const m = env.ball;
  const stepper = new Stepper(prepare(env), start.wake.vertical);
  const ground = options.surface === undefined ? undefined : contactOf(options.surface, m);
  const plane = ground ? -ground.model.sink : -Infinity;
  const maxBounces = options.maxBounces ?? 1;
  const net = options.net;
  const netX = net?.netX ?? 0;
  const mode = options.netContact ?? "deflect";
  const samples: BallState[] = [start];
  const events: BallEvent[] = [];
  const y = pack(start, new Float64Array(N));
  const next = new Float64Array(N);
  const probe = new Float64Array(N);
  let t = start.time;
  const end = start.time + options.duration;
  let bounces = 0;
  let reason: Trajectory["end"] = "duration";
  let steps = 0;
  while (t < end - 1e-12) {
    if ((steps++ & 255) === 0) {
      options.signal?.throwIfAborted();
      options.progress?.((t - start.time) / options.duration);
    }
    let h = Math.min(dt, end - t);
    stepper.step(y, h, next);
    let contact = false;
    if (ground && next[1]! - m.radiusM <= plane && y[1]! - m.radiusM > plane) {
      let lo = 0, hi = h;
      for (let i = 0; i < 48; i++) {
        const mid = 0.5 * (lo + hi);
        stepper.step(y, mid, probe);
        if (probe[1]! - m.radiusM <= plane) hi = mid; else lo = mid;
      }
      h = hi;
      stepper.step(y, h, next);
      contact = true;
    }
    if (net && y[0]! !== netX && Math.sign(y[0]! - netX) !== Math.sign(next[0]! - netX)) {
      const u = (netX - y[0]!) / (next[0]! - y[0]!);
      const position = vec(netX, hermite(y[1]!, next[1]!, y[4]!, next[4]!, h, u), hermite(y[2]!, next[2]!, y[5]!, next[5]!, h, u));
      const { clearanceM, result } = classify(position, m.radiusM, net);
      if (mode !== "pass" || result !== "net") events.push({ kind: "net", time: t + u * h, position, clearanceM, result });
      if (result === "net" && mode !== "pass") {
        if (mode === "stop") {
          t += h;
          y.set(next);
          samples.push(unpack(y, t, start.wake));
          reason = "net";
          break;
        }
        const side = Math.sign(y[0]! - netX);
        next[0] = netX + side * 1e-6;
        next[3] = -(net.restitution ?? 0.15) * next[3]!;
        next[4] = next[4]! * 0.5; next[5] = next[5]! * 0.5;
        for (let i = 6; i < 9; i++) next[i] = next[i]! * 0.5;
      }
    }
    t += h;
    y.set(next);
    samples.push(unpack(y, t, start.wake));
    if (contact && ground) {
      const speed = Math.hypot(y[3]!, y[4]!, y[5]!);
      impact(y, m, ground.model);
      bounces++;
      events.push({ kind: "bounce", time: t, position: vec(y[0]!, y[1]!, y[2]!), speed, surface: ground.name });
      if (y[4]! < 0.25) {
        y[4] = 0;
        events.push({ kind: "rest", time: t, position: vec(y[0]!, y[1]!, y[2]!) });
        samples.push(unpack(y, t, start.wake));
        reason = "rest";
        break;
      }
      samples.push(unpack(y, t, start.wake));
      if (bounces >= maxBounces) {
        reason = "bounces";
        break;
      }
    }
  }
  options.progress?.(1);
  return { dt, samples, events, end: reason };
};

/** 🎞️ State at `time` of a trajectory by cubic Hermite position between samples (linear velocity, spin and wake); clamps outside the span. */
export const sampleBall = (trajectory: Trajectory, time: number): BallState => {
  const s = trajectory.samples;
  if (time <= s[0]!.time) return s[0]!;
  if (time >= s[s.length - 1]!.time) return s[s.length - 1]!;
  let lo = 0, hi = s.length - 1;
  while (hi - lo > 1) {
    const mid = (lo + hi) >> 1;
    if (s[mid]!.time <= time) lo = mid; else hi = mid;
  }
  const a = s[lo]!, b = s[hi]!;
  const h = b.time - a.time;
  if (h <= 0) return b;
  const u = (time - a.time) / h;
  const mix = (p: Vec3, q: Vec3): Vec3 => vec(p.x + (q.x - p.x) * u, p.y + (q.y - p.y) * u, p.z + (q.z - p.z) * u);
  return {
    time,
    position: vec(hermite(a.position.x, b.position.x, a.velocity.x, b.velocity.x, h, u), hermite(a.position.y, b.position.y, a.velocity.y, b.velocity.y, h, u), hermite(a.position.z, b.position.z, a.velocity.z, b.velocity.z, h, u)),
    velocity: mix(a.velocity, b.velocity),
    angularVelocity: mix(a.angularVelocity, b.angularVelocity),
    wake: { seed: a.wake.seed, phase1: a.wake.phase1 + (b.wake.phase1 - a.wake.phase1) * u, phase2: a.wake.phase2 + (b.wake.phase2 - a.wake.phase2) * u, vertical: a.wake.vertical },
  };
};

/** 🎞️ The states of a timeline: explicit times, or `{ from, to, step }`. */
export const sampleTimeline = (trajectory: Trajectory, timeline: readonly number[] | { readonly from: number; readonly to: number; readonly step: number }): BallState[] => {
  if (Array.isArray(timeline)) return (timeline as readonly number[]).map(t => sampleBall(trajectory, t));
  const { from, to, step } = timeline as { from: number; to: number; step: number };
  const out: BallState[] = [];
  const n = Math.floor((to - from) / step + 1e-9);
  for (let i = 0; i <= n; i++) out.push(sampleBall(trajectory, from + i * step));
  return out;
};

/** 📦️ Simulates many flights in time slices of about 8 ms so the host stays responsive; rejects with the abort reason on cancellation and reports `progress(done, total)`. */
export const simulateBatch = async (jobs: readonly BatchJob[], control: { readonly signal?: AbortSignal; readonly progress?: (done: number, total: number) => void } = {}): Promise<Trajectory[]> => {
  const out: Trajectory[] = [];
  let slice = performance.now();
  for (const [i, job] of jobs.entries()) {
    control.signal?.throwIfAborted();
    out.push(simulate(job.start, job.env, { ...job.options, signal: control.signal }));
    control.progress?.(i + 1, jobs.length);
    if (performance.now() - slice > 8) {
      await new Promise<void>(resolve => setTimeout(resolve, 0));
      slice = performance.now();
    }
  }
  return out;
};

const fly = (start: BallState, stepper: Stepper, y: Float64Array, next: Float64Array, duration: number, dt: number): { end: BallState; apex: number } => {
  const n = Math.max(1, Math.ceil(duration / dt - 1e-9));
  const h = duration / n;
  pack(start, y);
  let apex = y[1]!;
  for (let i = 0; i < n; i++) {
    stepper.step(y, h, next);
    if (y[4]! > 0 && next[4]! <= 0) {
      let lo = 0, hi = 1;
      const d = (u: number): number => (6 * u * u - 6 * u) * y[1]! + (3 * u * u - 4 * u + 1) * h * y[4]! + (-6 * u * u + 6 * u) * next[1]! + (3 * u * u - 2 * u) * h * next[4]!;
      for (let k = 0; k < 50; k++) {
        const mid = 0.5 * (lo + hi);
        if (d(mid) > 0) lo = mid; else hi = mid;
      }
      apex = Math.max(apex, hermite(y[1]!, next[1]!, y[4]!, next[4]!, h, 0.5 * (lo + hi)));
    }
    apex = Math.max(apex, next[1]!);
    y.set(next);
  }
  return { end: unpack(y, start.time + duration, start.wake), apex };
};

/** 🎯️ Initial velocity that carries the ball from `from` to `to` on the full model within `toleranceM` (default 2 mm) for the given spin, wind and wake: Newton shooting with finite-difference Jacobians and backtracking. Give `flightTime` (3 unknowns) or `apexHeight` (4 unknowns, apex strictly above both ends). */
export const solveLaunch = (request: LaunchRequest): LaunchSolution => {
  const { from, to, spin, env } = request;
  const dt = request.dt ?? DEFAULT_DT;
  const tol = request.toleranceM ?? 0.002;
  const wake = request.wake ?? createWake(0);
  const g = env.gravity ?? GRAVITY;
  const stepper = new Stepper(prepare(env), wake.vertical);
  const y = new Float64Array(N), next = new Float64Array(N);
  const byApex = request.flightTime === undefined;
  if (byApex && (request.apexHeight === undefined || request.apexHeight <= Math.max(from.y, to.y) + 1e-3)) throw new RangeError("apexHeight must exceed both end heights; give flightTime for flat or descending shots");
  if (!byApex && !(request.flightTime! > 0)) throw new RangeError("flightTime must be positive");
  const apexTarget = request.apexHeight ?? 0;
  let T = request.flightTime ?? 0;
  const d = sub(to, from);
  let v: Vec3;
  if (byApex) {
    const vy = Math.sqrt(2 * g * (apexTarget - from.y));
    T = vy / g + Math.sqrt((2 * (apexTarget - to.y)) / g);
    v = vec(d.x / T, vy, d.z / T);
  } else v = vec(d.x / T, d.y / T + 0.5 * g * T, d.z / T);
  const run = (vel: Vec3, time: number): { residual: number[]; end: BallState; apex: number } => {
    const f = fly({ time: 0, position: from, velocity: vel, angularVelocity: spin, wake }, stepper, y, next, time, dt);
    const r = [f.end.position.x - to.x, f.end.position.y - to.y, f.end.position.z - to.z];
    if (byApex) r.push(f.apex - apexTarget);
    return { residual: r, end: f.end, apex: f.apex };
  };
  const size = (r: number[]): number => Math.hypot(r[0]!, r[1]!, r[2]!);
  const cost = (r: number[]): number => Math.max(size(r), byApex ? Math.abs(r[3]!) : 0);
  const n = byApex ? 4 : 3;
  let cur = run(v, T);
  let iterations = 0;
  const max = request.maxIterations ?? 40;
  const axes = [vec(1, 0, 0), vec(0, 1, 0), vec(0, 0, 1)];
  while (cost(cur.residual) > tol * 0.25 && iterations < max) {
    request.signal?.throwIfAborted();
    iterations++;
    const J: number[][] = Array.from({ length: n }, () => new Array<number>(n).fill(0));
    const delta = 1e-4;
    for (let c = 0; c < 3; c++) {
      const pert = run(add(v, scale(axes[c]!, delta)), T);
      for (let r = 0; r < n; r++) J[r]![c] = (pert.residual[r]! - cur.residual[r]!) / delta;
    }
    if (byApex) {
      J[0]![3] = cur.end.velocity.x; J[1]![3] = cur.end.velocity.y; J[2]![3] = cur.end.velocity.z;
    }
    const step = solveLinear(J, cur.residual.map(r => -r));
    if (!step) break;
    let lambda = 1;
    let accepted = false;
    for (let k = 0; k < 12 && !accepted; k++) {
      const vv = add(v, vec(step[0]! * lambda, step[1]! * lambda, step[2]! * lambda));
      const TT = byApex ? T + step[3]! * lambda : T;
      if (TT > 0.01) {
        const trial = run(vv, TT);
        if (cost(trial.residual) < cost(cur.residual)) {
          v = vv; T = TT; cur = trial; accepted = true;
        }
      }
      lambda *= 0.5;
    }
    if (!accepted) break;
  }
  return { velocity: v, flightTime: T, apexHeight: cur.apex, errorM: size(cur.residual), iterations, converged: cost(cur.residual) <= tol };
};

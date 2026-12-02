/** 📐️ Vectors, physical constants and small numeric helpers shared by every volleyball module.
 *
 * Model space is SI: metres, seconds, kilograms, radians. The one canonical frame of the subject (right-handed): origin at the court centre on the floor, `x` along the long axis toward the opponent side (net plane `x = 0`, our court at negative `x`), `y` up, `z` to the right of a player on our side facing the net. Vectors are plain
 * `{ x, y, z }` objects so they serialise to JSON unchanged.
 *
 * @see https://www.nist.gov/pml/special-publication-330 — standard acceleration of gravity 9.80665 m/s²
 * @see https://www.engineeringtoolbox.com/air-density-specific-weight-d_600.html — air 1.204 kg/m³ and ν 1.516e-5 m²/s at 20 °C, 101.325 kPa
 */

/** 🧭️ A 3D vector or point in metres, metres per second or radians per second. */
export interface Vec3 {
  readonly x: number;
  readonly y: number;
  readonly z: number;
}

/** 🌍️ Standard gravity in m/s². */
export const GRAVITY = 9.80665;

/** 🌬️ Air density at 20 °C and sea level in kg/m³. */
export const AIR_DENSITY = 1.204;

/** 🌬️ Kinematic viscosity of air at 20 °C in m²/s. */
export const KINEMATIC_VISCOSITY = 1.516e-5;

/** 🟰️ The zero vector. */
export const ZERO: Vec3 = { x: 0, y: 0, z: 0 };

/** ⬆️ The up axis (`y`). */
export const UP: Vec3 = { x: 0, y: 1, z: 0 };

/** 🧭️ Builds a vector. */
export const vec = (x: number, y: number, z: number): Vec3 => ({ x, y, z });

/** ➕️ `a + b`. */
export const add = (a: Vec3, b: Vec3): Vec3 => ({ x: a.x + b.x, y: a.y + b.y, z: a.z + b.z });

/** ➖️ `a − b`. */
export const sub = (a: Vec3, b: Vec3): Vec3 => ({ x: a.x - b.x, y: a.y - b.y, z: a.z - b.z });

/** ✖️ `a · s`. */
export const scale = (a: Vec3, s: number): Vec3 => ({ x: a.x * s, y: a.y * s, z: a.z * s });

/** ➕️ `a + b · s`. */
export const addScaled = (a: Vec3, b: Vec3, s: number): Vec3 => ({ x: a.x + b.x * s, y: a.y + b.y * s, z: a.z + b.z * s });

/** ⚫️ Dot product. */
export const dot = (a: Vec3, b: Vec3): number => a.x * b.x + a.y * b.y + a.z * b.z;

/** ✚️ Cross product `a × b`. */
export const cross = (a: Vec3, b: Vec3): Vec3 => ({ x: a.y * b.z - a.z * b.y, y: a.z * b.x - a.x * b.z, z: a.x * b.y - a.y * b.x });

/** 📏️ Euclidean length. */
export const norm = (a: Vec3): number => Math.hypot(a.x, a.y, a.z);

/** 🧭️ Unit vector, or `fallback` when `a` is shorter than `1e-12`. */
export const normalize = (a: Vec3, fallback: Vec3 = ZERO): Vec3 => {
  const n = norm(a);
  return n < 1e-12 ? fallback : scale(a, 1 / n);
};

/** 📏️ Distance between two points. */
export const distance = (a: Vec3, b: Vec3): number => norm(sub(a, b));

/** 🎚️ Linear interpolation `a + (b − a) t`. */
export const lerp = (a: Vec3, b: Vec3, t: number): Vec3 => ({ x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t, z: a.z + (b.z - a.z) * t });

/** 🧱️ Clamps `v` into `[lo, hi]`. */
export const clamp = (v: number, lo: number, hi: number): number => Math.min(hi, Math.max(lo, v));

/** 🌗️ Smoothstep `0 → 1` with zero slope at both ends. */
export const smoothstep = (t: number): number => {
  const u = clamp(t, 0, 1);
  return u * u * (3 - 2 * u);
};

/** 🔁️ Degrees to radians. */
export const radians = (degrees: number): number => (degrees * Math.PI) / 180;

/** 🔁️ Revolutions per second to radians per second. */
export const rps = (revolutions: number): number => revolutions * 2 * Math.PI;

/** 🎲️ Deterministic uniform generator in `[0, 1)` from a 32-bit seed (mulberry32). */
export const seededRandom = (seed: number): (() => number) => {
  let s = seed >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = s;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
};

/** 🧮️ Solves `A x = b` by Gaussian elimination with partial pivoting; returns `undefined` for a singular matrix. */
export const solveLinear = (a: number[][], b: number[]): number[] | undefined => {
  const n = b.length;
  const m = a.map((row, i) => [...row, b[i]!]);
  for (let c = 0; c < n; c++) {
    let p = c;
    for (let r = c + 1; r < n; r++) if (Math.abs(m[r]![c]!) > Math.abs(m[p]![c]!)) p = r;
    if (Math.abs(m[p]![c]!) < 1e-14) return undefined;
    [m[c], m[p]] = [m[p]!, m[c]!];
    for (let r = c + 1; r < n; r++) {
      const f = m[r]![c]! / m[c]![c]!;
      for (let k = c; k <= n; k++) m[r]![k]! -= f * m[c]![k]!;
    }
  }
  const x = new Array<number>(n).fill(0);
  for (let r = n - 1; r >= 0; r--) {
    let s = m[r]![n]!;
    for (let k = r + 1; k < n; k++) s -= m[r]![k]! * x[k]!;
    x[r] = s / m[r]![r]!;
  }
  return x;
};

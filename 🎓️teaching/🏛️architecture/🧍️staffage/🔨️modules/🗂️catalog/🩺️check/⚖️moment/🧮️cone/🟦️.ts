/** 🧮️ Feasibility of a ground wrench on rectangular contact patches: can the patches, within their physics, give the wrench that holds the body?
 *
 * A flat foot contact transmits (a) a normal force whose centre of pressure lies anywhere inside its patch, which gives roll and pitch moments only through that shift, (b) a tangential force inside the friction cone, and (c) a free moment about the contact normal, the torsional friction, up to `μ·N·r` with `r` the mean distance of the patch from its centre (uniform pressure).
 * The normal force of a patch is the sum of four corner loads `Nₖ ≥ 0` at the corners (every centre of pressure inside the rectangle is a convex combination of them, so the set is exact and linear); the tangential force of every contact is its normal load times one common ratio `α = R_t / N_total` (the same slip ratio under every foot, applied at the centre of pressure), which must lie inside the cone of every contact that carries load; the free moments are `τᵢ`, `|τᵢ| ≤ μᵢ rᵢ Σₖ Nᵢₖ`.
 * What cannot be met is the smallest `s` (metres, in units of the weight) so that every moment component of the wrench misses by at most `s·W`: a linear programme solved by a two phase simplex. `s = 0` means feasible; `s·W` above the tolerance is the proven shortfall, and its largest component names the cause (roll about the tangent, pitch about the second tangent, yaw about the normal).
 *
 * @see ../🟦️.ts — the rule that builds the wrench from a solved structure
 * @see https://doi.org/10.1109/TRO.2015.2405592 — Caron, Pham, Nakamura: the contact wrench cone of rectangular support areas
 * @see https://en.wikipedia.org/wiki/Simplex_algorithm */

type V3 = readonly [number, number, number];

/** 🦶️ A rectangular patch: its centre, the unit normal `n`, the tangents (`t` along the length, `t2` along the width), size and friction. */
export type Patch = { readonly id: string; readonly at: V3; readonly n: V3; readonly t: V3; readonly t2: V3; readonly lengthM: number; readonly widthM: number; readonly mu: number };

/** 🎯️ The wrench the ground must give, about the reference point `c`: force and moment (N, N·m). */
export type Required = { readonly force: V3; readonly moment: V3; readonly c: V3; readonly weightN: number };

/** 📐️ The outcome: the shortfall `s` in metres (times the weight in `shortfallNm`), the unmet moment per axis (N·m) and the cause when `shortfallNm` is positive; `friction` when the force alone cannot be held. */
export type Feasibility = { readonly shortfallNm: number; readonly unmetNm: V3; readonly cause?: "lateral" | "along" | "yaw" | "friction"; readonly alpha: number };

const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const comb = (a: V3, s: number, b: V3, u: number): V3 => [a[0] * s + b[0] * u, a[1] * s + b[1] * u, a[2] * s + b[2] * u];

/** 📏️ The mean distance from its centre of the points of a `lengthM × widthM` rectangle, the lever of the torsional friction of a uniformly pressed patch: `(2pq·d + p³·ln((q+d)/p) + q³·ln((p+d)/q)) / (6pq)` with half sides `p`, `q` and half diagonal `d` (a segment of length `l` gives `l/4`, a point 0). */
export function meanRadiusM(lengthM: number, widthM: number): number {
  const [p, q] = [lengthM / 2, widthM / 2];
  if (p === 0 || q === 0) return (p + q) / 2;
  const d = Math.hypot(p, q);
  return (2 * p * q * d + p ** 3 * Math.log((q + d) / p) + q ** 3 * Math.log((p + d) / q)) / (6 * p * q);
}

/** 🧱️ Minimises `cost·x` over `rows·x = rhs`, `x ≥ 0` by a dense two phase simplex with Bland's rule; `null` when infeasible. */
export function simplex(cost: readonly number[], rows: readonly (readonly number[])[], rhs: readonly number[]): number[] | null {
  const m = rows.length, n = cost.length, eps = 1e-10;
  const T = rows.map((row, i) => [...(rhs[i]! < 0 ? row.map((v) => -v) : row), ...Array.from({ length: m }, (_, j) => (j === i ? 1 : 0)), Math.abs(rhs[i]!)]);
  const basis = Array.from({ length: m }, (_, i) => n + i);
  const pivot = (r: number, c: number): void => {
    const p = T[r]![c]!;
    T[r] = T[r]!.map((v) => v / p);
    for (let i = 0; i < m; i++) if (i !== r && T[i]![c] !== 0) { const f = T[i]![c]!; T[i] = T[i]!.map((v, k) => v - f * T[r]![k]!); }
    basis[r] = c;
  };
  const run = (obj: readonly number[], limit: number): boolean => {
    for (let iter = 0; iter < 20000; iter++) {
      let enter = -1;
      for (let j = 0; j < limit && enter < 0; j++) {
        if (basis.includes(j)) continue;
        let reduced = obj[j]!;
        for (let i = 0; i < m; i++) reduced -= obj[basis[i]!]! * T[i]![j]!;
        if (reduced < -eps) enter = j;
      }
      if (enter < 0) return true;
      let leave = -1, best = Infinity;
      for (let i = 0; i < m; i++) if (T[i]![enter]! > eps) { const ratio = T[i]![n + m]! / T[i]![enter]!; if (ratio < best - eps || (Math.abs(ratio - best) <= eps && basis[i]! < basis[leave]!)) [best, leave] = [ratio, i]; }
      if (leave < 0) return false;
      pivot(leave, enter);
    }
    return false;
  };
  run([...Array.from({ length: n }, () => 0), ...Array.from({ length: m }, () => 1)], n + m);
  if (basis.reduce((sum, b, i) => sum + (b >= n ? T[i]![n + m]! : 0), 0) > 1e-9) return null;
  for (let i = 0; i < m; i++) if (basis[i]! >= n) { const c = T[i]!.slice(0, n).findIndex((v, j) => Math.abs(v) > 1e-9 && !basis.includes(j)); if (c >= 0) pivot(i, c); }
  if (!run([...cost, ...Array.from({ length: m }, () => 0)], n)) return null;
  const x = Array.from({ length: n }, () => 0);
  basis.forEach((b, i) => { if (b < n) x[b] = T[i]![n + m]!; });
  return x;
}

/** ⚖️ The smallest shortfall with which the patches give the wrench; see the module comment. Patches whose normals differ are not judged (`null`). */
export function supportFeasibility(patches: readonly Patch[], required: Required): Feasibility | null {
  if (patches.length === 0) return null;
  const n0 = patches[0]!.n;
  if (patches.some((p) => Math.hypot(p.n[0] - n0[0], p.n[1] - n0[1], p.n[2] - n0[2]) > 1e-9)) return null;
  const W = required.weightN;
  const R = required.force, normal = dot(R, n0);
  const failed = (): Feasibility => ({ shortfallNm: Infinity, unmetNm: [0, 0, 0], cause: "friction", alpha: Infinity });
  if (!(normal > 1e-9 * W)) return Math.hypot(...R) <= 1e-9 * W && Math.hypot(...required.moment) <= 1e-9 * W ? { shortfallNm: 0, unmetNm: [0, 0, 0], alpha: 0 } : failed();
  const slip = comb(R, 1 / normal, n0, -1);
  const alpha = Math.hypot(...slip);
  const usable = patches.filter((p) => p.mu >= alpha - 1e-12);
  if (usable.length === 0) return { ...failed(), alpha };
  const dirs = comb(n0, 1, slip, 1);
  const P = usable.length;
  const corner = (p: Patch, k: number): V3 => comb(comb(p.at, 1, p.t, ((k & 1 ? 1 : -1) * p.lengthM) / 2), 1, p.t2, ((k & 2 ? 1 : -1) * p.widthM) / 2);
  const lever = usable.flatMap((p) => [0, 1, 2, 3].map((k) => cross(comb(corner(p, k), 1, required.c, -1), dirs)));
  const nx = 4 * P, ntp = nx, ntm = nx + P, sCol = nx + 2 * P, uCol = sCol + 1, columns = uCol + 3;
  let slacks = 0;
  const rows: number[][] = [], rhs: number[] = [];
  const equal = (coefficients: ReadonlyMap<number, number>, value: number, atMost: boolean): void => {
    rows.push([...coefficients.entries()].reduce((r, [col, v]) => ((r[col] = v), r), [] as number[]));
    if (atMost) rows[rows.length - 1]![columns + slacks++] = 1;
    rhs.push(value);
  };
  equal(new Map(Array.from({ length: nx }, (_, i) => [i, 1] as const)), normal / W, false);
  const momentRow = (j: number, sign: 1 | -1): Map<number, number> => {
    const r = new Map<number, number>();
    for (let i = 0; i < nx; i++) r.set(i, sign * lever[i]![j]!);
    usable.forEach((p, i) => (r.set(ntp + i, sign * p.n[j]!), r.set(ntm + i, -sign * p.n[j]!)));
    return r;
  };
  for (let j = 0; j < 3; j++)
    for (const sign of [1, -1] as const)
      for (const bound of [sCol, uCol + j]) {
        const r = momentRow(j, sign);
        r.set(bound, -1);
        equal(r, (sign * required.moment[j]!) / W, true);
      }
  usable.forEach((p, i) => {
    const r = new Map<number, number>([[ntp + i, 1], [ntm + i, 1]]);
    for (let k = 0; k < 4; k++) r.set(4 * i + k, -p.mu * meanRadiusM(p.lengthM, p.widthM));
    equal(r, 0, true);
  });
  const width = columns + slacks;
  const dense = rows.map((r) => Array.from({ length: width }, (_, j) => r[j] ?? 0));
  const x = simplex(Array.from({ length: width }, (_, j) => (j === sCol ? 1 : j >= uCol && j < uCol + 3 ? 1e-6 : 0)), dense, rhs);
  if (x === null) return { ...failed(), alpha };
  const unmet: [number, number, number] = [0, 0, 0];
  for (let j = 0; j < 3; j++) {
    let m = -required.moment[j]! / W;
    for (let i = 0; i < nx; i++) m += x[i]! * lever[i]![j]!;
    usable.forEach((p, i) => (m += (x[ntp + i]! - x[ntm + i]!) * p.n[j]!));
    unmet[j] = m * W;
  }
  const shortfallNm = x[sCol]! * W;
  const t = usable[0]!.t, t2 = usable[0]!.t2;
  const parts: [number, "lateral" | "along" | "yaw"][] = [[Math.abs(dot(unmet, t)), "lateral"], [Math.abs(dot(unmet, t2)), "along"], [Math.abs(dot(unmet, n0)), "yaw"]];
  const cause = parts.reduce((a, b) => (b[0] > a[0] ? b : a))[1];
  return { shortfallNm, unmetNm: unmet, cause, alpha };
}

/** 🧵️ Compatibility of a straight member in its plane: the direct stiffness method of Euler-Bernoulli frame elements with the supports as Lagrange constraints, so a clamp plus any number of intermediate or tip supports, or a multi-span beam, gets its reactions from the compatibility of the deflections and not from statics alone.
 *
 * Local frame: `s` along the axis, `v` the in-plane normal, rotation positive from `s` towards `v`; loads and constraint points may lie off the axis or beyond the ends and ride on rigid arms. Nothing here knows about bones or the world.
 *
 * @see https://en.wikipedia.org/wiki/Direct_stiffness_method
 * @see ../🟦️.ts — the solver that feeds it and injects the reactions
 */

/** 📏️ A uniform line load over `[s0, s1]` in newtons per metre along the axis (`qs`) and the normal (`qv`). */
export type MemberLine = { readonly s0: number; readonly s1: number; readonly qs: number; readonly qv: number };

/** 📍️ A point force `(fs, fv)` at `(s, y)` and a couple `m` (positive from `s` towards `v`). */
export type MemberPoint = { readonly s: number; readonly y: number; readonly fs: number; readonly fv: number; readonly m: number };

/** 🔩️ One constraint row at `(s, y)`: the displacement of the point along `(ds, dv)`, or the rotation (`rotation`), is zero. */
export type MemberRow = { readonly s: number; readonly y: number; readonly ds: number; readonly dv: number; readonly rotation: boolean };

/** 📥️ The member: axis length, axial and bending stiffness, loads and constraint rows. */
export type MemberInput = { readonly length: number; readonly ea: number; readonly ei: number; readonly lines: readonly MemberLine[]; readonly points: readonly MemberPoint[]; readonly rows: readonly MemberRow[] };

/** 📤️ The force each constraint row exerts on the member (the row's direction for displacement rows, a couple for rotation rows), the nodal displacements `(s, w)` of the axis and the exact deflection line `deflectionAt(s)`: the cubic Hermite interpolation of the nodal values plus the particular solution `q x² (l - x)² / 24EI` of a uniform load on the element, so a constrained point has the deflection of its constraint and no integration error. */
export type MemberSolution = { readonly reactions: readonly number[]; readonly deflection: readonly { readonly s: number; readonly w: number }[]; readonly deflectionAt: (s: number) => number; readonly rank: number };

const NODE_MERGE = 1e-5;

/** 🧵️ Solves the member as a frame of one. Constraint rows that repeat an earlier one (a rigid support at the point of a rigid clamp) are dropped and carry no reaction; `rank` counts the independent rows. `null` when a load cannot be carried (a mechanism that is loaded). */
export function solveMember(input: MemberInput): MemberSolution | null {
  const solved = solveFrame({
    members: [{ direction: [1, 0], length: input.length, ea: input.ea, ei: input.ei, lines: input.lines, points: input.points }],
    rows: input.rows.map((r) => ({ terms: [{ member: 0, s: r.s, y: r.y, dx: r.ds, dy: r.dv, rotation: r.rotation ? 1 : 0 }] })),
  });
  return solved && { reactions: solved.reactions, rank: solved.rank, deflection: solved.deflection[0]!, deflectionAt: solved.deflectionAt[0]! };
}

/** 🖼️ One body of a planar frame in global plane coordinates: an elastic member (`ea` and `ei` positive, a length) along `direction` from its origin, or a rigid body (both zero) whose single node sits at the origin. Positions `s` and `y` of loads and rows are measured along `direction` and along its left normal from the origin. */
export type FrameMember = { readonly direction: readonly [number, number]; readonly length: number; readonly ea: number; readonly ei: number; readonly lines: readonly MemberLine[]; readonly points: readonly MemberPoint[] };

/** 🔩️ One term of a frame constraint row: the displacement of the point `(s, y)` of a member along the global direction `(dx, dy)`, plus `rotation` times its rotation. */
export type FrameTerm = { readonly member: number; readonly s: number; readonly y: number; readonly dx: number; readonly dy: number; readonly rotation: number };

/** 🔗️ A constraint row: the sum of its terms is zero (a support, or a joint that makes two bodies move together). */
export type FrameRow = { readonly terms: readonly FrameTerm[] };

/** 📥️ The frame: its bodies and constraint rows; `merge` is the relative distance (of the member length, at least a metre) within which load and row positions share one node, on a rigid arm (default 1e-5; a rig of many short load spans needs more to stay well conditioned). */
export type FrameInput = { readonly members: readonly FrameMember[]; readonly rows: readonly FrameRow[]; readonly merge?: number };

/** 📤️ The reaction of each row (the force along the row direction, or a couple), the number of independent rows, and per member the nodal `(s, w)` and the exact deflection line normal to the member axis. */
export type FrameSolution = { readonly reactions: readonly number[]; readonly rank: number; readonly deflection: readonly (readonly { readonly s: number; readonly w: number }[])[]; readonly deflectionAt: readonly ((s: number) => number)[] };

/** 🖼️ Solves a planar frame of elastic members and rigid bodies by the direct stiffness method; the rows are eliminated exactly (reduced echelon form), so the frame balances by construction. `null` when a load drives a mechanism. */
export function solveFrame(input: FrameInput): FrameSolution | null {
  const prepared = input.members.map((m) => {
    const elastic = m.ea > 0 && m.ei > 0 && m.length > 0;
    const clip = (s: number): number => Math.min(Math.max(s, 0), m.length);
    const cuts = elastic ? [0, m.length, ...m.lines.flatMap((l) => [clip(l.s0), clip(l.s1)]), ...m.points.map((p) => clip(p.s)), ...input.rows.flatMap((r) => r.terms.filter((t) => input.members[t.member] === m).map((t) => clip(t.s)))].sort((a, b) => a - b) : [0];
    const nodes = cuts.filter((s, i) => i === 0 || s - cuts[i - 1]! > (input.merge ?? NODE_MERGE) * Math.max(m.length, 1));
    const at = (s: number): number => {
      const c = clip(s);
      return nodes.reduce((best, x, i) => (Math.abs(x - c) < Math.abs(nodes[best]! - c) ? i : best), 0);
    };
    return { elastic, nodes, at };
  });
  const base: number[] = [];
  let dof = 0;
  prepared.forEach((p) => {
    base.push(dof);
    dof += 3 * p.nodes.length;
  });
  const a: number[][] = Array.from({ length: dof }, () => new Array<number>(dof).fill(0));
  const f = new Array<number>(dof).fill(0);
  const loaded = input.members.map((_, i) => new Array<number>(Math.max(prepared[i]!.nodes.length - 1, 0)).fill(0));
  input.members.forEach((m, mi) => {
    const { nodes, at, elastic } = prepared[mi]!;
    const [d0, d1] = m.direction;
    const [t0, t1] = [-d1, d0];
    const rot = [[d0, d1, 0], [t0, t1, 0], [0, 0, 1]];
    const basis = Array.from({ length: 6 }, (_, i) => Array.from({ length: 6 }, (__, j) => ((i < 3) === (j < 3) ? rot[i % 3]![j % 3]! : 0)));
    const rotate = (local: number[]): number[] => basis[0]!.map((_, i) => local.reduce((sum, x, r) => sum + basis[r]![i]! * x, 0));
    const clip = (s: number): number => Math.min(Math.max(s, 0), m.length);
    for (let e = 0; elastic && e + 1 < nodes.length; e++) {
      const l = nodes[e + 1]! - nodes[e]!;
      const k = m.ei / l ** 3;
      const axial = m.ea / l;
      const bending = [
        [12, 6 * l, -12, 6 * l],
        [6 * l, 4 * l * l, -6 * l, 2 * l * l],
        [-12, -6 * l, 12, -6 * l],
        [6 * l, 2 * l * l, -6 * l, 4 * l * l],
      ];
      const local = Array.from({ length: 6 }, () => new Array<number>(6).fill(0));
      for (const [i, j, v] of [[0, 0, axial], [0, 3, -axial], [3, 0, -axial], [3, 3, axial]] as const) local[i]![j]! += v;
      const index = [1, 2, 4, 5];
      for (let i = 0; i < 4; i++) for (let j = 0; j < 4; j++) local[index[i]!]![index[j]!]! += k * bending[i]![j]!;
      const left = local.map((row) => basis[0]!.map((_, j) => row.reduce((sum, x, b) => sum + x * basis[b]![j]!, 0)));
      const global = basis[0]!.map((_, i) => left[0]!.map((__, j) => basis.reduce((sum, row, r) => sum + row[i]! * left[r]![j]!, 0)));
      const mid = (nodes[e]! + nodes[e + 1]!) / 2;
      const fl = new Array<number>(6).fill(0);
      for (const line of m.lines) {
        if (!(clip(line.s0) <= mid && mid <= clip(line.s1)) || line.s1 - line.s0 <= 0) continue;
        const { qs, qv } = line;
        loaded[mi]![e]! += qv;
        fl[0]! += (qs * l) / 2;
        fl[3]! += (qs * l) / 2;
        fl[1]! += (qv * l) / 2;
        fl[2]! += (qv * l * l) / 12;
        fl[4]! += (qv * l) / 2;
        fl[5]! += (-qv * l * l) / 12;
      }
      const fg = rotate(fl);
      const own = [3 * e, 3 * e + 1, 3 * e + 2, 3 * e + 3, 3 * e + 4, 3 * e + 5].map((x) => base[mi]! + x);
      for (let i = 0; i < 6; i++) {
        f[own[i]!]! += fg[i]!;
        for (let j = 0; j < 6; j++) a[own[i]!]![own[j]!]! += global[i]![j]!;
      }
    }
    for (const p of m.points) {
      const i = at(p.s);
      const arm = p.s - nodes[i]!;
      const o = base[mi]! + 3 * i;
      f[o]! += p.fs * d0 + p.fv * t0;
      f[o + 1]! += p.fs * d1 + p.fv * t1;
      f[o + 2]! += p.m + arm * p.fv - p.y * p.fs;
    }
  });
  const c: number[][] = input.rows.map((row) => {
    const out = new Array<number>(dof).fill(0);
    for (const term of row.terms) {
      const { nodes, at } = prepared[term.member]!;
      const [d0, d1] = input.members[term.member]!.direction;
      const i = at(term.s);
      const along = term.s - nodes[i]!;
      const arm: [number, number] = [along * d0 - term.y * d1, along * d1 + term.y * d0];
      const o = base[term.member]! + 3 * i;
      out[o]! += term.dx;
      out[o + 1]! += term.dy;
      out[o + 2]! += -term.dx * arm[1] + term.dy * arm[0] + term.rotation;
    }
    return out;
  });
  const reduced = reduce(c, dof);
  const { pivots, free, echelon, kept } = reduced;
  const t: number[][] = Array.from({ length: dof }, () => new Array<number>(free.length).fill(0));
  free.forEach((column, k) => (t[column]![k] = 1));
  pivots.forEach((column, row) => free.forEach((other, k) => (t[column]![k] = -echelon[row]![other]!)));
  const times = (m: number[][], v: number[]): number[] => m.map((row) => row.reduce((sum, x, j) => sum + x * v[j]!, 0));
  const kt = a.map((row) => {
    const out = new Array<number>(free.length).fill(0);
    row.forEach((x, j) => {
      if (x !== 0) t[j]!.forEach((y, k) => (out[k]! += x * y));
    });
    return out;
  });
  const kr = free.map(() => new Array<number>(free.length).fill(0));
  t.forEach((row, j) => row.forEach((x, i) => x !== 0 && kt[j]!.forEach((y, k) => (kr[i]![k]! += x * y))));
  const fr = free.map((_, i) => f.reduce((sum, x, j) => sum + t[j]![i]! * x, 0));
  const ridge = 1e-10 * Math.max(0, ...kr.map((row, i) => row[i]!));
  const weight = kr.map((row, i) => 1 / Math.sqrt(row[i]! > 0 ? row[i]! : 1));
  const scaledSolve = (matrix: number[][], b: number[]): number[] | null => {
    const y = solveDense(matrix.map((row, i) => row.map((x, j) => x * weight[i]! * weight[j]!)), b.map((x, i) => x * weight[i]!));
    return y && y.map((x, i) => x * weight[i]!);
  };
  const solveRefined = (matrix: number[][]): number[] | null => {
    let x = scaledSolve(matrix, fr);
    for (let pass = 0; x && pass < 3; pass++) {
      const r = fr.map((b, i) => b - matrix[i]!.reduce((sum, v, j) => sum + v * x![j]!, 0));
      const dx = scaledSolve(matrix, r);
      if (!dx) break;
      x = x.map((v, i) => v + dx[i]!);
    }
    return x;
  };
  const dr = free.length === 0 ? [] : (solveRefined(kr) ?? solveRefined(kr.map((row, i) => row.map((x, j) => (i === j ? x + ridge : x)))));
  if (!dr) return null;
  const d = times(t, dr);
  const g = times(a, d).map((value, j) => value - f[j]!);
  const balance = free.map((_, i) => g.reduce((sum, x, j) => sum + t[j]![i]! * x, 0));
  if (Math.hypot(...balance) > 1e-6 * (Math.hypot(...f) + 1e-300)) return null;
  const rho = solveDense(pivots.map((column) => kept.map((row) => c[row]![column]!)), pivots.map((column) => g[column]!));
  if (!rho) return null;
  const reactions = input.rows.map((_, j) => (kept.includes(j) ? rho[kept.indexOf(j)]! : 0));
  const local = input.members.map((m, mi) => {
    const [d0, d1] = m.direction;
    return prepared[mi]!.nodes.map((_, i) => {
      const o = base[mi]! + 3 * i;
      return { u: d[o]! * d0 + d[o + 1]! * d1, w: -d[o]! * d1 + d[o + 1]! * d0, theta: d[o + 2]! };
    });
  });
  const deflectionAt = input.members.map((m, mi) => {
    const { nodes } = prepared[mi]!;
    return (s: number): number => {
      if (nodes.length < 2) return local[mi]![0]!.w;
      const above = nodes.findIndex((x) => x > s);
      const e = above < 0 ? nodes.length - 2 : Math.max(above - 1, 0);
      const l = nodes[e + 1]! - nodes[e]!;
      const x = Math.min(Math.max(s - nodes[e]!, 0), l);
      const xi = x / l;
      const [w1, t1, w2, t2] = [local[mi]![e]!.w, local[mi]![e]!.theta, local[mi]![e + 1]!.w, local[mi]![e + 1]!.theta];
      const hermite = (1 - 3 * xi ** 2 + 2 * xi ** 3) * w1 + l * (xi - 2 * xi ** 2 + xi ** 3) * t1 + (3 * xi ** 2 - 2 * xi ** 3) * w2 + l * (xi ** 3 - xi ** 2) * t2;
      return hermite + (loaded[mi]![e]! * x ** 2 * (l - x) ** 2) / (24 * m.ei);
    };
  });
  return { reactions, rank: kept.length, deflection: local.map((nodesLocal, mi) => nodesLocal.map((n, i) => ({ s: prepared[mi]!.nodes[i]!, w: n.w }))), deflectionAt };
}

/** 🧮️ Row-reduces the constraint rows to reduced echelon form with pivoting; a row that depends on the earlier ones is skipped (`kept` lists the others). */
function reduce(rows: number[][], columns: number): { pivots: number[]; kept: number[]; free: number[]; echelon: number[][] } {
  const m = rows.map((row) => [...row]);
  const scale = m.reduce((top, row) => row.reduce((most, x) => Math.max(most, Math.abs(x)), top), 1);
  const pivots: number[] = [];
  const kept: number[] = [];
  for (let r = 0; r < m.length; r++) {
    let column = -1;
    let best = 1e-12 * scale;
    for (let j = 0; j < columns; j++) if (Math.abs(m[r]![j]!) > best) [best, column] = [Math.abs(m[r]![j]!), j];
    if (column < 0) continue;
    const pivot = m[r]![column]!;
    m[r] = m[r]!.map((x) => x / pivot);
    for (let o = 0; o < m.length; o++) {
      if (o === r) continue;
      const factor = m[o]![column]!;
      if (factor !== 0) m[o] = m[o]!.map((x, j) => x - factor * m[r]![j]!);
    }
    pivots.push(column);
    kept.push(r);
  }
  return { pivots, kept, free: Array.from({ length: columns }, (_, j) => j).filter((j) => !pivots.includes(j)), echelon: kept.map((r) => m[r]!) };
}

function solveDense(a: number[][], b: number[]): number[] | null {
  const n = b.length;
  const m = a.map((row, i) => [...row, b[i]!]);
  const rowScale = a.map((row) => Math.max(...row.map(Math.abs)));
  for (let c = 0; c < n; c++) {
    let p = c;
    for (let r = c + 1; r < n; r++) if (Math.abs(m[r]![c]!) > Math.abs(m[p]![c]!)) p = r;
    if (Math.abs(m[p]![c]!) <= 1e-12 * rowScale[p]!) return null;
    [m[c], m[p]] = [m[p]!, m[c]!];
    [rowScale[c], rowScale[p]] = [rowScale[p]!, rowScale[c]!];
    for (let r = c + 1; r < n; r++) {
      const factor = m[r]![c]! / m[c]![c]!;
      if (factor === 0) continue;
      for (let j = c; j <= n; j++) m[r]![j]! -= factor * m[c]![j]!;
    }
  }
  const x = new Array<number>(n).fill(0);
  for (let r = n - 1; r >= 0; r--) {
    let sum = m[r]![n]!;
    for (let j = r + 1; j < n; j++) sum -= m[r]![j]! * x[j]!;
    x[r] = sum / m[r]![r]!;
  }
  return x;
}

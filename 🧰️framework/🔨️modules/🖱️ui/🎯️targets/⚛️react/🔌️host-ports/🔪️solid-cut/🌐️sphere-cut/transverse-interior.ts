import { generateTransverseBelt, type BeltCap, type BeltResult } from "./transverse-belt.ts";
import { appendCutCavities } from "./multi-cut-cavities.ts";
import type { MultiAxisOptions, MultiAxisProgress, MultiAxisResult } from "./multi-axis-cut.ts";
import type { SphereCutResult, SphereCutSphere, SphereCutVector } from "./🟦️.ts";

type Exact = [bigint, bigint, bigint];
type Result = MultiAxisResult & { mutualRim: SphereCutResult["rim"] };
const dot = (a: SphereCutVector, b: SphereCutVector) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: SphereCutVector, b: SphereCutVector): SphereCutVector => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

function circle(first: SphereCutSphere, second: SphereCutSphere, origin: SphereCutVector, count: number): BeltCap {
  const delta: SphereCutVector = [second.center[0] - first.center[0], second.center[1] - first.center[1], second.center[2] - first.center[2]], distance = Math.hypot(...delta), scale = Math.max(distance, first.radius, second.radius), d = distance / scale, r = first.radius / scale, t = second.radius / scale;
  if (!Number.isFinite(distance) || !(d > Math.abs(r - t) + 128 * Number.EPSILON && d < r + t - 128 * Number.EPSILON)) throw new RangeError("Interior seam requires strict transverse intersections");
  const a = (d + (r - t) * (r + t) / d) / 2, h = Math.sqrt((r - a) * (r + a)) * scale, axis: SphereCutVector = [delta[0] / distance, delta[1] / distance, delta[2] / distance];
  const raw = cross(axis, Math.abs(axis[0]) < 0.8 ? [1, 0, 0] : [0, 1, 0]), length = Math.hypot(...raw), u: SphereCutVector = [raw[0] / length, raw[1] / length, raw[2] / length], v = cross(axis, u);
  const center: SphereCutVector = [first.center[0] - origin[0] + axis[0] * a * scale, first.center[1] - origin[1] + axis[1] * a * scale, first.center[2] - origin[2] + axis[2] * a * scale];
  const points = Array.from({ length: count }, (_, i): SphereCutVector => { const phi = 2 * Math.PI * i / count, c = Math.cos(phi), s = Math.sin(phi); return [center[0] + h * (u[0] * c + v[0] * s), center[1] + h * (u[1] * c + v[1] * s), center[2] + h * (u[2] * c + v[2] * s)]; });
  return { center, axis, u, v, radius: h, points };
}

/** 🪢 Builds three certified belts sharing both stock rims and an interior cutter seam. */
export function* generateInteriorTransverseCut(subject: SphereCutSphere, cutters: readonly [SphereCutSphere, SphereCutSphere], options: MultiAxisOptions, cavities: readonly SphereCutSphere[] = []): Generator<MultiAxisProgress, Result, void> {
  subject = { center: [...subject.center], radius: subject.radius };
  cutters = [{ center: [...cutters[0].center], radius: cutters[0].radius }, { center: [...cutters[1].center], radius: cutters[1].radius }];
  options = { ...options };
  cavities = cavities.map((cut) => ({ center: [...cut.center], radius: cut.radius }));
  const { maxAngle, maxTriangles, maxChecks } = options;
  if (![...subject.center, subject.radius, maxAngle, maxTriangles, maxChecks].every(Number.isFinite) || !(subject.radius > 0) || !(maxAngle > 0 && maxAngle <= Math.PI / 2) || !Number.isSafeInteger(maxTriangles) || maxTriangles <= 0 || !Number.isSafeInteger(maxChecks) || maxChecks < 1 || maxChecks > 2000000) throw new RangeError("Invalid interior overlap input or budget");
  const n = Math.max(4, Math.ceil(2 * Math.PI / maxAngle));
  if (n > 128) throw new RangeError("Interior seam exceeds sampling budget");
  const rims = [circle(subject, cutters[0], subject.center, n), circle(subject, cutters[1], subject.center, n)] as const, seam = circle(cutters[0], cutters[1], subject.center, n);
  const projection = dot(seam.center, seam.axis), perpendicular = Math.hypot(seam.center[0] - projection * seam.axis[0], seam.center[1] - projection * seam.axis[1], seam.center[2] - projection * seam.axis[2]);
  const farthest = Math.hypot(projection, perpendicular + seam.radius), margin = 2 * Math.sqrt(3) * (subject.radius * 2 ** -23 + 2 ** -149);
  if (!Number.isFinite(farthest) || !(farthest < subject.radius - margin)) throw new RangeError("Cutter seam must lie strictly inside stock");
  const reversed: BeltCap = { ...seam, axis: [-seam.axis[0], -seam.axis[1], -seam.axis[2]], v: [-seam.v[0], -seam.v[1], -seam.v[2]], points: seam.points.map((_, i) => seam.points[(n - i) % n]) };
  const local = (cut: SphereCutSphere): SphereCutSphere => ({ center: [cut.center[0] - subject.center[0], cut.center[1] - subject.center[1], cut.center[2] - subject.center[2]], radius: cut.radius });
  const specs = [[local(subject), rims], [local(cutters[0]), [rims[0], seam]], [local(cutters[1]), [rims[1], reversed]]] as const;
  const belts: BeltResult[] = []; let checks = 0;
  for (const [sphere, caps] of specs) {
    const generator = generateTransverseBelt(sphere, caps, { maxAngle, maxChecks: maxChecks - checks });
    for (;;) {
      const step = generator.next();
      if (step.done === true) { belts.push(step.value); checks += step.value.checks; break; }
      yield { phase: "hull", completed: checks + (step.value.phase === "sampling" ? 0 : step.value.completed), total: maxChecks };
    }
  }
  const positions = [...belts[0].positions], subjectIndices = [...belts[0].indices], cutterIndices: [number[], number[]] = [[], []], seamIds: number[] = [];
  for (let k = 0; k < 2; k++) {
    const belt = belts[k + 1], mapping: number[] = [];
    for (let i = 0; i < belt.positions.length / 3; i++) {
      if (i < n) mapping[i] = k * n + i;
      else if (i < 2 * n && k === 1) mapping[i] = seamIds[(n - (i - n)) % n];
      else { mapping[i] = positions.length / 3; positions.push(...belt.positions.slice(3 * i, 3 * i + 3)); if (i < 2 * n) seamIds.push(mapping[i]); }
    }
    for (let i = 0; i < belt.indices.length; i += 3) cutterIndices[k].push(mapping[belt.indices[i]], mapping[belt.indices[i + 2]], mapping[belt.indices[i + 1]]);
    yield { phase: "assembly", completed: k + 1, total: 2 };
  }
  if ((subjectIndices.length + cutterIndices[0].length + cutterIndices[1].length) / 3 > maxTriangles) throw new RangeError("Interior overlap exceeds triangle budget");
  const view = new DataView(new ArrayBuffer(4));
  const exact = (value: number): bigint => { view.setFloat32(0, value); const bits = view.getUint32(0), exponent = (bits >>> 23) & 255, mantissa = bits & 0x7fffff; if (exponent === 255) throw new RangeError("Unrepresentable interior vertex"); const integer = exponent === 0 ? BigInt(mantissa) : BigInt(mantissa | 0x800000) << BigInt(exponent - 1); return bits >>> 31 ? -integer : integer; };
  const points: Exact[] = []; for (let i = 0; i < positions.length; i += 3) points.push([exact(positions[i]), exact(positions[i + 1]), exact(positions[i + 2])]);
  const sub = (a: Exact, b: Exact): Exact => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], crossExact = (a: Exact, b: Exact): Exact => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], dotExact = (a: Exact, b: Exact) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const charge = () => { if (++checks > maxChecks) throw new RangeError("Interior overlap certification exceeds work budget"); };
  let lastYield = checks;
  const edges = new Map<string, { count: number; direction: number }>();
  for (const group of [subjectIndices, ...cutterIndices]) for (let i = 0; i < group.length; i += 3) for (let j = 0; j < 3; j++) { const a = group[i + j], b = group[i + (j + 1) % 3], key = `${Math.min(a, b)}:${Math.max(a, b)}`, edge = edges.get(key) ?? { count: 0, direction: 0 }; edge.count++; edge.direction += a < b ? 1 : -1; edges.set(key, edge); }
  if ([...edges.values()].some((edge) => edge.count !== 2 || edge.direction !== 0)) throw new RangeError("Interior overlap mesh is not oriented and watertight");
  const cutterVertices = [...new Set(cutterIndices.flat())];
  for (let i = 0; i < subjectIndices.length; i += 3) {
    const a = subjectIndices[i], b = subjectIndices[i + 1], c = subjectIndices[i + 2], normal = crossExact(sub(points[b], points[a]), sub(points[c], points[a]));
    for (const id of cutterVertices) {
      charge(); const side = dotExact(normal, sub(points[id], points[a]));
      if (side > 0n || side === 0n && id !== a && id !== b && id !== c) throw new RangeError("Interior cutter crosses stock");
      if (checks - lastYield >= 256) { lastYield = checks; yield { phase: "certification", completed: checks, total: maxChecks }; }
    }
  }
  const separated = (axis: Exact, left: number[], right: number[], shared: Set<number>): boolean => {
    if (axis.every((v) => v === 0n)) return false;
    charge(); const av = left.map((id) => dotExact(points[id], axis)), bv = right.map((id) => dotExact(points[id], axis));
    const minA = av.reduce((a, b) => a < b ? a : b), maxA = av.reduce((a, b) => a > b ? a : b), minB = bv.reduce((a, b) => a < b ? a : b), maxB = bv.reduce((a, b) => a > b ? a : b);
    if (maxA < minB || maxB < minA) return true;
    const touch = (A: number[], B: number[]) => {
      if (A.every((id) => shared.has(id)) && B.every((id) => shared.has(id))) return true;
      if (A.length === 1 && shared.has(A[0]) || B.length === 1 && shared.has(B[0])) return true;
      if (A.length !== 2 || B.length !== 2) return false;
      const common = A.find((id) => B.includes(id) && shared.has(id)); if (common === undefined) return false;
      const u = sub(points[A.find((id) => id !== common)!], points[common]), v = sub(points[B.find((id) => id !== common)!], points[common]);
      return crossExact(u, v).some((value) => value !== 0n) || dotExact(u, v) <= 0n;
    };
    if (maxA === minB) return touch(left.filter((_, i) => av[i] === maxA), right.filter((_, i) => bv[i] === minB));
    if (maxB === minA) return touch(left.filter((_, i) => av[i] === minA), right.filter((_, i) => bv[i] === maxB));
    return false;
  };
  for (let i = 0; i < cutterIndices[0].length; i += 3) for (let j = 0; j < cutterIndices[1].length; j += 3) {
    charge(); const left = cutterIndices[0].slice(i, i + 3), right = cutterIndices[1].slice(j, j + 3), shared = new Set(left.filter((id) => right.includes(id)));
    let disjoint = false;
    for (let axis = 0; axis < 3; axis++) { const A = left.map((id) => positions[3 * id + axis]), B = right.map((id) => positions[3 * id + axis]); if (Math.max(...A) < Math.min(...B) || Math.max(...B) < Math.min(...A)) { disjoint = true; break; } }
    if (!disjoint) {
      const le = left.map((id, q) => sub(points[left[(q + 1) % 3]], points[id])), re = right.map((id, q) => sub(points[right[(q + 1) % 3]], points[id])), na = crossExact(le[0], le[1]), nb = crossExact(re[0], re[1]), axes: Exact[] = [na, nb];
      for (const x of le) for (const y of re) axes.push(crossExact(x, y));
      for (const edge of [...le, ...re]) { axes.push(crossExact(na, edge)); axes.push(crossExact(nb, edge)); }
      if (shared.size === 2) { const common = [...shared], apexA = left.find((id) => !shared.has(id))!, apexB = right.find((id) => !shared.has(id))!, e = sub(points[common[1]], points[common[0]]), av = sub(points[apexA], points[common[0]]), bv = sub(points[apexB], points[common[0]]); axes.push(crossExact(e, [av[0] + bv[0], av[1] + bv[1], av[2] + bv[2]])); }
      disjoint = axes.some((axis) => separated(axis, left, right, shared));
      if (!disjoint) throw new RangeError("Interior cutter patches intersect beyond their shared seam");
    }
    if (checks - lastYield >= 256) { lastYield = checks; yield { phase: "certification", completed: checks, total: maxChecks }; }
  }
  const cavityWork = appendCutCavities(subject, cutters, cavities, options, { positions, subjectIndices, cutterIndices }, maxChecks - checks);
  let cavityIndices: number[][];
  for (;;) { const step = cavityWork.next(); if (step.done === true) { cavityIndices = step.value; break; } yield { phase: "certification", completed: checks + (maxChecks - checks) * step.value, total: maxChecks }; }
  yield { phase: "certification", completed: maxChecks, total: maxChecks };
  const rim = (cap: BeltCap): SphereCutResult["rim"] => ({ center: cap.center, axis: cap.axis, u: cap.u, v: cap.v, radius: cap.radius, count: n });
  return { origin: [...subject.center], positions, subjectIndices, cutterIndices, cavityIndices, rims: rims.map(rim), mutualRim: rim(seam), sampling: { maxAngle, maxEdgeAngle: Math.max(...belts.map((belt) => belt.maxEdgeAngle)), longitudeSegments: n } };
}

import { generateSphereCut, type SphereCutOptions, type SphereCutResult, type SphereCutSphere, type SphereCutVector } from "./🟦️.ts";

export type SphereUnionOptions = SphereCutOptions & { maxChecks: number };
export type SphereUnionProgress = { phase: "patches" | "certification"; completed: number; total: number };
export type SphereUnionResult = { origin: SphereCutVector; positions: number[]; sphereIndices: [number[], number[]]; rim: SphereCutResult["rim"]; sampling: { maxAngle: number; maxEdgeAngle: number; longitudeSegments: number; sphereRings: [number, number] } };
type ExactPoint = [bigint, bigint, bigint];

/** 🫧 Builds the certified Float32 boundary of two strictly transverse overlapping spheres. */
export function* generateSphereUnionBoundary(first: SphereCutSphere, second: SphereCutSphere, options: SphereUnionOptions, origin: SphereCutVector = first.center): Generator<SphereUnionProgress, SphereUnionResult, void> {
  first = { center: [...first.center], radius: first.radius }; second = { center: [...second.center], radius: second.radius }; options = { ...options }; origin = [...origin];
  const { maxAngle, maxTriangles, maxChecks } = options;
  if (![...first.center, ...second.center, ...origin, first.radius, second.radius, maxAngle, maxTriangles, maxChecks].every(Number.isFinite) || first.radius <= 0 || second.radius <= 0 || maxAngle <= 0 || maxAngle > Math.PI / 2 || !Number.isSafeInteger(maxTriangles) || maxTriangles <= 0 || !Number.isSafeInteger(maxChecks) || maxChecks < 1 || maxChecks > 2000000) throw new RangeError("Invalid sphere union input or budget");
  const delta: SphereCutVector = [second.center[0] - first.center[0], second.center[1] - first.center[1], second.center[2] - first.center[2]], distance = Math.hypot(...delta), scale = Math.max(first.radius, second.radius, distance);
  if (!Number.isFinite(distance) || distance === 0 || !Number.isFinite(scale) || Math.max(first.radius, second.radius) > 1024 * Math.min(first.radius, second.radius)) throw new RangeError("Unrepresentable sphere union separation");
  const r = first.radius / scale, t = second.radius / scale, d = distance / scale;
  if (!(d > Math.abs(r - t) + 64 * Number.EPSILON && d < r + t - 64 * Number.EPSILON)) throw new RangeError("Spheres must intersect strictly and transversely");
  const a = (d + ((r - t) * (r + t)) / d) / 2, h = Math.sqrt((r - a) * (r + a));
  let longitude = Math.max(4, Math.ceil(2 * Math.PI / maxAngle));
  if (longitude % 2) longitude++;
  if (!Number.isSafeInteger(longitude) || longitude > 512) throw new RangeError("Sphere union sampling exceeds work budget");
  const angle = Math.min(maxAngle, 2 * Math.PI / (longitude - 0.125));
  if (Math.max(4, Math.ceil(2 * Math.PI / angle)) !== longitude) throw new RangeError("Unrepresentable sphere union sampling");
  const subjectAngles = [Math.atan2(h, a), Math.atan2(h, d - a)], innerAngles = [Math.atan2(h, a - d), Math.atan2(h, -a)];
  const rings = subjectAngles.map((value) => Math.max(1, Math.ceil((Math.PI - value) / angle))) as [number, number];
  const innerRings = innerAngles.map((value) => Math.max(1, Math.ceil((Math.PI - value) / angle)));
  const triangles = longitude * (2 * (rings[0] + rings[1]) - 2), vertices = longitude * (rings[0] + rings[1] - 1) + 2;
  const faceCounts = rings.map((value) => longitude * (2 * value - 1));
  if (!Number.isSafeInteger(triangles) || triangles > maxTriangles || vertices > 1536 || faceCounts[0] * faceCounts[1] > 1000000 || rings.some((value, i) => longitude * (2 * (value + innerRings[i]) - 2) > Math.min(maxTriangles, 30000))) throw new RangeError("Sphere union sampling exceeds work budget");
  const centerOffsets = [first, second].map((s) => [s.center[0] - origin[0], s.center[1] - origin[1], s.center[2] - origin[2]] as SphereCutVector);
  const coordScale = Math.max(first.radius, second.radius, ...centerOffsets.flatMap((c) => c.map(Math.abs)));
  const roundingMargin = 2 * Math.sqrt(3) * (coordScale * 2 ** -23 + 2 ** -149);
  const feature = Math.min(h * scale, first.radius * Math.sin((Math.PI - subjectAngles[0]) / rings[0]), second.radius * Math.sin((Math.PI - subjectAngles[1]) / rings[1])) * Math.sin(Math.PI / longitude);
  if (!Number.isFinite(coordScale) || coordScale + roundingMargin > 3.4028234663852886e38 || !(feature > 2 * roundingMargin)) throw new RangeError("Sphere union exceeds Float32 precision");
  const cuts: SphereCutResult[] = [], patchTotal = rings[0] + rings[1] + innerRings[0] + innerRings[1];
  let done = 0;
  for (const [subject, cutter] of [[first, second], [second, first]]) {
    const gen = generateSphereCut(subject, cutter, { maxAngle: angle, maxTriangles });
    let step = gen.next();
    while (step.done !== true) { yield { phase: "patches", completed: done + step.value.completedRings, total: patchTotal }; step = gen.next(); }
    done += step.value.sampling.subjectRings + step.value.sampling.cutterRings;
    if (step.value.sampling.longitudeSegments !== longitude) throw new RangeError("Inconsistent sphere union rim sampling");
    cuts.push(step.value);
  }
  const positions: number[] = [], sphereIndices: [number[], number[]] = [[], []], sphereVertices: [number[], number[]] = [[], []], occupied = new Set<string>();
  const append = (p: number[]): number => { const q = p.map(Math.fround), key = q.join(":"); if (!q.every(Number.isFinite) || occupied.has(key) || positions.length / 3 >= 1536) throw new RangeError("Collapsed or excessive Float32 union vertices"); occupied.add(key); const id = positions.length / 3; positions.push(...q); return id; };
  for (let j = 0; j < longitude; j++) append([cuts[0].positions[3 * j] + centerOffsets[0][0], cuts[0].positions[3 * j + 1] + centerOffsets[0][1], cuts[0].positions[3 * j + 2] + centerOffsets[0][2]]);
  for (let k = 0; k < 2; k++) {
    const remap = new Map<number, number>();
    for (let j = 0; j < longitude; j++) { const id = k === 0 ? j : (longitude / 2 - j + longitude) % longitude; remap.set(j, id); sphereVertices[k].push(id); }
    for (const old of cuts[k].subjectIndices) {
      let id = remap.get(old);
      if (id === undefined) { id = append([cuts[k].positions[3 * old] + centerOffsets[k][0], cuts[k].positions[3 * old + 1] + centerOffsets[k][1], cuts[k].positions[3 * old + 2] + centerOffsets[k][2]]); remap.set(old, id); sphereVertices[k].push(id); }
      sphereIndices[k].push(id);
    }
  }
  for (let j = 0; j < longitude; j++) for (let k = 0; k < 2; k++) {
    const p = positions.slice(3 * j, 3 * j + 3), c = centerOffsets[k], radius = k === 0 ? first.radius : second.radius;
    if (Math.abs(Math.hypot(p[0] - c[0], p[1] - c[1], p[2] - c[2]) - radius) > 2 * roundingMargin) throw new RangeError("Float32 union rim is not on both spheres");
  }
  const view = new DataView(new ArrayBuffer(4));
  const exact = (value: number): bigint => { view.setFloat32(0, value); const bits = view.getUint32(0), exponent = (bits >>> 23) & 255, mantissa = bits & 0x7fffff; if (exponent === 255) throw new RangeError("Unrepresentable Float32 coordinate"); const integer = exponent === 0 ? BigInt(mantissa) : BigInt(mantissa | 0x800000) << BigInt(exponent - 1); return bits >>> 31 ? -integer : integer; };
  const points: ExactPoint[] = [];
  for (let i = 0; i < positions.length; i += 3) points.push([exact(positions[i]), exact(positions[i + 1]), exact(positions[i + 2])]);
  const centers = centerOffsets.map((center) => { const id = points.length; points.push([exact(center[0]), exact(center[1]), exact(center[2])]); return id; });
  let checks = 0, lastYield = 0;
  const charge = () => { if (++checks > maxChecks) throw new RangeError("Sphere union certification exceeds work budget"); };
  const sub = (a: ExactPoint, b: ExactPoint): ExactPoint => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
  const cross = (a: ExactPoint, b: ExactPoint): ExactPoint => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const dot = (a: ExactPoint, b: ExactPoint): bigint => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const orient = (a: number, b: number, c: number, p: number): bigint => { charge(); return dot(cross(sub(points[b], points[a]), sub(points[c], points[a])), sub(points[p], points[a])); };
  for (let k = 0; k < 2; k++) for (let i = 0; i < (rings[k] - 1) * longitude * 6; i += 6) {
    const indices = sphereIndices[k], a = indices[i], b = indices[i + 1], c = indices[i + 2], d = indices[i + 5];
    if (orient(a, b, c, d) > 0n) indices.splice(i, 6, a, b, d, a, d, c);
    if (checks - lastYield >= 256) { lastYield = checks; yield { phase: "certification", completed: checks, total: maxChecks }; }
  }
  let maxEdgeAngle = 0;
  for (let k = 0; k < 2; k++) for (let i = 0; i < sphereIndices[k].length; i += 3) for (let j = 0; j < 3; j++) {
    const a = sphereIndices[k][i + j] * 3, b = sphereIndices[k][i + (j + 1) % 3] * 3, center = centerOffsets[k], av = [positions[a] - center[0], positions[a + 1] - center[1], positions[a + 2] - center[2]], bv = [positions[b] - center[0], positions[b + 1] - center[1], positions[b + 2] - center[2]], la = Math.hypot(...av), lb = Math.hypot(...bv);
    if (!(la > 0) || !(lb > 0)) throw new RangeError("Unrepresentable sphere union edge");
    const value = av.reduce((sum, component, axis) => sum + component / la * (bv[axis] / lb), 0);
    maxEdgeAngle = Math.max(maxEdgeAngle, Math.acos(Math.max(-1, Math.min(1, value))));
  }
  if (maxEdgeAngle > 2 * maxAngle + 64 * Number.EPSILON) throw new RangeError("Sphere union exceeds angular work budget");
  const edges = new Map<string, { count: number; direction: number }>();
  for (const indices of sphereIndices) for (let i = 0; i < indices.length; i += 3) for (let j = 0; j < 3; j++) { const a = indices[i + j], b = indices[i + (j + 1) % 3], key = `${Math.min(a, b)}:${Math.max(a, b)}`, e = edges.get(key) ?? { count: 0, direction: 0 }; e.count++; e.direction += a < b ? 1 : -1; edges.set(key, e); }
  if ([...edges.values()].some((e) => e.count !== 2 || e.direction !== 0)) throw new RangeError("Sphere union is not watertight and oriented");
  for (let k = 0; k < 2; k++) for (let i = 0; i < sphereIndices[k].length; i += 3) {
    const a = sphereIndices[k][i], b = sphereIndices[k][i + 1], c = sphereIndices[k][i + 2];
    if (orient(a, b, c, centers[k]) >= 0n) throw new RangeError("Degenerate or inverted Float32 union facet");
    const end = (rings[k] - 1) * longitude * 6, allowed = i < end ? sphereIndices[k].slice(Math.floor(i / 6) * 6, Math.floor(i / 6) * 6 + 6) : [a, b, c];
    for (const p of sphereVertices[k]) { const side = orient(a, b, c, p); if (side > 0n || side === 0n && !allowed.includes(p)) throw new RangeError("Float32 sphere patch is not strictly convex"); if (checks - lastYield >= 256) { lastYield = checks; yield { phase: "certification", completed: checks, total: maxChecks }; } }
  }
  const separated = (axis: ExactPoint, left: number[], right: number[], shared: Set<number>): boolean => {
    if (axis.every((v) => v === 0n)) return false;
    charge();
    const av = left.map((id) => dot(points[id], axis)), bv = right.map((id) => dot(points[id], axis));
    const minA = av.reduce((a, b) => a < b ? a : b), maxA = av.reduce((a, b) => a > b ? a : b), minB = bv.reduce((a, b) => a < b ? a : b), maxB = bv.reduce((a, b) => a > b ? a : b);
    if (maxA < minB || maxB < minA) return true;
    const touch = (supportA: number[], supportB: number[]): boolean => {
      if (supportA.every((id) => shared.has(id)) && supportB.every((id) => shared.has(id))) return true;
      if (supportA.length === 1 && shared.has(supportA[0]) || supportB.length === 1 && shared.has(supportB[0])) return true;
      if (supportA.length !== 2 || supportB.length !== 2) return false;
      const common = supportA.find((id) => supportB.includes(id) && shared.has(id));
      if (common === undefined) return false;
      const a = supportA.find((id) => id !== common)!, b = supportB.find((id) => id !== common)!;
      const u = sub(points[a], points[common]), v = sub(points[b], points[common]);
      return cross(u, v).some((value) => value !== 0n) || dot(u, v) <= 0n;
    };
    if (maxA === minB) return touch(left.filter((_, i) => av[i] === maxA), right.filter((_, i) => bv[i] === minB));
    if (maxB === minA) return touch(left.filter((_, i) => av[i] === minA), right.filter((_, i) => bv[i] === maxB));
    return false;
  };
  for (let i = 0; i < sphereIndices[0].length; i += 3) for (let j = 0; j < sphereIndices[1].length; j += 3) {
    charge();
    const left = sphereIndices[0].slice(i, i + 3), right = sphereIndices[1].slice(j, j + 3), shared = new Set(left.filter((id) => right.includes(id)));
    let disjoint = false;
    for (let axis = 0; axis < 3; axis++) { const A = left.map((id) => positions[3 * id + axis]), B = right.map((id) => positions[3 * id + axis]); if (Math.max(...A) < Math.min(...B) || Math.max(...B) < Math.min(...A)) { disjoint = true; break; } }
    if (!disjoint) {
      const le = left.map((id, q) => sub(points[left[(q + 1) % 3]], points[id])), re = right.map((id, q) => sub(points[right[(q + 1) % 3]], points[id]));
      const na = cross(le[0], le[1]), nb = cross(re[0], re[1]), axes: ExactPoint[] = [na, nb];
      for (const x of le) for (const y of re) axes.push(cross(x, y));
      for (const edge of [...le, ...re]) { axes.push(cross(na, edge)); axes.push(cross(nb, edge)); }
      if (shared.size === 2) { const common = [...shared], apexA = left.find((id) => !shared.has(id))!, apexB = right.find((id) => !shared.has(id))!, e = sub(points[common[1]], points[common[0]]), av = sub(points[apexA], points[common[0]]), bv = sub(points[apexB], points[common[0]]); axes.push(cross(e, [av[0] + bv[0], av[1] + bv[1], av[2] + bv[2]])); }
      disjoint = axes.some((axis) => separated(axis, left, right, shared));
      if (!disjoint) throw new RangeError("Float32 sphere patches intersect beyond their shared rim");
    }
    if (checks - lastYield >= 256) { lastYield = checks; yield { phase: "certification", completed: checks, total: maxChecks }; }
  }
  yield { phase: "certification", completed: checks, total: maxChecks };
  const rim: SphereCutResult["rim"] = { ...cuts[0].rim, center: [cuts[0].rim.center[0] + centerOffsets[0][0], cuts[0].rim.center[1] + centerOffsets[0][1], cuts[0].rim.center[2] + centerOffsets[0][2]] };
  return { origin: [...origin], positions, sphereIndices, rim, sampling: { maxAngle: angle, maxEdgeAngle, longitudeSegments: longitude, sphereRings: rings } };
}

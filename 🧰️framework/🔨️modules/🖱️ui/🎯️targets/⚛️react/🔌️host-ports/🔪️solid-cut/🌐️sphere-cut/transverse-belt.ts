import { generateFloat32Hull, type HullPoint, type HullResult } from "./float32-hull.ts";
import type { SphereCutSphere, SphereCutVector } from "./🟦️.ts";

export type BeltCap = { center: SphereCutVector; axis: SphereCutVector; u: SphereCutVector; v: SphereCutVector; radius: number; points: readonly SphereCutVector[] };
export type BeltProgress = { phase: "sampling" | "hull" | "certification"; completed: number; total: number };
export type BeltResult = { positions: number[]; indices: number[]; maxEdgeAngle: number; checks: number };

/** 🪢 Builds a certified convex spherical belt with two supplied, shared Float32 rim loops. */
export function* generateTransverseBelt(sphere: SphereCutSphere, caps: readonly [BeltCap, BeltCap], options: { maxAngle: number; maxChecks: number }): Generator<BeltProgress, BeltResult, void> {
  const { maxAngle, maxChecks } = options, n = caps[0].points.length, radius = sphere.radius;
  if (![...sphere.center, radius, maxAngle, maxChecks].every(Number.isFinite) || !(radius > 0) || !(maxAngle > 0 && maxAngle <= Math.PI / 2) || !Number.isSafeInteger(maxChecks) || maxChecks < 1 || maxChecks > 2000000 || n < 4 || n !== caps[1].points.length || n > 128 || 2 * Math.PI / n > maxAngle + 64 * Number.EPSILON) throw new RangeError("Invalid transverse belt input or budget");
  const dot = (a: SphereCutVector, b: SphereCutVector) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const lengths = (a: SphereCutVector) => Math.hypot(...a);
  const tolerance = 2 ** -19 * radius;
  const angles = caps.map((cap) => {
    if (![...cap.center, ...cap.axis, ...cap.u, ...cap.v, cap.radius].every(Number.isFinite) || !(cap.radius > 0) || cap.points.some((point) => point.length !== 3 || !point.every(Number.isFinite))) throw new RangeError("Invalid belt rim");
    const offset: SphereCutVector = [cap.center[0] - sphere.center[0], cap.center[1] - sphere.center[1], cap.center[2] - sphere.center[2]], axial = dot(offset, cap.axis);
    if (Math.abs(lengths(cap.axis) - 1) > 1e-10 || Math.abs(lengths(cap.u) - 1) > 1e-10 || Math.abs(lengths(cap.v) - 1) > 1e-10 || Math.abs(dot(cap.axis, cap.u)) > 1e-10 || Math.abs(dot(cap.axis, cap.v)) > 1e-10 || Math.abs(dot(cap.u, cap.v)) > 1e-10 || Math.hypot(offset[0] - axial * cap.axis[0], offset[1] - axial * cap.axis[1], offset[2] - axial * cap.axis[2]) > tolerance || Math.abs(Math.hypot(axial, cap.radius) - radius) > tolerance) throw new RangeError("Invalid belt cap geometry");
    for (let j = 0; j < n; j++) {
      const phi = 2 * Math.PI * j / n, c = Math.cos(phi), s = Math.sin(phi), point = cap.points[j];
      if (Math.hypot(...point.map((value, k) => value - cap.center[k] - cap.radius * (cap.u[k] * c + cap.v[k] * s))) > tolerance) throw new RangeError("Belt rim samples do not match its circle");
    }
    return Math.atan2(cap.radius, axial);
  });
  const axisDot = Math.max(-1, Math.min(1, dot(caps[0].axis, caps[1].axis))), gap = Math.acos(axisDot) - angles[0] - angles[1];
  if (!(gap > 128 * Number.EPSILON) || !(2 * radius * Math.sin(gap / 2) > 2 * Math.sqrt(3) * (radius * 2 ** -23 + 2 ** -149))) throw new RangeError("Belt caps must be strictly disjoint");
  const latitude = Math.max(2, Math.ceil(Math.PI / maxAngle));
  if ((latitude + 5) * n + 2 > 512) throw new RangeError("Belt sampling exceeds vertex budget");
  const candidates: HullPoint[] = [], keys = new Set<string>();
  const add = (point: HullPoint, required: boolean) => { const key = point.map(Math.fround).join(":"); if (keys.has(key)) { if (required) throw new RangeError("Rounded belt rims coincide"); return; } keys.add(key); candidates.push(point); };
  for (const cap of caps) for (const point of cap.points) add(point, true);
  const retained = (point: HullPoint) => caps.every((cap) => (point[0] - cap.center[0]) * cap.axis[0] + (point[1] - cap.center[1]) * cap.axis[1] + (point[2] - cap.center[2]) * cap.axis[2] < -radius * 1e-8);
  for (const [k, cap] of caps.entries()) for (let layer = 1; layer <= 2; layer++) {
    const theta = angles[k] + layer * maxAngle / 2;
    if (theta < Math.PI) for (let j = 0; j < n; j++) {
      const phi = 2 * Math.PI * j / n, c = Math.cos(phi), s = Math.sin(phi), axial = radius * Math.cos(theta), radial = radius * Math.sin(theta);
      const point: HullPoint = [sphere.center[0] + cap.axis[0] * axial + radial * (cap.u[0] * c + cap.v[0] * s), sphere.center[1] + cap.axis[1] * axial + radial * (cap.u[1] * c + cap.v[1] * s), sphere.center[2] + cap.axis[2] * axial + radial * (cap.u[2] * c + cap.v[2] * s)];
      if (retained(point)) add(point, false);
    }
    yield { phase: "sampling", completed: candidates.length, total: 512 };
  }
  for (let i = 0; i <= latitude; i++) {
    const theta = Math.PI * i / latitude, count = i === 0 || i === latitude ? 1 : n;
    for (let j = 0; j < count; j++) { const phi = 2 * Math.PI * j / n, point: HullPoint = [sphere.center[0] + radius * Math.sin(theta) * Math.cos(phi), sphere.center[1] + radius * Math.sin(theta) * Math.sin(phi), sphere.center[2] + radius * Math.cos(theta)]; if (retained(point)) add(point, false); }
    yield { phase: "sampling", completed: candidates.length, total: 512 };
  }
  const hull = generateFloat32Hull(candidates, { maxVertices: 512, maxFaces: 1020, maxChecks, requiredIndices: Array.from({ length: 2 * n }, (_, i) => i) });
  let result: HullResult, checks = 0;
  for (;;) { const step = hull.next(); if (step.done === true) { result = step.value; break; } checks = step.value.checks; yield { phase: "hull", completed: checks, total: maxChecks }; }
  const lids: number[][] = [[], []], indices: number[] = [];
  for (let i = 0; i < result.indices.length; i += 3) { const a = result.indices[i], b = result.indices[i + 1], c = result.indices[i + 2], k = a < 2 * n ? Math.floor(a / n) : -1; if (k >= 0 && b >= k * n && b < (k + 1) * n && c >= k * n && c < (k + 1) * n) lids[k].push(a, b, c); else indices.push(a, b, c); }
  const keyOf = (a: number, b: number) => `${Math.min(a, b)}:${Math.max(a, b)}`, rimEdges = new Set<string>();
  for (let k = 0; k < 2; k++) {
    if (lids[k].length !== 3 * (n - 2)) throw new RangeError("Belt cap lid is incomplete");
    const edges = new Map<string, number>();
    for (let i = 0; i < lids[k].length; i += 3) for (let j = 0; j < 3; j++) { const key = keyOf(lids[k][i + j], lids[k][i + (j + 1) % 3]); edges.set(key, (edges.get(key) ?? 0) + 1); }
    for (let j = 0; j < n; j++) { const key = keyOf(k * n + j, k * n + (j + 1) % n); if (edges.get(key) !== 1) throw new RangeError("Belt cap rim is incomplete"); rimEdges.add(key); }
    if ([...edges].some(([key, count]) => count !== (rimEdges.has(key) ? 1 : 2))) throw new RangeError("Belt cap lid is not a disk");
  }
  let maxEdgeAngle = 0;
  const edges = new Map<string, { count: number; direction: number }>();
  for (let i = 0; i < indices.length; i += 3) for (let j = 0; j < 3; j++) {
    const a = indices[i + j], b = indices[i + (j + 1) % 3], key = keyOf(a, b), edge = edges.get(key) ?? { count: 0, direction: 0 }; edge.count++; edge.direction += a < b ? 1 : -1; edges.set(key, edge);
    const av = result.positions.slice(3 * a, 3 * a + 3).map((value, k) => value - sphere.center[k]), bv = result.positions.slice(3 * b, 3 * b + 3).map((value, k) => value - sphere.center[k]), al = Math.hypot(...av), bl = Math.hypot(...bv);
    if (!(al > 0 && bl > 0)) throw new RangeError("Unrepresentable belt edge");
    maxEdgeAngle = Math.max(maxEdgeAngle, Math.acos(Math.max(-1, Math.min(1, av.reduce((sum, value, k) => sum + value / al * (bv[k] / bl), 0)))));
  }
  if ([...edges].some(([key, edge]) => rimEdges.has(key) ? edge.count !== 1 : edge.count !== 2 || edge.direction !== 0) || [...rimEdges].some((key) => edges.get(key)?.count !== 1)) throw new RangeError("Belt boundary does not match the rims");
  if (maxEdgeAngle > 2 * maxAngle + 64 * Number.EPSILON) throw new RangeError("Belt exceeds angular work budget");
  yield { phase: "certification", completed: checks, total: maxChecks };
  return { positions: result.positions, indices, maxEdgeAngle, checks };
}

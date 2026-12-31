import { appendCutCavities } from "./multi-cut-cavities.ts";
import { generateFloat32Hull, type HullPoint, type HullResult } from "./float32-hull.ts";
import { planSphereCuts, type SphereCutsPlan } from "./multi-cut.ts";
import { generateSphereCut, planCavityStock, type SphereCutOptions, type SphereCutResult, type SphereCutSphere, type SphereCutVector } from "./🟦️.ts";

export const MULTI_AXIS_MAX_CUTTERS = 4;
export type MultiAxisProgress = { phase: "patches" | "sampling" | "hull" | "assembly" | "cavities" | "certification"; completed: number; total: number };
export type MultiAxisResult = { origin: SphereCutVector; positions: number[]; subjectIndices: number[]; cutterIndices: number[][]; cavityIndices: number[][]; rims: SphereCutResult["rim"][]; sampling: { maxAngle: number; maxEdgeAngle: number; longitudeSegments: number } };
export type MultiAxisOptions = SphereCutOptions & { maxChecks: number; allowExternalIntersection?: boolean };
type ExactPoint = [bigint, bigint, bigint];

/** 🪨 Builds and certifies a Float32 stock mesh with two to four separated transverse spherical cuts. */
export function* generateMultiAxisSphereCuts(subject: SphereCutSphere, cutters: readonly SphereCutSphere[], options: MultiAxisOptions, cavities: readonly SphereCutSphere[] = []): Generator<MultiAxisProgress, MultiAxisResult, void> {
  if ((cutters.length < 2 || cutters.length > MULTI_AXIS_MAX_CUTTERS) || !Number.isSafeInteger(options.maxChecks) || options.maxChecks < 1 || options.maxChecks > 2000000) throw new RangeError("Invalid multi-axis cut input or budget");
  subject = { center: [...subject.center], radius: subject.radius };
  cutters = cutters.map<SphereCutSphere>((cut) => ({ center: [...cut.center], radius: cut.radius }));
  options = { ...options };
  cavities = cavities.map((cavity) => ({ center: [...cavity.center], radius: cavity.radius }));
  if (cavities.length) planCavityStock(subject, cavities, options, cavities.length);
  const planner = planSphereCuts(subject, cutters, options);
  let plan: SphereCutsPlan;
  for (;;) {
    const step = planner.next();
    if (step.done === true) { plan = step.value; break; }
    yield { phase: "patches", completed: step.value.completedPairs, total: 20 * step.value.totalPairs };
  }
  const n = plan.cuts[0].rim.count, latitude = Math.max(2, Math.ceil(Math.PI / options.maxAngle));
  if (cutters.some((cut) => cut.radius > 1024 * subject.radius)) throw new RangeError("Cutter scale exceeds certification range");
  if (!Number.isSafeInteger(latitude) || (latitude - 1 + 3 * cutters.length) * n + 2 > 512) throw new RangeError("Multi-axis stock sampling exceeds vertex budget");
  const cuts: SphereCutResult[] = [];
  const patchRings = plan.cuts.map((cut) => Math.max(1, Math.ceil((Math.PI - cut.subjectAngle) / options.maxAngle)) + cut.cutterRings);
  const patchTotal = patchRings.reduce((sum, value) => sum + value, 0);
  let patchDone = 0;
  for (let k = 0; k < cutters.length; k++) {
    const generator = generateSphereCut(subject, cutters[k], options);
    for (;;) {
      const step = generator.next();
      if (step.done === true) { cuts.push(step.value); break; }
      yield { phase: "patches", completed: patchTotal + 19 * (patchDone + step.value.completedRings), total: 20 * patchTotal };
    }
    patchDone += patchRings[k];
  }
  const candidates: HullPoint[] = [], keys = new Set<string>();
  const add = (p: HullPoint, required: boolean) => { const key = p.map(Math.fround).join(":"); if (keys.has(key)) { if (required) throw new RangeError("Rounded rim vertices coincide"); return; } keys.add(key); candidates.push(p); };
  for (const cut of cuts) for (let i = 0; i < n; i++) add([cut.positions[3 * i], cut.positions[3 * i + 1], cut.positions[3 * i + 2]], true);
  const outsideCaps = (p: HullPoint) => plan.cuts.every(({ rim }) => (p[0] - rim.center[0]) * rim.axis[0] + (p[1] - rim.center[1]) * rim.axis[1] + (p[2] - rim.center[2]) * rim.axis[2] < -subject.radius * 1e-8);
  for (const cut of plan.cuts) for (let layer = 1; layer <= 2; layer++) {
    const theta = cut.subjectAngle + layer * options.maxAngle / 2;
    if (theta >= Math.PI) continue;
    for (let j = 0; j < n; j++) { const phi = 2 * Math.PI * j / n, c = Math.cos(phi), s = Math.sin(phi), axial = subject.radius * Math.cos(theta), radial = subject.radius * Math.sin(theta), rim = cut.rim; const p: HullPoint = [rim.axis[0] * axial + radial * (rim.u[0] * c + rim.v[0] * s), rim.axis[1] * axial + radial * (rim.u[1] * c + rim.v[1] * s), rim.axis[2] * axial + radial * (rim.u[2] * c + rim.v[2] * s)]; if (outsideCaps(p)) add(p, false); }
    yield { phase: "sampling", completed: candidates.length, total: 512 };
  }
  for (let i = 0; i <= latitude; i++) {
    const theta = Math.PI * i / latitude, count = i === 0 || i === latitude ? 1 : n;
    for (let j = 0; j < count; j++) { const phi = 2 * Math.PI * j / n, p: HullPoint = [subject.radius * Math.sin(theta) * Math.cos(phi), subject.radius * Math.sin(theta) * Math.sin(phi), subject.radius * Math.cos(theta)]; if (outsideCaps(p)) add(p, false); }
    yield { phase: "sampling", completed: candidates.length, total: 512 };
  }
  const hull = generateFloat32Hull(candidates, { maxVertices: 512, maxFaces: 1020, maxChecks: options.maxChecks, requiredIndices: Array.from({ length: cutters.length * n }, (_, i) => i) });
  let hullResult: HullResult, checks = 0;
  for (;;) {
    const step = hull.next();
    if (step.done === true) { hullResult = step.value; break; }
    checks = step.value.checks;
    yield { phase: "hull", completed: cavities.length ? checks * 0.9 : checks, total: options.maxChecks };
  }
  const positions = hullResult.positions, capFaces: number[][] = cutters.map(() => []), subjectIndices: number[] = [];
  for (let i = 0; i < hullResult.indices.length; i += 3) {
    const [a, b, c] = hullResult.indices.slice(i, i + 3), k = a < cutters.length * n ? Math.floor(a / n) : -1;
    if (k >= 0 && b >= k * n && b < (k + 1) * n && c >= k * n && c < (k + 1) * n) capFaces[k].push(a, b, c);
    else subjectIndices.push(a, b, c);
  }
  const keyOf = (a: number, b: number) => `${Math.min(a, b)}:${Math.max(a, b)}`;
  const rimEdges = new Set<string>();
  for (let k = 0; k < cutters.length; k++) {
    if (capFaces[k].length !== 3 * (n - 2)) throw new RangeError("Hull cap lid is incomplete");
    const edges = new Map<string, number>();
    for (let i = 0; i < capFaces[k].length; i += 3) for (let j = 0; j < 3; j++) { const key = keyOf(capFaces[k][i + j], capFaces[k][i + (j + 1) % 3]); edges.set(key, (edges.get(key) ?? 0) + 1); }
    for (let j = 0; j < n; j++) { const key = keyOf(k * n + j, k * n + (j + 1) % n); if (edges.get(key) !== 1) throw new RangeError("Hull cap rim is incomplete"); rimEdges.add(key); }
    if ([...edges].some(([key, count]) => count !== (rimEdges.has(key) ? 1 : 2))) throw new RangeError("Hull cap lid is not a disk");
  }
  let maxEdgeAngle = 0;
  for (let i = 0; i < subjectIndices.length; i += 3) for (let j = 0; j < 3; j++) {
    const a = subjectIndices[i + j] * 3, b = subjectIndices[i + (j + 1) % 3] * 3, la = Math.hypot(positions[a], positions[a + 1], positions[a + 2]), lb = Math.hypot(positions[b], positions[b + 1], positions[b + 2]);
    if (!(la > 0) || !(lb > 0)) throw new RangeError("Unrepresentable stock edge");
    const dot = (positions[a] / la) * (positions[b] / lb) + (positions[a + 1] / la) * (positions[b + 1] / lb) + (positions[a + 2] / la) * (positions[b + 2] / lb);
    maxEdgeAngle = Math.max(maxEdgeAngle, Math.acos(Math.max(-1, Math.min(1, dot))));
  }
  if (maxEdgeAngle > 2 * options.maxAngle + 64 * Number.EPSILON) throw new RangeError("Stock mesh exceeds angular work budget");
  const stockEdges = new Map<string, { count: number; direction: number }>();
  for (let i = 0; i < subjectIndices.length; i += 3) for (let j = 0; j < 3; j++) { const a = subjectIndices[i + j], b = subjectIndices[i + (j + 1) % 3], key = keyOf(a, b), e = stockEdges.get(key) ?? { count: 0, direction: 0 }; e.count++; e.direction += a < b ? 1 : -1; stockEdges.set(key, e); }
  if ([...stockEdges].some(([key, e]) => rimEdges.has(key) ? e.count !== 1 : e.count !== 2 || e.direction !== 0) || [...rimEdges].some((key) => stockEdges.get(key)?.count !== 1)) throw new RangeError("Hull boundary does not match the cutter rims");
  const cutterIndices: number[][] = cutters.map(() => []), cutterVertices: number[][] = cutters.map(() => []);
  const occupied = new Set<string>();
  for (let i = 0; i < positions.length; i += 3) occupied.add(positions.slice(i, i + 3).join(":"));
  for (let k = 0; k < cutters.length; k++) {
    const remap = new Map<number, number>();
    for (let j = 0; j < n; j++) { remap.set(j, k * n + j); cutterVertices[k].push(k * n + j); }
    for (const old of cuts[k].cutterIndices) {
      let id = remap.get(old);
      if (id === undefined) { const p = cuts[k].positions.slice(3 * old, 3 * old + 3).map(Math.fround), key = p.join(":"); if (!p.every(Number.isFinite) || occupied.has(key) || positions.length / 3 >= 1536) throw new RangeError("Collapsed or excessive Float32 cutter vertices"); occupied.add(key); id = positions.length / 3; positions.push(...p); remap.set(old, id); cutterVertices[k].push(id); }
      cutterIndices[k].push(id);
    }
    yield { phase: "assembly", completed: k + 1, total: cutters.length };
  }
  if ((subjectIndices.length + cutterIndices.reduce((sum, indices) => sum + indices.length, 0)) / 3 > options.maxTriangles) throw new RangeError("Multi-axis output exceeds triangle budget");
  const view = new DataView(new ArrayBuffer(4));
  const exact = (value: number): bigint => { view.setFloat32(0, value); const bits = view.getUint32(0), exponent = (bits >>> 23) & 255, mantissa = bits & 0x7fffff; if (exponent === 255) throw new RangeError("Unrepresentable Float32 coordinate"); const integer = exponent === 0 ? BigInt(mantissa) : BigInt(mantissa | 0x800000) << BigInt(exponent - 1); return bits >>> 31 ? -integer : integer; };
  const points: ExactPoint[] = [];
  for (let i = 0; i < positions.length; i += 3) points.push([exact(positions[i]), exact(positions[i + 1]), exact(positions[i + 2])]);
  const centers = cutters.map((cut) => { const id = points.length; points.push([exact(cut.center[0] - subject.center[0]), exact(cut.center[1] - subject.center[1]), exact(cut.center[2] - subject.center[2])]); return id; });
  let lastYield = checks;
  const orient = (a: number, b: number, c: number, p: number): bigint => { if (++checks > options.maxChecks) throw new RangeError("Multi-axis certification exceeds work budget"); const A = points[a], B = points[b], C = points[c], P = points[p], x = B[0] - A[0], y = B[1] - A[1], z = B[2] - A[2], X = C[0] - A[0], Y = C[1] - A[1], Z = C[2] - A[2]; return (y * Z - z * Y) * (P[0] - A[0]) + (z * X - x * Z) * (P[1] - A[1]) + (x * Y - y * X) * (P[2] - A[2]); };
  for (let k = 0; k < cutters.length; k++) for (let i = 0; i < (plan.cuts[k].cutterRings - 1) * n * 6; i += 6) {
    const indices = cutterIndices[k], a = indices[i], c = indices[i + 1], b = indices[i + 2], d = indices[i + 4];
    if (orient(a, b, c, d) > 0n) indices.splice(i, 6, a, d, b, a, c, d);
    if (checks - lastYield >= 256) { lastYield = checks; yield { phase: "certification", completed: cavities.length ? checks * 0.9 : checks, total: options.maxChecks }; }
  }
  for (let k = 0; k < cutters.length; k++) {
    const center = cutters[k].center.map((value, i) => value - subject.center[i]);
    for (let i = 0; i < cutterIndices[k].length; i += 3) for (let j = 0; j < 3; j++) {
      const a = cutterIndices[k][i + j] * 3, b = cutterIndices[k][i + (j + 1) % 3] * 3, av = [positions[a] - center[0], positions[a + 1] - center[1], positions[a + 2] - center[2]], bv = [positions[b] - center[0], positions[b + 1] - center[1], positions[b + 2] - center[2]], la = Math.hypot(...av), lb = Math.hypot(...bv);
      if (!(la > 0) || !(lb > 0)) throw new RangeError("Unrepresentable cutter edge");
      const dot = av.reduce((sum, value, axis) => sum + value / la * (bv[axis] / lb), 0);
      maxEdgeAngle = Math.max(maxEdgeAngle, Math.acos(Math.max(-1, Math.min(1, dot))));
    }
  }
  if (maxEdgeAngle > 2 * options.maxAngle + 64 * Number.EPSILON) throw new RangeError("Cutter mesh exceeds angular work budget");
  const allEdges = new Map<string, { count: number; direction: number }>();
  for (const indices of [subjectIndices, ...cutterIndices]) for (let i = 0; i < indices.length; i += 3) for (let j = 0; j < 3; j++) { const a = indices[i + j], b = indices[i + (j + 1) % 3], key = keyOf(a, b), e = allEdges.get(key) ?? { count: 0, direction: 0 }; e.count++; e.direction += a < b ? 1 : -1; allEdges.set(key, e); }
  if ([...allEdges.values()].some((e) => e.count !== 2 || e.direction !== 0)) throw new RangeError("Multi-axis mesh is not watertight and oriented");
  const allCutterVertices = cutterVertices.flat();
  for (let i = 0; i < subjectIndices.length; i += 3) {
    const a = subjectIndices[i], b = subjectIndices[i + 1], c = subjectIndices[i + 2];
    for (const p of allCutterVertices) { const side = orient(a, b, c, p); if (side > 0n || side === 0n && p !== a && p !== b && p !== c) throw new RangeError("Float32 cutter crosses stock"); if (checks - lastYield >= 256) { lastYield = checks; yield { phase: "certification", completed: cavities.length ? checks * 0.9 : checks, total: options.maxChecks }; } }
  }
  for (let k = 0; k < cutters.length; k++) for (let i = 0; i < cutterIndices[k].length; i += 3) {
    const a = cutterIndices[k][i], b = cutterIndices[k][i + 2], c = cutterIndices[k][i + 1];
    if (orient(a, b, c, centers[k]) >= 0n) throw new RangeError("Degenerate or inverted Float32 cutter face");
    const quadEnd = (plan.cuts[k].cutterRings - 1) * n * 6, allowed = i < quadEnd ? cutterIndices[k].slice(Math.floor(i / 6) * 6, Math.floor(i / 6) * 6 + 6) : [a, b, c];
    for (const p of cutterVertices[k]) { const side = orient(a, b, c, p); if (side > 0n || side === 0n && !allowed.includes(p)) throw new RangeError("Float32 cutter is not strictly convex"); if (checks - lastYield >= 256) { lastYield = checks; yield { phase: "certification", completed: cavities.length ? checks * 0.9 : checks, total: options.maxChecks }; } }
  }
  for (let left = 0; left < cutters.length; left++) for (let right = 0; right < left; right++) {
    let separated = false;
    for (const k of [left, right]) {
      const other = k === left ? right : left;
      for (let i = 0; i < cutterIndices[k].length && !separated; i += 3) {
        const a = cutterIndices[k][i], b = cutterIndices[k][i + 2], c = cutterIndices[k][i + 1];
        let outside = true;
        for (const p of cutterVertices[other]) { if (orient(a, b, c, p) <= 0n) outside = false; if (checks - lastYield >= 256) { lastYield = checks; yield { phase: "certification", completed: cavities.length ? checks * 0.9 : checks, total: options.maxChecks }; } if (!outside) break; }
        if (outside) separated = true;
      }
      if (separated) break;
    }
    if (!separated) throw new RangeError("Float32 cutter separation is not certified");
  }
  yield { phase: "certification", completed: cavities.length ? checks * 0.9 : checks, total: options.maxChecks };
  const cavityWork = appendCutCavities(subject, cutters, cavities, options, { positions, subjectIndices, cutterIndices }, options.maxChecks - checks);
  let cavityIndices: number[][];
  for (;;) {
    const step = cavityWork.next();
    if (step.done === true) { cavityIndices = step.value; break; }
    yield step.value <= 0.5
      ? { phase: "cavities", completed: step.value * 2, total: 1 }
      : { phase: "certification", completed: 0.9 + 0.1 * step.value, total: 1 };
  }
  return { origin: [...subject.center], positions, subjectIndices, cutterIndices, cavityIndices, rims: cuts.map((cut) => cut.rim), sampling: { maxAngle: options.maxAngle, maxEdgeAngle, longitudeSegments: n } };
}

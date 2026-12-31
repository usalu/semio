import { certifyFloat32TriangleSeparation, generateFloat32Hull, type HullPoint } from "./float32-hull.ts";
import { generateSphereCut, type SphereCutOptions, type SphereCutResult, type SphereCutSphere, type SphereCutVector } from "./🟦️.ts";
import { generateSphereUnionBoundary } from "./sphere-union.ts";
export type TransverseOverlapOptions = SphereCutOptions & {
  maxChecks: number;
};
export type TransverseOverlapProgress = {
  phase: "rims" | "union-patches" | "union-certification" | "stock" | "first-cutter" | "second-cutter" | "assembly" | "certification";
  completed: number;
  total: number;
};
export type TransverseOverlapResult = {
  origin: SphereCutVector;
  positions: number[];
  subjectIndices: number[];
  cutterIndices: [
    number[],
    number[]
  ];
  rims: [
    SphereCutResult["rim"],
    SphereCutResult["rim"]
  ];
  mutualRim: SphereCutResult["rim"];
  sampling: {
    maxAngle: number;
    maxEdgeAngle: number;
    longitudeSegments: number;
    checks: number;
  };
};
type ExactPoint = [
  bigint,
  bigint,
  bigint
];
type Rim = SphereCutResult["rim"];
type Work = {
  used: number;
  max: number;
};
type Plane = {
  normal: [
    number,
    number,
    number
  ];
  offset: number;
};
type Patch = {
  positions: number[];
  indices: number[];
};
const cross = (a: SphereCutVector, b: SphereCutVector): SphereCutVector => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a: SphereCutVector, b: SphereCutVector) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const edgeKey = (a: number, b: number) => `${Math.min(a, b)}:${Math.max(a, b)}`;
function* buildPatch(
  center: SphereCutVector,
  radius: number,
  rims: [Rim, Rim],
  ringPoints: [number[], number[]],
  longitude: number,
  angle: number,
  work: Work,
  phase: "stock" | "first-cutter" | "second-cutter",
  stockPlanes?: readonly Plane[],
  stockRadius?: number,
): Generator<TransverseOverlapProgress, Patch, void> {
  const capAngles = rims.map((rim) => Math.atan2(rim.radius, dot([rim.center[0] - center[0], rim.center[1] - center[1], rim.center[2] - center[2]], rim.axis)));
  const separation = Math.atan2(Math.hypot(...cross(rims[0].axis, rims[1].axis)), dot(rims[0].axis, rims[1].axis)), gap = separation - capAngles[0] - capAngles[1];
  const margin = 2 * Math.sqrt(3) * (radius * 2 ** -23 + 2 ** -149);
  if (!(gap > 128 * Number.EPSILON) || !(2 * radius * Math.sin(gap / 2) > margin)) {
    throw new RangeError("Spherical caps are not strictly separated");
  }
  const latitude = Math.max(2, Math.ceil(Math.PI / angle));
  if (!Number.isSafeInteger(latitude) || (latitude + 5) * longitude + 2 > 512) {
    throw new RangeError("Spherical patch sampling exceeds vertex budget");
  }
  const candidates: HullPoint[] = [], seen = new Set<string>();
  const add = (point: HullPoint, required: boolean) => {
    const key = point.map(Math.fround).join(":");
    if (seen.has(key)) {
      if (required) {
        throw new RangeError("Rounded rim vertices coincide");
      }
      return;
    }
    seen.add(key);
    candidates.push(point);
  };
  for (const ring of ringPoints) {
    for (let j = 0; j < longitude; j++) {
      add([ring[3 * j], ring[3 * j + 1], ring[3 * j + 2]], true);
    }
  }
  let lastYield = work.used;
  function* retained(point: HullPoint): Generator<TransverseOverlapProgress, boolean, void> {
    if (!rims.every((rim) => (point[0] - rim.center[0]) * rim.axis[0] + (point[1] - rim.center[1]) * rim.axis[1] + (point[2] - rim.center[2]) * rim.axis[2] < -radius * 1e-8)) {
      return false;
    }
    if (stockPlanes) {
      const p = point.map(Math.fround);
      for (const plane of stockPlanes) {
        if (++work.used > work.max) {
          throw new RangeError("Spherical patch sampling exceeds work budget");
        }
        if (work.used - lastYield >= 256) {
          lastYield = work.used;
          yield { phase, completed: work.used, total: work.max };
        }
        if (!(plane.normal[0] * p[0] + plane.normal[1] * p[1] + plane.normal[2] * p[2] - plane.offset < -(stockRadius ?? radius) * 2 ** -22)) {
          return false;
        }
      }
    }
    return true;
  }
  for (let k = 0; k < 2; k++) {
    for (let layer = 1; layer <= 2; layer++) {
      const theta = capAngles[k] + layer * angle / 2, rim = rims[k];
      if (theta >= Math.PI) {
        continue;
      }
      for (let j = 0; j < longitude; j++) {
        const phi = 2 * Math.PI * j / longitude;
        const c = Math.cos(phi), s = Math.sin(phi);
        const axial = radius * Math.cos(theta), radial = radius * Math.sin(theta);
        const point: HullPoint = [
          center[0] + rim.axis[0] * axial + radial * (rim.u[0] * c + rim.v[0] * s),
          center[1] + rim.axis[1] * axial + radial * (rim.u[1] * c + rim.v[1] * s),
          center[2] + rim.axis[2] * axial + radial * (rim.u[2] * c + rim.v[2] * s),
        ];
        if (yield* retained(point)) {
          add(point, false);
        }
      }
      yield { phase, completed: work.used, total: work.max };
    }
  }
  for (let i = 0; i <= latitude; i++) {
    const theta = Math.PI * i / latitude, count = i === 0 || i === latitude ? 1 : longitude;
    for (let j = 0; j < count; j++) {
      const phi = 2 * Math.PI * j / longitude;
      const point: HullPoint = [
        center[0] + radius * Math.sin(theta) * Math.cos(phi),
        center[1] + radius * Math.sin(theta) * Math.sin(phi),
        center[2] + radius * Math.cos(theta),
      ];
      if (yield* retained(point)) {
        add(point, false);
      }
    }
    yield { phase, completed: work.used, total: work.max };
  }
  if (work.used >= work.max) {
    throw new RangeError("Spherical hull exceeds work budget");
  }
  const hull = generateFloat32Hull(candidates, { maxVertices: 512, maxFaces: 1020, maxChecks: work.max - work.used, requiredIndices: Array.from({ length: 2 * longitude }, (_, i) => i) });
  let step = hull.next(), consumed = 0;
  while (step.done !== true) {
    consumed = step.value.checks;
    yield { phase, completed: work.used + consumed, total: work.max };
    step = hull.next();
  }
  work.used += consumed;
  const result = step.value, lids: number[][] = [[], []], indices: number[] = [];
  for (let i = 0; i < result.indices.length; i += 3) {
    const [a, b, c] = result.indices.slice(i, i + 3), k = a < 2 * longitude ? Math.floor(a / longitude) : -1;
    if (k >= 0 && b >= k * longitude && b < (k + 1) * longitude && c >= k * longitude && c < (k + 1) * longitude) {
      lids[k].push(a, b, c);
    } else {
      indices.push(a, b, c);
    }
  }
  const rimEdges = new Set<string>();
  for (let k = 0; k < 2; k++) {
    if (lids[k].length !== 3 * (longitude - 2)) {
      throw new RangeError("Spherical cap lid is incomplete");
    }
    const edges = new Map<string, number>();
    for (let i = 0; i < lids[k].length; i += 3) {
      for (let j = 0; j < 3; j++) {
        const key = edgeKey(lids[k][i + j], lids[k][i + (j + 1) % 3]);
        edges.set(key, (edges.get(key) ?? 0) + 1);
      }
    }
    for (let j = 0; j < longitude; j++) {
      const key = edgeKey(k * longitude + j, k * longitude + (j + 1) % longitude);
      if (edges.get(key) !== 1) {
        throw new RangeError("Spherical cap rim is incomplete");
      }
      rimEdges.add(key);
    }
    if ([...edges].some(([key, count]) => count !== (rimEdges.has(key) ? 1 : 2))) {
      throw new RangeError("Spherical cap lid is not a disk");
    }
  }
  const edges = new Map<string, {
    count: number;
    direction: number;
  }>();
  for (let i = 0; i < indices.length; i += 3) {
    for (let j = 0; j < 3; j++) {
      const a = indices[i + j], b = indices[i + (j + 1) % 3], key = edgeKey(a, b), e = edges.get(key) ?? { count: 0, direction: 0 };
      e.count++;
      e.direction += a < b ? 1 : -1;
      edges.set(key, e);
    }
  }
  if ([...edges].some(([key, e]) => rimEdges.has(key) ? e.count !== 1 : e.count !== 2 || e.direction !== 0) || [...rimEdges].some((key) => edges.get(key)?.count !== 1)) {
    throw new RangeError("Spherical patch boundary does not match both rims");
  }
  return { positions: result.positions, indices };
}
/** 🪨 Certifies two overlapping transverse cutters with separate stock rims and an enclosed mutual rim. */
export function* generateOverlappingTransverseCut(subject: SphereCutSphere, input: readonly SphereCutSphere[], options: TransverseOverlapOptions): Generator<TransverseOverlapProgress, TransverseOverlapResult, void> {
  if (input.length !== 2) {
    throw new RangeError("Exactly two transverse cutters are required");
  }
  subject = { center: [...subject.center], radius: subject.radius };
  const cutters = input.map<SphereCutSphere>((cut) => ({ center: [...cut.center], radius: cut.radius }));
  options = { ...options };
  const { maxAngle, maxTriangles, maxChecks } = options;
  if (![...subject.center, subject.radius, maxAngle, maxTriangles, maxChecks].every(Number.isFinite) || subject.radius <= 0 || maxAngle <= 0 || maxAngle > Math.PI / 2 || !Number.isSafeInteger(maxTriangles) || maxTriangles <= 0 || !Number.isSafeInteger(maxChecks) || maxChecks < 1 || maxChecks > 2000000) {
    throw new RangeError("Invalid transverse overlap input or budget");
  }
  if (cutters.some((cut) => ![...cut.center, cut.radius].every(Number.isFinite) || cut.radius <= 0 || cut.radius > 1024 * subject.radius)) {
    throw new RangeError("Invalid transverse cutter scale");
  }
  let longitude = Math.max(4, Math.ceil(2 * Math.PI / maxAngle));
  if (longitude % 2) {
    longitude++;
  }
  if (!Number.isSafeInteger(longitude) || longitude > 128) {
    throw new RangeError("Transverse overlap sampling exceeds work budget");
  }
  const angle = Math.min(maxAngle, 2 * Math.PI / (longitude - 0.125)), latitude = Math.max(2, Math.ceil(Math.PI / angle));
  if (!Number.isSafeInteger(latitude) || (latitude + 5) * longitude + 2 > 512) {
    throw new RangeError("Transverse overlap sampling exceeds vertex budget");
  }
  const cuts: SphereCutResult[] = [];
  for (let k = 0; k < 2; k++) {
    const generator = generateSphereCut(subject, cutters[k], { maxAngle: angle, maxTriangles: Math.min(maxTriangles, 30000) });
    let step = generator.next();
    while (step.done !== true) {
      yield { phase: "rims", completed: k * 100000 + 100000 * step.value.completedRings / step.value.totalRings, total: 200000 };
      step = generator.next();
    }
    if (step.value.sampling.longitudeSegments !== longitude) {
      throw new RangeError("Inconsistent stock rim sampling");
    }
    cuts.push(step.value);
  }
  const unionGen = generateSphereUnionBoundary(cutters[0], cutters[1], { maxAngle: angle, maxTriangles: Math.min(maxTriangles, 30000), maxChecks }, subject.center);
  let unionStep = unionGen.next(), used = 0;
  while (unionStep.done !== true) {
    if (unionStep.value.phase === "certification") {
      used = unionStep.value.completed;
    }
    yield { phase: unionStep.value.phase === "patches" ? "union-patches" : "union-certification", completed: unionStep.value.completed, total: unionStep.value.total };
    unionStep = unionGen.next();
  }
  const union = unionStep.value;
  if (union.rim.count !== longitude) {
    throw new RangeError("Inconsistent mutual rim sampling");
  }
  const margin = 2 * Math.sqrt(3) * (subject.radius * 2 ** -23 + 2 ** -149), mutual = union.rim;
  const axial = dot(mutual.center, mutual.axis), radial = Math.hypot(dot(mutual.center, mutual.u), dot(mutual.center, mutual.v)), farthest = Math.hypot(axial, radial + mutual.radius);
  if (!Number.isFinite(farthest) || !(subject.radius - farthest > Math.max(margin, 64 * Number.EPSILON * subject.radius))) {
    throw new RangeError("Mutual intersection circle must be strictly inside stock");
  }
  const work: Work = { used, max: maxChecks }, stockRims: [
    Rim,
    Rim
  ] = [cuts[0].rim, cuts[1].rim], stockRings: [
    number[],
    number[]
  ] = [cuts[0].positions.slice(0, 3 * longitude), cuts[1].positions.slice(0, 3 * longitude)];
  const stockPatch = yield* buildPatch([0, 0, 0], subject.radius, stockRims, stockRings, longitude, angle, work, "stock");
  const stockPlanes: Plane[] = [];
  for (let i = 0; i < stockPatch.indices.length; i += 3) {
    if (++work.used > work.max) {
      throw new RangeError("Stock plane construction exceeds work budget");
    }
    const p = stockPatch.indices.slice(i, i + 3).map((id) => stockPatch.positions.slice(3 * id, 3 * id + 3)), u = p[1].map((v, k) => v - p[0][k]), v = p[2].map((x, k) => x - p[0][k]);
    const normal: [
      number,
      number,
      number
    ] = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], length = Math.hypot(...normal);
    if (!(length > 0) || !Number.isFinite(length)) {
      throw new RangeError("Degenerate Float32 stock face");
    }
    for (let k = 0; k < 3; k++) {
      normal[k] /= length;
    }
    const offset = normal[0] * p[0][0] + normal[1] * p[0][1] + normal[2] * p[0][2];
    if (!(offset > 0) || !Number.isFinite(offset)) {
      throw new RangeError("Invalid Float32 stock orientation");
    }
    stockPlanes.push({ normal, offset });
    if (i % 768 === 0) {
      yield { phase: "stock", completed: work.used, total: work.max };
    }
  }
  const mutualRing = union.positions.slice(0, 3 * longitude), reverseMutual: Rim = { ...mutual, axis: [-mutual.axis[0], -mutual.axis[1], -mutual.axis[2]], u: [-mutual.u[0], -mutual.u[1], -mutual.u[2]] };
  const centers = cutters.map((cut): SphereCutVector => [cut.center[0] - subject.center[0], cut.center[1] - subject.center[1], cut.center[2] - subject.center[2]]);
  const firstPatch = yield* buildPatch(centers[0], cutters[0].radius, [cuts[0].rim, mutual], [stockRings[0], mutualRing], longitude, angle, work, "first-cutter", stockPlanes, subject.radius);
  const secondPatch = yield* buildPatch(centers[1], cutters[1].radius, [cuts[1].rim, reverseMutual], [stockRings[1], mutualRing], longitude, angle, work, "second-cutter", stockPlanes, subject.radius);
  const positions = stockPatch.positions, subjectIndices = stockPatch.indices, occupied = new Set<string>();
  for (let i = 0; i < positions.length; i += 3) {
    occupied.add(positions.slice(i, i + 3).join(":"));
  }
  const append = (point: number[]) => {
    const p = point.map(Math.fround), key = p.join(":");
    if (!p.every(Number.isFinite) || occupied.has(key) || positions.length / 3 >= 1536) {
      throw new RangeError("Collapsed or excessive Float32 transverse vertices");
    }
    occupied.add(key);
    const id = positions.length / 3;
    positions.push(...p);
    return id;
  };
  const mutualBase = positions.length / 3;
  for (let j = 0; j < longitude; j++) {
    append(mutualRing.slice(3 * j, 3 * j + 3));
  }
  const cutterIndices: [
    number[],
    number[]
  ] = [[], []], cutterVertices: [
    number[],
    number[]
  ] = [[], []];
  for (const [k, patch] of [firstPatch, secondPatch].entries()) {
    const remap = new Map<number, number>();
    for (let j = 0; j < longitude; j++) {
      remap.set(j, k * longitude + j);
      remap.set(longitude + j, mutualBase + j);
      cutterVertices[k].push(k * longitude + j, mutualBase + j);
    }
    for (let i = 0; i < patch.indices.length; i += 3) {
      const face: number[] = [];
      for (const old of patch.indices.slice(i, i + 3)) {
        let id = remap.get(old);
        if (id === undefined) {
          id = append(patch.positions.slice(3 * old, 3 * old + 3));
          remap.set(old, id);
          cutterVertices[k].push(id);
        }
        face.push(id);
      }
      cutterIndices[k].push(face[0], face[2], face[1]);
    }
    yield { phase: "assembly", completed: k + 1, total: 2 };
  }
  if ((subjectIndices.length + cutterIndices[0].length + cutterIndices[1].length) / 3 > maxTriangles) {
    throw new RangeError("Transverse output exceeds triangle budget");
  }
  const edges = new Map<string, {
    count: number;
    direction: number;
  }>();
  for (const indices of [subjectIndices, ...cutterIndices]) {
    for (let i = 0; i < indices.length; i += 3) {
      for (let j = 0; j < 3; j++) {
        const a = indices[i + j], b = indices[i + (j + 1) % 3], key = edgeKey(a, b), e = edges.get(key) ?? { count: 0, direction: 0 };
        e.count++;
        e.direction += a < b ? 1 : -1;
        edges.set(key, e);
      }
    }
  }
  if ([...edges.values()].some((edge) => edge.count !== 2 || edge.direction !== 0)) {
    throw new RangeError("Transverse overlap mesh is not watertight and oriented");
  }
  const view = new DataView(new ArrayBuffer(4));
  const exact = (value: number): bigint => {
    view.setFloat32(0, value);
    const bits = view.getUint32(0), exponent = (bits >>> 23) & 255, mantissa = bits & 0x7fffff;
    if (exponent === 255) {
      throw new RangeError("Unrepresentable Float32 coordinate");
    }
    const integer = exponent === 0 ? BigInt(mantissa) : BigInt(mantissa | 0x800000) << BigInt(exponent - 1);
    return bits >>> 31 ? -integer : integer;
  };
  const points: ExactPoint[] = [];
  for (let i = 0; i < positions.length; i += 3) {
    points.push([exact(positions[i]), exact(positions[i + 1]), exact(positions[i + 2])]);
  }
  const centerIds = [[0, 0, 0] as SphereCutVector, ...centers].map((center) => {
    const id = points.length;
    points.push([exact(center[0]), exact(center[1]), exact(center[2])]);
    return id;
  });
  let lastYield = work.used;
  const charge = () => {
    if (++work.used > work.max) {
      throw new RangeError("Transverse overlap certification exceeds work budget");
    }
  };
  const orient = (a: number, b: number, c: number, p: number): bigint => {
    charge();
    const A = points[a], B = points[b], C = points[c], P = points[p], x = B[0] - A[0], y = B[1] - A[1], z = B[2] - A[2], X = C[0] - A[0], Y = C[1] - A[1], Z = C[2] - A[2];
    return (y * Z - z * Y) * (P[0] - A[0]) + (z * X - x * Z) * (P[1] - A[1]) + (x * Y - y * X) * (P[2] - A[2]);
  };
  const allCutterVertices = cutterVertices.flat();
  for (let i = 0; i < subjectIndices.length; i += 3) {
    const a = subjectIndices[i], b = subjectIndices[i + 1], c = subjectIndices[i + 2];
    if (orient(a, b, c, centerIds[0]) >= 0n) {
      throw new RangeError("Degenerate or inverted Float32 stock face");
    }
    for (const p of allCutterVertices) {
      const side = orient(a, b, c, p);
      if (side > 0n || side === 0n && p !== a && p !== b && p !== c) {
        throw new RangeError("Float32 cutter crosses stock");
      }
      if (work.used - lastYield >= 256) {
        lastYield = work.used;
        yield { phase: "certification", completed: work.used, total: work.max };
      }
    }
  }
  for (let k = 0; k < 2; k++) {
    for (let i = 0; i < cutterIndices[k].length; i += 3) {
      const a = cutterIndices[k][i], b = cutterIndices[k][i + 2], c = cutterIndices[k][i + 1];
      if (orient(a, b, c, centerIds[k + 1]) >= 0n) {
        throw new RangeError("Degenerate or inverted Float32 cutter face");
      }
      if (work.used - lastYield >= 256) {
        lastYield = work.used;
        yield { phase: "certification", completed: work.used, total: work.max };
      }
    }
  }
  {
    if (cutterIndices[0].length / 3 * (cutterIndices[1].length / 3) > 1000000) {
      throw new RangeError("Oblique overlap pair budget exceeded");
    }
    for (let i = 0; i < cutterIndices[0].length; i += 3) {
      for (let j = 0; j < cutterIndices[1].length; j += 3) {
        if (!certifyFloat32TriangleSeparation(points, positions, cutterIndices[0].slice(i, i + 3), cutterIndices[1].slice(j, j + 3), charge)) {
          throw new RangeError("Float32 oblique cutter patches intersect beyond the shared rim");
        }
        if (work.used - lastYield >= 256) {
          lastYield = work.used;
          yield {
            phase: "certification",
            completed: work.used,
            total: work.max
          };
        }
      }
    }
  }
  let maxEdgeAngle = 0;
  const groups = [subjectIndices, ...cutterIndices], sources = [subject, ...cutters];
  for (let k = 0; k < groups.length; k++) {
    const center = sources[k].center.map((value, i) => value - subject.center[i]);
    for (let i = 0; i < groups[k].length; i += 3) {
      for (let j = 0; j < 3; j++) {
        const a = groups[k][i + j] * 3, b = groups[k][i + (j + 1) % 3] * 3, u = [positions[a] - center[0], positions[a + 1] - center[1], positions[a + 2] - center[2]], v = [positions[b] - center[0], positions[b + 1] - center[1], positions[b + 2] - center[2]], lu = Math.hypot(...u), lv = Math.hypot(...v);
        if (!(lu > 0) || !(lv > 0)) {
          throw new RangeError("Unrepresentable transverse edge");
        }
        const cosine = u.reduce((sum, value, axis) => sum + value / lu * (v[axis] / lv), 0);
        maxEdgeAngle = Math.max(maxEdgeAngle, Math.acos(Math.max(-1, Math.min(1, cosine))));
      }
    }
  }
  if (maxEdgeAngle > 2 * maxAngle + 64 * Number.EPSILON) {
    throw new RangeError("Transverse overlap exceeds angular work budget");
  }
  yield { phase: "certification", completed: work.used, total: work.max };
  return { origin: [...subject.center], positions, subjectIndices, cutterIndices, rims: stockRims, mutualRim: mutual, sampling: { maxAngle: angle, maxEdgeAngle, longitudeSegments: longitude, checks: work.used } };
}

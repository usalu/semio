import { certifyFloat32TriangleSeparation, generateFloat32Hull, type HullPoint } from "./float32-hull.ts";
import { type SphereCutOptions, type SphereCutResult, type SphereCutSphere, type SphereCutVector } from "./🟦️.ts";
export type TripleCutOptions = SphereCutOptions & {
  maxChecks: number;
};
export type TripleCutProgress = {
  phase: "rims" | "stock" | "first-cutter" | "second-cutter" | "assembly" | "certification";
  completed: number;
  total: number;
};
export type TripleCutSeam = Omit<SphereCutResult["rim"], "count"> & {
  startAngle: number;
  endAngle: number;
  count: number;
};
export type TripleCutResult = {
  origin: SphereCutVector;
  positions: number[];
  subjectIndices: number[];
  cutterIndices: [
    number[],
    number[]
  ];
  seams: [
    TripleCutSeam,
    TripleCutSeam,
    TripleCutSeam
  ];
  sampling: {
    maxAngle: number;
    maxEdgeAngle: number;
    checks: number;
  };
};
type Point = [
  number,
  number,
  number
];
type ExactPoint = [
  bigint,
  bigint,
  bigint
];
const dot = (a: readonly number[], b: readonly number[]) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: readonly number[], b: readonly number[]): Point => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const distance = (a: readonly number[], b: readonly number[]) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
const edgeKey = (a: number, b: number) => `${Math.min(a, b)}:${Math.max(a, b)}`;
function planTripleCut(subject: SphereCutSphere, tools: readonly SphereCutSphere[]) {
  if (tools.length !== 2 || ![...subject.center, subject.radius].every(Number.isFinite) || subject.radius <= 0) {
    throw new RangeError("Invalid triple-cut spheres");
  }
  const spheres = [subject, ...tools];
  if (tools.some((tool) => ![...tool.center, tool.radius].every(Number.isFinite) || tool.radius <= 0 || tool.radius > 1024 * subject.radius)) {
    throw new RangeError("Invalid cutter scale");
  }
  const centers = spheres.map((sphere) => sphere.center.map((v, k) => v - subject.center[k]) as Point);
  const pairs = [[0, 1], [0, 2], [1, 2]] as const;
  const rims = pairs.map(([i, j]) => {
    const delta = centers[j].map((value, axis) => value - centers[i][axis]);
    const distance = Math.hypot(...delta), scale = Math.max(spheres[i].radius, spheres[j].radius, distance);
    const r = spheres[i].radius / scale, t = spheres[j].radius / scale, d = distance / scale;
    if (!Number.isFinite(scale) || !(d > Math.abs(r - t) + 1e-8 && d < r + t - 1e-8)) {
      throw new RangeError("Spheres must intersect strictly and transversely");
    }
    const axial = (d + ((r - t) * (r + t)) / d) / 2;
    const radius = Math.sqrt((r - axial) * (r + axial)) * scale;
    const axis = delta.map((value) => value / distance) as Point;
    const helper: Point = Math.abs(axis[0]) < 0.8 ? [1, 0, 0] : [0, 1, 0];
    const raw = cross(axis, helper), length = Math.hypot(...raw);
    const u = raw.map((value) => value / length) as Point, v = cross(axis, u);
    const center = centers[i].map((value, k) => value + axis[k] * axial * scale) as Point;
    if (!Number.isFinite(radius) || !(radius > 0) || !center.every(Number.isFinite)) {
      throw new RangeError("Unrepresentable intersection circle");
    }
    return { center, axis, u, v, radius };
  });
  const n0 = rims[0].axis, n1 = rims[1].axis, cosine = dot(n0, n1), determinant = 1 - cosine * cosine;
  if (!(determinant > 1e-10)) {
    throw new RangeError("Triple-point planes are not independent");
  }
  const h0 = dot(rims[0].center, n0), h1 = dot(rims[1].center, n1);
  const u = (h0 - cosine * h1) / determinant, v = (h1 - cosine * h0) / determinant;
  const line = cross(n0, n1), length = Math.hypot(...line);
  const midpoint: Point = [u * n0[0] + v * n1[0], u * n0[1] + v * n1[1], u * n0[2] + v * n1[2]];
  const heightSquared = subject.radius ** 2 - dot(midpoint, midpoint);
  if (!(heightSquared > (subject.radius * 1e-5) ** 2) || !Number.isFinite(heightSquared)) {
    throw new RangeError("Triple points are tangent or unrepresentable");
  }
  const height = Math.sqrt(heightSquared);
  const endpoints = [1, -1].map((sign) => midpoint.map((x, axis) => x + sign * height * line[axis] / length) as Point);
  if (distance(endpoints[0].map(Math.fround), endpoints[1].map(Math.fround)) <= subject.radius * 2 ** -20) {
    throw new RangeError("Rounded triple points coincide");
  }
  const spans = rims.map((rim, k) => {
    const angles = endpoints.map((point) => {
      const delta = point.map((x, axis) => x - rim.center[axis]);
      return Math.atan2(dot(delta, rim.v), dot(delta, rim.u));
    });
    let span = (angles[1] - angles[0] + 2 * Math.PI) % (2 * Math.PI);
    const middle = rim.center.map((x, axis) => x + rim.radius * (rim.u[axis] * Math.cos(angles[0] + span / 2) + rim.v[axis] * Math.sin(angles[0] + span / 2)));
    const third = k === 0 ? 2 : k === 1 ? 1 : 0;
    const difference = distance(middle, centers[third]) - spheres[third].radius;
    if (Math.abs(difference) <= subject.radius * 1e-6) {
      throw new RangeError("Ambiguous triple-cut arc");
    }
    if ((difference < 0) !== (k === 2)) {
      span -= 2 * Math.PI;
    }
    if (Math.abs(span) <= 1e-6 || Math.abs(span) >= 2 * Math.PI - 1e-6) {
      throw new RangeError("Degenerate triple-cut arc");
    }
    return { startAngle: angles[0], endAngle: angles[0] + span };
  });
  return { spheres, centers, rims, endpoints, spans };
}
/** 🔎 Identifies well-separated analytic triple intersections; Float32 mesh certification remains authoritative. */
export function isTripleSphereCutApplicable(subject: SphereCutSphere, tools: readonly SphereCutSphere[]): boolean {
  try {
    planTripleCut(subject, tools);
    return true;
  }
  catch {
    return false;
  }
}
/** 🪨 Builds and certifies the three exposed spherical patches at two transverse triple points. */
export function* generateTripleSphereCut(input: SphereCutSphere, tools: readonly SphereCutSphere[], options: TripleCutOptions): Generator<TripleCutProgress, TripleCutResult, void> {
  if (tools.length !== 2) {
    throw new RangeError("Exactly two cutters are required");
  }
  const subject = { center: [...input.center] as Point, radius: input.radius };
  const cutters = tools.map((tool) => ({ center: [...tool.center] as Point, radius: tool.radius }));
  const { maxAngle, maxTriangles, maxChecks } = { ...options };
  if (![...subject.center, subject.radius, maxAngle, maxTriangles, maxChecks].every(Number.isFinite) || subject.radius <= 0 || maxAngle <= 0 || maxAngle > Math.PI / 2 || !Number.isSafeInteger(maxTriangles) || maxTriangles <= 0 || !Number.isSafeInteger(maxChecks) || maxChecks < 1 || maxChecks > 2000000) {
    throw new RangeError("Invalid triple-cut input or budget");
  }
  if (cutters.some((tool) => ![...tool.center, tool.radius].every(Number.isFinite) || tool.radius <= 0 || tool.radius > 1024 * subject.radius)) {
    throw new RangeError("Invalid cutter scale");
  }
  const latitude = Math.max(2, Math.ceil(Math.PI / maxAngle)), longitude = Math.max(4, Math.ceil(2 * Math.PI / maxAngle));
  if (!Number.isSafeInteger(latitude) || !Number.isSafeInteger(longitude) || (latitude + 7) * longitude > 512) {
    throw new RangeError("Triple-cut sampling exceeds vertex budget");
  }
  const { spheres, centers, rims, endpoints: exactEndpoints, spans } = planTripleCut(subject, cutters);
  const normalize = (vector: readonly number[]) => { const length = Math.hypot(...vector); return vector.map((x) => x / length) as Point; };
  const gridX = normalize(rims[0].axis.map((x, i) => x + rims[1].axis[i]));
  const gridZ = normalize(cross(rims[1].axis, rims[0].axis));
  const gridY = cross(gridZ, gridX);
  const endpoints = exactEndpoints.map((point) => point.map(Math.fround) as Point);
  yield { phase: "rims", completed: 3, total: 3 };
  const seams: TripleCutSeam[] = [], arcs: Point[][] = [];
  for (let k = 0; k < 3; k++) {
    const rim = rims[k];
    const { startAngle, endAngle } = spans[k], span = endAngle - startAngle;
    const point = (angle: number): Point => rim.center.map((x, axis) => x + rim.radius * (rim.u[axis] * Math.cos(angle) + rim.v[axis] * Math.sin(angle))) as Point;
    const count = Math.ceil(Math.abs(span) / maxAngle);
    if (count < 2 || count > 128) {
      throw new RangeError("Triple-cut arc sampling exceeds budget");
    }
    seams.push({ ...rim, startAngle, endAngle, count });
    arcs.push(Array.from({ length: count + 1 }, (_, i) => i === 0 ? endpoints[0] : i === count ? endpoints[1] : point(startAngle + span * i / count).map(Math.fround) as Point));
  }
  const positions: number[] = [], occupied = new Set<string>();
  const append = (point: readonly number[]) => {
    const p = point.map(Math.fround), key = p.join(":");
    if (!p.every(Number.isFinite) || occupied.has(key) || positions.length / 3 >= 1536) {
      throw new RangeError("Collapsed or excessive Float32 vertices");
    }
    occupied.add(key);
    positions.push(...p);
    return positions.length / 3 - 1;
  };
  const endpointIds = endpoints.map(append), arcIds = arcs.map((arc) => [endpointIds[0], ...arc.slice(1, -1).map(append), endpointIds[1]]);
  const boundaryPairs = [[0, 1], [0, 2], [1, 2]] as const;
  const groups: number[][] = [];
  const stockPlanes: { normal: Point; offset: number }[] = [];
  let used = 0, lastYield = 0;
  const charge = () => {
    if (++used > maxChecks) {
      throw new RangeError("Triple-cut work budget exceeded");
    }
  };
  for (let k = 0; k < 3; k++) {
    const phase = (["stock", "first-cutter", "second-cutter"] as const)[k];
    const [first, second] = boundaryPairs[k];
    const boundary = [...arcIds[first], ...arcIds[second].slice(1, -1).reverse()];
    const candidates: HullPoint[] = boundary.map((id) => positions.slice(3 * id, 3 * id + 3) as Point);
    const valid = (point: readonly number[]) => k === 0 ? distance(point, centers[1]) > spheres[1].radius + subject.radius * 1e-7 && distance(point, centers[2]) > spheres[2].radius + subject.radius * 1e-7 : distance(point, centers[0]) < subject.radius - subject.radius * 1e-7 && distance(point, centers[3 - k]) > spheres[3 - k].radius + subject.radius * 1e-7;
    function* retained(point: readonly number[], progress: number): Generator<TripleCutProgress, boolean, void> {
      if (!valid(point)) return false;
      const rounded = point.map(Math.fround);
      for (const plane of stockPlanes) {
        charge();
        if (used - lastYield >= 256) { lastYield = used; yield { phase, completed: progress, total: 100000 }; }
        if (!(dot(plane.normal, rounded) < plane.offset - subject.radius * 2 ** -22)) return false;
      }
      return true;
    }
    for (let lat = 0; lat <= latitude; lat++) {
      const theta = Math.PI * lat / latitude, count = lat === 0 || lat === latitude ? 1 : longitude;
      for (let lon = 0; lon < count; lon++) {
        const phi = 2 * Math.PI * lon / longitude, r = spheres[k].radius, c = centers[k];
        const x = Math.sin(theta) * Math.cos(phi), y = Math.sin(theta) * Math.sin(phi), z = Math.cos(theta);
        const point = c.map((value, axis) => value + r * (x * gridX[axis] + y * gridY[axis] + z * gridZ[axis])) as Point;
        if (yield* retained(point, 10000 * lat / (latitude + 1))) {
          candidates.push(point);
        }
      }
      yield { phase, completed: 10000 * (lat + 1) / (latitude + 1), total: 100000 };
    }
    const interior = candidates.slice(boundary.length);
    if (!interior.length) {
      throw new RangeError("Triple-cut patch has no interior samples");
    }
    for (let i = 0; i < boundary.length; i++) {
      const edge = candidates[i];
      let nearest = interior[0], nearestDistance = distance(nearest, edge);
      for (const candidate of interior) {
        charge();
        const candidateDistance = distance(candidate, edge);
        if (candidateDistance < nearestDistance) {
          nearest = candidate;
          nearestDistance = candidateDistance;
        }
        if (used - lastYield >= 256) {
          lastYield = used;
          yield { phase, completed: 10000 + 10000 * i / boundary.length, total: 100000 };
        }
      }
      const direction = edge.map((x, axis) => (x - centers[k][axis]) * 0.8 + (nearest[axis] - centers[k][axis]) * 0.2);
      const magnitude = Math.hypot(...direction), point = direction.map((x, axis) => centers[k][axis] + spheres[k].radius * x / magnitude) as Point;
      if (yield* retained(point, 10000 + 10000 * i / boundary.length)) {
        candidates.push(point);
      }
    }
    if (candidates.length > 512 || used >= maxChecks) {
      throw new RangeError("Triple-cut hull exceeds budget");
    }
    const hull = generateFloat32Hull(candidates, { maxVertices: 512, maxFaces: 1020, maxChecks: maxChecks - used, requiredIndices: boundary.map((_, i) => i) });
    let step = hull.next(), consumed = 0;
    while (step.done !== true) {
      consumed = step.value.checks;
      yield { phase, completed: 20000 + 75000 * consumed / (maxChecks - used), total: 100000 };
      step = hull.next();
    }
    used += consumed;
    const mesh = step.value, local: number[] = [];
    for (let i = 0; i < mesh.indices.length; i += 3) {
      const face = mesh.indices.slice(i, i + 3);
      if (!face.every((id) => id < boundary.length)) {
        local.push(...face);
      }
    }
    if (k === 0) {
      for (let i = 0; i < local.length; i += 3) {
        const face = local.slice(i, i + 3).map((id) => mesh.positions.slice(3 * id, 3 * id + 3));
        const normal = cross(face[1].map((x, axis) => x - face[0][axis]), face[2].map((x, axis) => x - face[0][axis]));
        const length = Math.hypot(...normal);
        if (!(length > 0) || !Number.isFinite(length)) throw new RangeError("Degenerate stock plane");
        const unit = normal.map((x) => x / length) as Point;
        stockPlanes.push({ normal: unit, offset: dot(unit, face[0]) });
      }
    }
    const edges = new Map<string, {
      count: number;
      direction: number;
    }>();
    for (let i = 0; i < local.length; i += 3) {
      for (let q = 0; q < 3; q++) {
        const a = local[i + q], b = local[i + (q + 1) % 3], key = edgeKey(a, b), e = edges.get(key) ?? { count: 0, direction: 0 };
        e.count++;
        e.direction += a < b ? 1 : -1;
        edges.set(key, e);
      }
    }
    const expected = new Set(boundary.map((_, i) => edgeKey(i, (i + 1) % boundary.length)));
    if ([...expected].some((edge) => edges.get(edge)?.count !== 1) || [...edges].some(([edge, e]) => expected.has(edge) ? e.count !== 1 : e.count !== 2 || e.direction !== 0)) {
      throw new RangeError("Triple-cut patch boundary could not be certified");
    }
    const remap = new Map<number, number>(boundary.map((id, i) => [i, id]));
    const indices: number[] = [];
    for (let i = 0; i < local.length; i += 3) {
      const face = local.slice(i, i + 3).map((id) => {
        let mapped = remap.get(id);
        if (mapped === undefined) {
          mapped = append(mesh.positions.slice(3 * id, 3 * id + 3));
          remap.set(id, mapped);
        }
        return mapped;
      });
      indices.push(face[0], face[k === 0 ? 1 : 2], face[k === 0 ? 2 : 1]);
    }
    groups.push(indices);
    yield { phase, completed: 100000, total: 100000 };
  }
  yield { phase: "assembly", completed: 1, total: 1 };
  if (groups.reduce((sum, group) => sum + group.length, 0) / 3 > maxTriangles) {
    throw new RangeError("Triple-cut triangle budget exceeded");
  }
  const incidence = new Map<string, {
    count: number;
    direction: number;
  }>();
  for (const group of groups) {
    for (let i = 0; i < group.length; i += 3) {
      for (let j = 0; j < 3; j++) {
        const a = group[i + j], b = group[i + (j + 1) % 3], key = edgeKey(a, b), e = incidence.get(key) ?? { count: 0, direction: 0 };
        e.count++;
        e.direction += a < b ? 1 : -1;
        incidence.set(key, e);
      }
    }
  }
  if ([...incidence.values()].some((e) => e.count !== 2 || e.direction !== 0)) {
    throw new RangeError("Triple-cut shell is not oriented and watertight");
  }
  const adjacency = new Map<number, number[]>();
  for (const key of incidence.keys()) {
    const [a, b] = key.split(":").map(Number);
    adjacency.set(a, [...adjacency.get(a) ?? [], b]);
    adjacency.set(b, [...adjacency.get(b) ?? [], a]);
  }
  const connected = new Set<number>(), pending = [0];
  while (pending.length) {
    const id = pending.pop()!;
    if (connected.has(id)) {
      continue;
    }
    connected.add(id);
    pending.push(...adjacency.get(id) ?? []);
  }
  const faceCount = groups.reduce((sum, group) => sum + group.length / 3, 0);
  if (connected.size !== positions.length / 3 || connected.size - incidence.size + faceCount !== 2) {
    throw new RangeError("Triple-cut shell is not a connected sphere");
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
  const exactCenters = centers.map((center): ExactPoint => [exact(center[0]), exact(center[1]), exact(center[2])]);
  for (let k = 0; k < 3; k++) {
    for (let i = 0; i < groups[k].length; i += 3) {
      const [a, b, c] = groups[k].slice(i, i + 3).map((id) => points[id]), center = exactCenters[k];
      const ab: ExactPoint = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], ac: ExactPoint = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
      const normal: ExactPoint = [ab[1] * ac[2] - ab[2] * ac[1], ab[2] * ac[0] - ab[0] * ac[2], ab[0] * ac[1] - ab[1] * ac[0]];
      const side = normal[0] * (center[0] - a[0]) + normal[1] * (center[1] - a[1]) + normal[2] * (center[2] - a[2]);
      charge();
      if (k === 0 ? side >= 0n : side <= 0n) {
        throw new RangeError("Triple-cut face has invalid Float32 orientation");
      }
      if (used - lastYield >= 256) {
        lastYield = used;
        yield { phase: "certification", completed: used, total: maxChecks };
      }
    }
  }
  for (let k = 0; k < 3; k++) {
    for (let l = 0; l < k; l++) {
      if (groups[k].length / 3 * (groups[l].length / 3) > 1000000) {
        throw new RangeError("Triple-cut pair budget exceeded");
      }
      for (let i = 0; i < groups[k].length; i += 3) {
        for (let j = 0; j < groups[l].length; j += 3) {
          if (!certifyFloat32TriangleSeparation(points, positions, groups[k].slice(i, i + 3), groups[l].slice(j, j + 3), charge)) {
            throw new RangeError(`Triple-cut patches ${l} and ${k} intersect beyond the shared seams`);
          }
          if (used - lastYield >= 256) {
            lastYield = used;
            yield { phase: "certification", completed: used, total: maxChecks };
          }
        }
      }
    }
  }
  let maxEdgeAngle = 0;
  for (let k = 0; k < 3; k++) {
    for (let i = 0; i < groups[k].length; i += 3) {
      for (let j = 0; j < 3; j++) {
        const a = 3 * groups[k][i + j], b = 3 * groups[k][i + (j + 1) % 3], x = positions.slice(a, a + 3).map((v, axis) => v - centers[k][axis]), y = positions.slice(b, b + 3).map((v, axis) => v - centers[k][axis]);
        const length = Math.hypot(...x) * Math.hypot(...y);
        if (!(length > 0) || !Number.isFinite(length)) {
          throw new RangeError("Unrepresentable triple-cut edge");
        }
        maxEdgeAngle = Math.max(maxEdgeAngle, Math.acos(Math.max(-1, Math.min(1, dot(x, y) / length))));
      }
    }
  }
  if (maxEdgeAngle > 2 * maxAngle + 64 * Number.EPSILON) {
    throw new RangeError("Triple-cut angular budget exceeded");
  }
  yield { phase: "certification", completed: maxChecks, total: maxChecks };
  return { origin: subject.center, positions, subjectIndices: groups[0], cutterIndices: [groups[1], groups[2]], seams: seams as [
      TripleCutSeam,
      TripleCutSeam,
      TripleCutSeam
    ], sampling: { maxAngle, maxEdgeAngle, checks: used } };
}

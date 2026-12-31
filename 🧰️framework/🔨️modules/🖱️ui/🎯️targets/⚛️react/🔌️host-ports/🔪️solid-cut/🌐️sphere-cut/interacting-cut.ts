import { certifyFloat32TriangleSeparation, generateFloat32Hull, type HullPoint } from "./float32-hull.ts";
import { generateSphereCut, type SphereCutOptions, type SphereCutResult, type SphereCutSphere, type SphereCutVector } from "./🟦️.ts";
import { generateSphereUnionBoundary } from "./sphere-union.ts";

export type InteractingSphereCutOptions = SphereCutOptions & {
  maxChecks: number;
  offAxisMaxAngle?: number;
};
export type InteractingSphereCutProgress = {
  phase: "stock" | "union-patches" | "union-certification" | "sampling" | "hull" | "assembly" | "certification";
  completed: number;
  total: number;
};
export type InteractingSphereCutResult = {
  origin: SphereCutVector;
  positions: number[];
  subjectIndices: number[];
  cutterIndices: [number[], number[]];
  rims: [SphereCutResult["rim"], SphereCutResult["rim"]];
  sampling: {
    maxAngle: number;
    maxEdgeAngle: number;
    longitudeSegments: number;
  };
};
type ExactPoint = [bigint, bigint, bigint];

/** 🪨 Certifies a stock cut with one enclosed overlapping spherical cutter. */
export function* generateInteractingSphereCut(
  subject: SphereCutSphere,
  crossing: SphereCutSphere,
  enclosed: SphereCutSphere,
  options: InteractingSphereCutOptions,
): Generator<InteractingSphereCutProgress, InteractingSphereCutResult, void> {
  subject = { center: [...subject.center], radius: subject.radius };
  crossing = { center: [...crossing.center], radius: crossing.radius };
  enclosed = { center: [...enclosed.center], radius: enclosed.radius };
  options = { ...options };
  const { maxAngle: coaxialMaxAngle, offAxisMaxAngle, maxTriangles, maxChecks } = options;
  const finiteInputs = [...subject.center, ...crossing.center, ...enclosed.center, subject.radius, crossing.radius, enclosed.radius, coaxialMaxAngle, maxTriangles, maxChecks].every(Number.isFinite);
  const validRadii = subject.radius > 0 && crossing.radius > 0 && enclosed.radius > 0;
  const validAngles = coaxialMaxAngle > 0 && coaxialMaxAngle <= Math.PI / 2 &&
    (offAxisMaxAngle === undefined || Number.isFinite(offAxisMaxAngle) && offAxisMaxAngle > 0 && offAxisMaxAngle <= Math.PI / 2);
  const validBudgets = Number.isSafeInteger(maxTriangles) && maxTriangles > 0 && Number.isSafeInteger(maxChecks) && maxChecks >= 1 && maxChecks <= 2000000;
  if (!finiteInputs || !validRadii || !validAngles || !validBudgets) {
    throw new RangeError("Invalid interaction cut input or budget");
  }
  const crossingDelta: SphereCutVector = [crossing.center[0] - subject.center[0], crossing.center[1] - subject.center[1], crossing.center[2] - subject.center[2]];
  const enclosedDelta: SphereCutVector = [enclosed.center[0] - subject.center[0], enclosed.center[1] - subject.center[1], enclosed.center[2] - subject.center[2]];
  const between: SphereCutVector = [enclosed.center[0] - crossing.center[0], enclosed.center[1] - crossing.center[1], enclosed.center[2] - crossing.center[2]];
  const crossingDistance = Math.hypot(...crossingDelta);
  const betweenDistance = Math.hypot(...between);
  const earlyCoaxial = Number.isFinite(crossingDistance) &&
    crossingDistance > 0 &&
    Number.isFinite(betweenDistance) &&
    betweenDistance > 0 &&
    Math.hypot(...crossingDelta.map((v, i) => v / crossingDistance + between[i] / betweenDistance)) <= 256 * Number.EPSILON;
  const maxAngle = earlyCoaxial ? coaxialMaxAngle : offAxisMaxAngle ?? coaxialMaxAngle;
  const distance = Math.hypot(...enclosedDelta);
  const scale = Math.max(subject.radius, enclosed.radius, distance);
  const margin = 2 * Math.sqrt(3) * (subject.radius * 2 ** -23 + 2 ** -149);
  if (!Number.isFinite(distance) || !((subject.radius / scale - distance / scale - enclosed.radius / scale) * scale > Math.max(64 * Number.EPSILON * scale, margin))) {
    throw new RangeError("Overlapping cutter must be strictly enclosed");
  }
  let longitude = Math.max(4, Math.ceil(2 * Math.PI / maxAngle));
  if (longitude % 2) {
    longitude++;
  }
  if (!Number.isSafeInteger(longitude) || longitude > 128) {
    throw new RangeError("Interaction cut sampling exceeds work budget");
  }
  const samplingAngle = Math.min(maxAngle, 2 * Math.PI / (longitude - 0.125));
  const stockGenerator = generateSphereCut(subject, crossing, {
    maxAngle: samplingAngle,
    maxTriangles: Math.min(maxTriangles, 30000)
  });
  let stockStep = stockGenerator.next();
  while (stockStep.done !== true) {
    yield {
      phase: "stock",
      completed: stockStep.value.completedRings,
      total: stockStep.value.totalRings
    };
    stockStep = stockGenerator.next();
  }
  const stock = stockStep.value;
  if (stock.sampling.longitudeSegments !== longitude) {
    throw new RangeError("Inconsistent stock rim sampling");
  }
  const unionGenerator = generateSphereUnionBoundary(crossing, enclosed, {
    maxAngle: samplingAngle,
    maxTriangles: Math.min(maxTriangles, 30000),
    maxChecks
  }, subject.center);
  let unionStep = unionGenerator.next();
  let checks = 0;
  while (unionStep.done !== true) {
    if (unionStep.value.phase === "certification") {
      checks = unionStep.value.completed;
    }
    yield {
      phase: unionStep.value.phase === "patches" ? "union-patches" : "union-certification",
      completed: unionStep.value.completed,
      total: unionStep.value.total
    };
    unionStep = unionGenerator.next();
  }
  const union = unionStep.value;
  if (union.rim.count !== longitude) {
    throw new RangeError("Inconsistent interaction rim sampling");
  }
  const crossingCenterLocal = crossingDelta;
  const capRims = [stock.rim, union.rim];
  const cross = (x: SphereCutVector, y: SphereCutVector): SphereCutVector => [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
  const dot = (x: SphereCutVector, y: SphereCutVector) => x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
  const capAngles = capRims.map((rim) => {
    const offset: SphereCutVector = [
      rim.center[0] - crossingCenterLocal[0],
      rim.center[1] - crossingCenterLocal[1],
      rim.center[2] - crossingCenterLocal[2],
    ];
    return Math.atan2(rim.radius, dot(offset, rim.axis));
  });
  const capSeparation = Math.atan2(Math.hypot(...cross(capRims[0].axis, capRims[1].axis)), dot(capRims[0].axis, capRims[1].axis));
  const capGap = capSeparation - capAngles[0] - capAngles[1];
  if (!(capGap > 128 * Number.EPSILON) || !(2 * crossing.radius * Math.sin(capGap / 2) > margin)) {
    throw new RangeError("Interaction caps are not strictly separated");
  }
  const axis = stock.rim.axis;
  const axisMismatch = Math.hypot(...axis.map((v, i) => v + union.rim.axis[i]));
  const rimUMismatch = Math.hypot(...stock.rim.u.map((v, i) => v + union.rim.u[i]));
  const rimVMismatch = Math.hypot(...stock.rim.v.map((v, i) => v - union.rim.v[i]));
  const coaxial = axisMismatch <= 256 * Number.EPSILON && rimUMismatch <= 256 * Number.EPSILON && rimVMismatch <= 256 * Number.EPSILON;
  const nonzeroAxes = crossingDelta.map((v, i) => v !== 0 ? i : -1).filter(i => i >= 0);
  const cardinal = coaxial && nonzeroAxes.length === 1 && enclosedDelta.every((v, i) => i === nonzeroAxes[0] || v === 0);
  let positions: number[] = [];
  let beltIndices: number[] = [];
  let beltVertices: number[] = [];
  if (coaxial) {
    const seen = new Set<string>();
    const add = (point: number[]) => {
      const p = point.map(Math.fround);
      const key = p.join(":");
      if (!p.every(Number.isFinite) || seen.has(key) || positions.length / 3 >= 1536) {
        throw new RangeError("Collapsed or excessive Float32 belt vertices");
      }
      seen.add(key);
      const id = positions.length / 3;
      positions.push(...p);
      return id;
    };
    for (let j = 0; j < longitude; j++) {
      add(stock.positions.slice(3 * j, 3 * j + 3));
    }
    for (let j = 0; j < longitude; j++) {
      add(union.positions.slice(3 * j, 3 * j + 3));
    }
    const firstAngle = capAngles[0];
    const secondAngle = Math.PI - capAngles[1];
    const span = secondAngle - firstAngle;
    if (!(span > 128 * Number.EPSILON)) {
      throw new RangeError("Interaction rims are not strictly separated");
    }
    const beltRings = Math.max(1, Math.ceil(span / samplingAngle));
    if ((beltRings + 1) * longitude > 1536) {
      throw new RangeError("Interaction belt exceeds vertex budget");
    }
    let previous = Array.from({
      length: longitude
    }, (_, j) => j);
    beltVertices = Array.from({
      length: 2 * longitude
    }, (_, j) => j);
    for (let i = 1; i <= beltRings; i++) {
      let current: number[];
      if (i === beltRings) {
        current = Array.from({
          length: longitude
        }, (_, j) => longitude + (longitude / 2 - j + longitude) % longitude);
      } else {
        current = [];
        const theta = firstAngle + span * i / beltRings;
        const axial = crossing.radius * Math.cos(theta);
        const radial = crossing.radius * Math.sin(theta);
        for (let j = 0; j < longitude; j++) {
          const phi = 2 * Math.PI * j / longitude;
          const c = Math.cos(phi);
          const sn = Math.sin(phi);
          current.push(add([
            crossingCenterLocal[0] + axis[0] * axial + radial * (stock.rim.u[0] * c + stock.rim.v[0] * sn),
            crossingCenterLocal[1] + axis[1] * axial + radial * (stock.rim.u[1] * c + stock.rim.v[1] * sn),
            crossingCenterLocal[2] + axis[2] * axial + radial * (stock.rim.u[2] * c + stock.rim.v[2] * sn),
          ]));
        }
        beltVertices.push(...current);
      }
      for (let j = 0; j < longitude; j++) {
        const next = (j + 1) % longitude;
        beltIndices.push(previous[j], previous[next], current[j], previous[next], current[next], current[j]);
      }
      previous = current;
      yield {
        phase: "sampling",
        completed: i,
        total: beltRings
      };
    }
  } else {
    const latitude = Math.max(2, Math.ceil(Math.PI / samplingAngle));
    if (!Number.isSafeInteger(latitude) || (latitude + 5) * longitude + 2 > 512) {
      throw new RangeError("Interaction stock sampling exceeds vertex budget");
    }
    const stockPlanes: {
      normal: [number, number, number];
      offset: number;
    }[] = [];
    for (let i = 0; i < stock.subjectIndices.length; i += 3) {
      if (++checks > maxChecks) {
        throw new RangeError("Interaction sampling exceeds work budget");
      }
      const trianglePoints = stock.subjectIndices.slice(i, i + 3).map(id => stock.positions.slice(3 * id, 3 * id + 3).map(Math.fround));
      const firstEdge = trianglePoints[1].map((v, k) => v - trianglePoints[0][k]);
      const secondEdge = trianglePoints[2].map((v, k) => v - trianglePoints[0][k]);
      const normal: [number, number, number] = [
        firstEdge[1] * secondEdge[2] - firstEdge[2] * secondEdge[1],
        firstEdge[2] * secondEdge[0] - firstEdge[0] * secondEdge[2],
        firstEdge[0] * secondEdge[1] - firstEdge[1] * secondEdge[0],
      ];
      const length = Math.hypot(...normal);
      if (!(length > 0) || !Number.isFinite(length)) {
        throw new RangeError("Degenerate Float32 stock sampling face");
      }
      for (let k = 0; k < 3; k++) {
        normal[k] /= length;
      }
      const offset = normal[0] * trianglePoints[0][0] + normal[1] * trianglePoints[0][1] + normal[2] * trianglePoints[0][2];
      if (!(offset > 0) || !Number.isFinite(offset)) {
        throw new RangeError("Invalid Float32 stock sampling orientation");
      }
      stockPlanes.push({
        normal,
        offset
      });
      if (i % 768 === 0) {
        yield {
          phase: "sampling",
          completed: 0,
          total: 512
        };
      }
    }
    const candidates: HullPoint[] = [];
    const seen = new Set<string>();
    const add = (point: HullPoint, required: boolean) => {
      const key = point.map(Math.fround).join(":");
      if (seen.has(key)) {
        if (required) {
          throw new RangeError("Rounded interaction rims coincide");
        }
        return;
      }
      seen.add(key);
      candidates.push(point);
    };
    for (let j = 0; j < longitude; j++) {
      add([stock.positions[3 * j], stock.positions[3 * j + 1], stock.positions[3 * j + 2]], true);
    }
    for (let j = 0; j < longitude; j++) {
      add([union.positions[3 * j], union.positions[3 * j + 1], union.positions[3 * j + 2]], true);
    }
    let samplingYield = checks;
    function* retained(point: HullPoint): Generator<InteractingSphereCutProgress, boolean, void> {
      const behindEveryCap = capRims.every((rim) => {
        const x = point[0] - rim.center[0];
        const y = point[1] - rim.center[1];
        const z = point[2] - rim.center[2];
        return x * rim.axis[0] + y * rim.axis[1] + z * rim.axis[2] < -subject.radius * 1e-8;
      });
      if (!behindEveryCap) {
        return false;
      }
      const p = point.map(Math.fround);
      for (const plane of stockPlanes) {
        if (++checks > maxChecks) {
          throw new RangeError("Interaction sampling exceeds work budget");
        }
        if (checks - samplingYield >= 256) {
          samplingYield = checks;
          yield {
            phase: "sampling",
            completed: candidates.length,
            total: 512
          };
        }
        if (!(plane.normal[0] * p[0] + plane.normal[1] * p[1] + plane.normal[2] * p[2] - plane.offset < -subject.radius * 2 ** -22)) {
          return false;
        }
      }
      return true;
    }
    for (let k = 0; k < 2; k++) {
      for (let layer = 1; layer <= 2; layer++) {
        const theta = capAngles[k] + layer * samplingAngle / 2;
        const rim = capRims[k];
        if (theta >= Math.PI) {
          continue;
        }
        for (let j = 0; j < longitude; j++) {
          const phi = 2 * Math.PI * j / longitude;
          const c = Math.cos(phi);
          const sn = Math.sin(phi);
          const axial = crossing.radius * Math.cos(theta);
          const radial = crossing.radius * Math.sin(theta);
          const point: HullPoint = [
            crossingCenterLocal[0] + rim.axis[0] * axial + radial * (rim.u[0] * c + rim.v[0] * sn),
            crossingCenterLocal[1] + rim.axis[1] * axial + radial * (rim.u[1] * c + rim.v[1] * sn),
            crossingCenterLocal[2] + rim.axis[2] * axial + radial * (rim.u[2] * c + rim.v[2] * sn),
          ];
          if (yield* retained(point)) {
            add(point, false);
          }
        }
        yield {
          phase: "sampling",
          completed: candidates.length,
          total: 512
        };
      }
    }
    for (let i = 0; i <= latitude; i++) {
      const theta = Math.PI * i / latitude;
      const count = i === 0 || i === latitude ? 1 : longitude;
      for (let j = 0; j < count; j++) {
        const phi = 2 * Math.PI * j / longitude;
        const point: HullPoint = [
          crossingCenterLocal[0] + crossing.radius * Math.sin(theta) * Math.cos(phi),
          crossingCenterLocal[1] + crossing.radius * Math.sin(theta) * Math.sin(phi),
          crossingCenterLocal[2] + crossing.radius * Math.cos(theta),
        ];
        if (yield* retained(point)) {
          add(point, false);
        }
      }
      yield {
        phase: "sampling",
        completed: candidates.length,
        total: 512
      };
    }
    if (checks >= maxChecks) {
      throw new RangeError("Interaction certification exceeds work budget");
    }
    const hull = generateFloat32Hull(candidates, {
      maxVertices: 512,
      maxFaces: 1020,
      maxChecks: maxChecks - checks,
      requiredIndices: Array.from({
        length: 2 * longitude
      }, (_, i) => i)
    });
    let hullStep = hull.next();
    let hullChecks = 0;
    while (hullStep.done !== true) {
      hullChecks = hullStep.value.checks;
      yield {
        phase: "hull",
        completed: checks + hullChecks,
        total: maxChecks
      };
      hullStep = hull.next();
    }
    checks += hullChecks;
    const hullResult = hullStep.value;
    const capFaces: number[][] = [[], []];
    positions = hullResult.positions;
    for (let i = 0; i < hullResult.indices.length; i += 3) {
      const [x, y, z] = hullResult.indices.slice(i, i + 3);
      const k = x < 2 * longitude ? Math.floor(x / longitude) : -1;
      if (k >= 0 && y >= k * longitude && y < (k + 1) * longitude && z >= k * longitude && z < (k + 1) * longitude) {
        capFaces[k].push(x, y, z);
      } else {
        beltIndices.push(x, z, y);
      }
    }
    const keyOf = (x: number, y: number) => `${Math.min(x, y)}:${Math.max(x, y)}`;
    const rimEdges = new Set<string>();
    for (let k = 0; k < 2; k++) {
      if (capFaces[k].length !== 3 * (longitude - 2)) {
        throw new RangeError("Interaction cap lid is incomplete");
      }
      const edges = new Map<string, number>();
      for (let i = 0; i < capFaces[k].length; i += 3) {
        for (let j = 0; j < 3; j++) {
          const key = keyOf(capFaces[k][i + j], capFaces[k][i + (j + 1) % 3]);
          edges.set(key, (edges.get(key) ?? 0) + 1);
        }
      }
      for (let j = 0; j < longitude; j++) {
        const key = keyOf(k * longitude + j, k * longitude + (j + 1) % longitude);
        if (edges.get(key) !== 1) {
          throw new RangeError("Interaction rim is incomplete");
        }
        rimEdges.add(key);
      }
      if ([...edges].some(([key, count]) => count !== (rimEdges.has(key) ? 1 : 2))) {
        throw new RangeError("Interaction cap lid is not a disk");
      }
    }
    const beltEdges = new Map<string, {
      count: number;
      direction: number;
    }>();
    for (let i = 0; i < beltIndices.length; i += 3) {
      for (let j = 0; j < 3; j++) {
        const x = beltIndices[i + j];
        const y = beltIndices[i + (j + 1) % 3];
        const key = keyOf(x, y);
        const edge = beltEdges.get(key) ?? {
          count: 0,
          direction: 0
        };
        edge.count++;
        edge.direction += x < y ? 1 : -1;
        beltEdges.set(key, edge);
      }
    }
    const invalidBeltEdge = [...beltEdges].some(([key, edge]) =>
      rimEdges.has(key) ? edge.count !== 1 : edge.count !== 2 || edge.direction !== 0,
    );
    const missingRimEdge = [...rimEdges].some((key) => beltEdges.get(key)?.count !== 1);
    if (invalidBeltEdge || missingRimEdge) {
      throw new RangeError("Interaction boundary does not match both rims");
    }
    beltVertices = [...new Set(beltIndices)];
  }
  const occupied = new Set<string>();
  for (let i = 0; i < positions.length; i += 3) {
    occupied.add(positions.slice(i, i + 3).join(":"));
  }
  const append = (point: number[]) => {
    const q = point.map(Math.fround);
    const key = q.join(":");
    if (!q.every(Number.isFinite) || occupied.has(key) || positions.length / 3 >= 1536) {
      throw new RangeError("Collapsed or excessive Float32 interaction vertices");
    }
    occupied.add(key);
    const id = positions.length / 3;
    positions.push(...q);
    return id;
  };
  const stockRemap = new Map<number, number>();
  for (let j = 0; j < longitude; j++) {
    stockRemap.set(j, j);
  }
  const subjectIndices: number[] = [];
  const stockVertices = Array.from({
    length: longitude
  }, (_, i) => i);
  for (const old of stock.subjectIndices) {
    let id = stockRemap.get(old);
    if (id === undefined) {
      id = append(stock.positions.slice(3 * old, 3 * old + 3));
      stockRemap.set(old, id);
      stockVertices.push(id);
    }
    subjectIndices.push(id);
  }
  const unionRemap = new Map<number, number>();
  const unionRim: number[] = [];
  for (let j = 0; j < longitude; j++) {
    const id = longitude + j;
    unionRemap.set(j, id);
    unionRim.push(id);
  }
  const enclosedIndices: number[] = [];
  const enclosedVertices = [...unionRim];
  for (let i = 0; i < union.sphereIndices[1].length; i += 3) {
    const face: number[] = [];
    for (const old of union.sphereIndices[1].slice(i, i + 3)) {
      let id = unionRemap.get(old);
      if (id === undefined) {
        id = append(union.positions.slice(3 * old, 3 * old + 3));
        unionRemap.set(old, id);
        enclosedVertices.push(id);
      }
      face.push(id);
    }
    enclosedIndices.push(face[0], face[2], face[1]);
  }
  if ((subjectIndices.length + beltIndices.length + enclosedIndices.length) / 3 > maxTriangles) {
    throw new RangeError("Interaction output exceeds triangle budget");
  }
  yield {
    phase: "assembly",
    completed: 1,
    total: 1
  };
  const view = new DataView(new ArrayBuffer(4));
  const exact = (value: number): bigint => {
    view.setFloat32(0, value);
    const bits = view.getUint32(0);
    const exponent = bits >>> 23 & 255;
    const mantissa = bits & 0x7fffff;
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
  const stockCenter = points.length;
  points.push([0n, 0n, 0n]);
  const crossingCenter = points.length;
  points.push([exact(crossingCenterLocal[0]), exact(crossingCenterLocal[1]), exact(crossingCenterLocal[2])]);
  let lastYield = checks;
  const charge = () => {
    if (++checks > maxChecks) {
      throw new RangeError("Interaction cut certification exceeds work budget");
    }
  };
  const orient = (a: number, b: number, c: number, p: number): bigint => {
    charge();
    const A = points[a];
    const B = points[b];
    const C = points[c];
    const P = points[p];
    const x = B[0] - A[0];
    const y = B[1] - A[1];
    const z = B[2] - A[2];
    const X = C[0] - A[0];
    const Y = C[1] - A[1];
    const Z = C[2] - A[2];
    return (y * Z - z * Y) * (P[0] - A[0]) + (z * X - x * Z) * (P[1] - A[1]) + (x * Y - y * X) * (P[2] - A[2]);
  };
  for (let i = 0; i < (stock.sampling.subjectRings - 1) * longitude * 6; i += 6) {
    const a = subjectIndices[i];
    const b = subjectIndices[i + 1];
    const c = subjectIndices[i + 2];
    const d = subjectIndices[i + 5];
    if (orient(a, b, c, d) > 0n) {
      subjectIndices.splice(i, 6, a, b, d, a, d, c);
    }
    if (checks - lastYield >= 256) {
      lastYield = checks;
      yield {
        phase: "certification",
        completed: checks,
        total: maxChecks
      };
    }
  }
  if (coaxial) {
    for (let i = 0; i < beltIndices.length; i += 6) {
      const a = beltIndices[i];
      const c = beltIndices[i + 1];
      const b = beltIndices[i + 2];
      const d = beltIndices[i + 4];
      if (orient(a, b, c, d) > 0n) {
        beltIndices.splice(i, 6, a, d, b, a, c, d);
      }
      if (checks - lastYield >= 256) {
        lastYield = checks;
        yield {
          phase: "certification",
          completed: checks,
          total: maxChecks
        };
      }
    }
  }
  const edges = new Map<string, {
    count: number;
    direction: number;
  }>();
  for (const indices of [subjectIndices, beltIndices, enclosedIndices]) {
    for (let i = 0; i < indices.length; i += 3) {
      for (let j = 0; j < 3; j++) {
        const a = indices[i + j];
        const b = indices[i + (j + 1) % 3];
        const key = `${Math.min(a, b)}:${Math.max(a, b)}`;
        const e = edges.get(key) ?? {
          count: 0,
          direction: 0
        };
        e.count++;
        e.direction += a < b ? 1 : -1;
        edges.set(key, e);
      }
    }
  }
  if ([...edges.values()].some(e => e.count !== 2 || e.direction !== 0)) {
    throw new RangeError("Interaction cut mesh is not watertight and oriented");
  }
  for (let i = 0; i < subjectIndices.length; i += 3) {
    const a = subjectIndices[i];
    const b = subjectIndices[i + 1];
    const c = subjectIndices[i + 2];
    if (orient(a, b, c, stockCenter) >= 0n) {
      throw new RangeError("Degenerate or inverted Float32 stock face");
    }
    const end = (stock.sampling.subjectRings - 1) * longitude * 6;
    const allowed = i < end ? subjectIndices.slice(Math.floor(i / 6) * 6, Math.floor(i / 6) * 6 + 6) : [a, b, c];
    for (const p of stockVertices) {
      const side = orient(a, b, c, p);
      if (side > 0n || side === 0n && !allowed.includes(p)) {
        throw new RangeError("Float32 stock patch is not strictly convex");
      }
      if (checks - lastYield >= 256) {
        lastYield = checks;
        yield {
          phase: "certification",
          completed: checks,
          total: maxChecks
        };
      }
    }
    for (const p of beltVertices) {
      const side = orient(a, b, c, p);
      if (side > 0n || side === 0n && !allowed.includes(p)) {
        throw new RangeError("Float32 crossing cutter crosses stock");
      }
      if (checks - lastYield >= 256) {
        lastYield = checks;
        yield {
          phase: "certification",
          completed: checks,
          total: maxChecks
        };
      }
    }
    for (const p of enclosedVertices) {
      if (orient(a, b, c, p) >= 0n) {
        throw new RangeError("Float32 enclosed cutter crosses stock");
      }
      if (checks - lastYield >= 256) {
        lastYield = checks;
        yield {
          phase: "certification",
          completed: checks,
          total: maxChecks
        };
      }
    }
  }
  for (let i = 0; i < beltIndices.length; i += 3) {
    const a = beltIndices[i];
    const b = beltIndices[i + 2];
    const c = beltIndices[i + 1];
    if (orient(a, b, c, crossingCenter) >= 0n) {
      throw new RangeError("Degenerate or inverted Float32 crossing face");
    }
    const allowed = coaxial ? beltIndices.slice(Math.floor(i / 6) * 6, Math.floor(i / 6) * 6 + 6) : undefined;
    for (const p of beltVertices) {
      const side = orient(a, b, c, p);
      if (side > 0n || side === 0n && allowed !== undefined && !allowed.includes(p)) {
        throw new RangeError("Float32 crossing patch is not strictly convex");
      }
      if (checks - lastYield >= 256) {
        lastYield = checks;
        yield {
          phase: "certification",
          completed: checks,
          total: maxChecks
        };
      }
    }
  }
  if (cardinal) {
    const axisIndex = nonzeroAxes[0];
    const sign = Math.sign(crossingDelta[axisIndex]);
    const zStock = sign * positions[axisIndex];
    const zUnion = sign * positions[3 * longitude + axisIndex];
    const stockRim = new Set(Array.from({
      length: longitude
    }, (_, i) => i));
    const innerRim = new Set(Array.from({
      length: longitude
    }, (_, i) => longitude + i));
    if (!(zStock > zUnion)) {
      throw new RangeError("Rounded overlap rims are not separated");
    }
    for (const id of stockVertices) {
      const z = sign * positions[3 * id + axisIndex];
      if (stockRim.has(id) ? z !== zStock : !(z < zStock)) {
        throw new RangeError("Float32 stock patch crosses its rim plane");
      }
    }
    for (const id of enclosedVertices) {
      const z = sign * positions[3 * id + axisIndex];
      if (innerRim.has(id) ? z !== zUnion : !(z < zUnion)) {
        throw new RangeError("Float32 enclosed patch crosses its rim plane");
      }
    }
    for (const id of beltVertices) {
      const z = sign * positions[3 * id + axisIndex];
      if (stockRim.has(id) ? z !== zStock : innerRim.has(id) ? z !== zUnion : !(z > zUnion && z < zStock)) {
        throw new RangeError("Float32 belt crosses its rim planes");
      }
    }
  } else {
    if (beltIndices.length / 3 * (enclosedIndices.length / 3) > 1000000) {
      throw new RangeError("Oblique overlap pair budget exceeded");
    }
    for (let i = 0; i < beltIndices.length; i += 3) {
      for (let j = 0; j < enclosedIndices.length; j += 3) {
        if (!certifyFloat32TriangleSeparation(points, positions, beltIndices.slice(i, i + 3), enclosedIndices.slice(j, j + 3), charge)) {
          throw new RangeError("Float32 oblique cutter patches intersect beyond the shared rim");
        }
        if (checks - lastYield >= 256) {
          lastYield = checks;
          yield {
            phase: "certification",
            completed: checks,
            total: maxChecks
          };
        }
      }
    }
  }
  let maxEdgeAngle = 0;
  const sources = [subject, crossing, enclosed];
  const groups = [subjectIndices, beltIndices, enclosedIndices];
  for (let k = 0; k < groups.length; k++) {
    const center = sources[k].center.map((value, i) => value - subject.center[i]);
    for (let i = 0; i < groups[k].length; i += 3) {
      for (let j = 0; j < 3; j++) {
        const x = groups[k][i + j] * 3;
        const y = groups[k][i + (j + 1) % 3] * 3;
        const u = [positions[x] - center[0], positions[x + 1] - center[1], positions[x + 2] - center[2]];
        const v = [positions[y] - center[0], positions[y + 1] - center[1], positions[y + 2] - center[2]];
        const lu = Math.hypot(...u);
        const lv = Math.hypot(...v);
        if (!(lu > 0) || !(lv > 0)) {
          throw new RangeError("Unrepresentable overlap edge");
        }
        const dot = u.reduce((sum, value, axis) => sum + value / lu * (v[axis] / lv), 0);
        maxEdgeAngle = Math.max(maxEdgeAngle, Math.acos(Math.max(-1, Math.min(1, dot))));
      }
    }
  }
  if (maxEdgeAngle > 2 * maxAngle + 64 * Number.EPSILON) {
    throw new RangeError("Interaction cut exceeds angular work budget");
  }
  yield {
    phase: "certification",
    completed: checks,
    total: maxChecks
  };
  return {
    origin: [...subject.center],
    positions,
    subjectIndices,
    cutterIndices: [beltIndices, enclosedIndices],
    rims: [stock.rim, union.rim],
    sampling: {
      maxAngle: samplingAngle,
      maxEdgeAngle,
      longitudeSegments: longitude
    }
  };
}

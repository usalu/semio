import { generateSphereCavity, generateSphereCavityStock, type SphereCutOptions, type SphereCutSphere, type SphereCutVector } from "./🟦️.ts";
import { generateSphereUnionBoundary, type SphereUnionResult } from "./sphere-union.ts";
export type OverlapCavitiesOptions = SphereCutOptions & {
  maxChecks: number;
};
export type OverlapCavitiesProgress = {
  phase: "stock" | "union-patches" | "union-certification" | "cavity" | "assembly" | "certification";
  completed: number;
  total: number;
};
export type OverlapCavitiesResult = {
  origin: SphereCutVector;
  positions: number[];
  subjectIndices: number[];
  cutterIndices: [
    number[],
    number[],
    number[]
  ];
  unionRim: SphereUnionResult["rim"];
  sampling: {
    maxAngle: number;
    clearance: number;
    checks: number;
  };
};
type Point = [
  bigint,
  bigint,
  bigint
];
/** 🪺 Certifies an enclosed two-sphere union and a separate enclosed spherical cavity. */
export function* generateOverlappingCavities(subjectInput: SphereCutSphere, cutterInput: readonly SphereCutSphere[], optionsInput: OverlapCavitiesOptions): Generator<OverlapCavitiesProgress, OverlapCavitiesResult, void> {
  if (cutterInput.length !== 3) {
    throw new RangeError("Exactly three spherical cutters are required");
  }
  const subject = { center: [...subjectInput.center] as SphereCutVector, radius: subjectInput.radius };
  const cutters = cutterInput.map((cutter) => ({ center: [...cutter.center] as SphereCutVector, radius: cutter.radius }));
  const options = { ...optionsInput }, { maxAngle, maxTriangles, maxChecks } = options;
  if (![...subject.center, subject.radius, maxAngle, maxTriangles, maxChecks].every(Number.isFinite) || subject.radius <= 0 || maxAngle <= 0 || maxAngle > Math.PI / 2 || !Number.isSafeInteger(maxTriangles) || maxTriangles < 1 || maxTriangles > 200000 || !Number.isSafeInteger(maxChecks) || maxChecks < 1 || maxChecks > 2000000) {
    throw new RangeError("Invalid overlapping-cavities input or budget");
  }
  if (cutters.some((sphere) => ![...sphere.center, sphere.radius].every(Number.isFinite) || sphere.radius <= 0 || sphere.radius >= subject.radius)) {
    throw new RangeError("Invalid enclosed cutter");
  }
  const centers = cutters.map((sphere) => sphere.center.map((value, axis) => value - subject.center[axis]));
  const rounding = 4 * Math.sqrt(3) * (subject.radius * 2 ** -23 + 2 ** -149);
  for (let k = 0; k < 2; k++) {
    const distance = Math.hypot(...centers[k].map((value, axis) => value - centers[2][axis]));
    const scale = Math.max(distance, cutters[k].radius, cutters[2].radius);
    if (!Number.isFinite(distance) || !((distance / scale - cutters[k].radius / scale - cutters[2].radius / scale) * scale > Math.max(rounding, 64 * Number.EPSILON * scale))) {
      throw new RangeError("Independent cavity must be strictly disjoint after Float32 rounding");
    }
  }
  const stockTask = generateSphereCavityStock(subject, cutters, { maxAngle, maxTriangles });
  let stockStep = stockTask.next();
  while (stockStep.done !== true) {
    yield { phase: "stock", completed: stockStep.value.completedRings, total: stockStep.value.totalRings };
    stockStep = stockTask.next();
  }
  const stock = stockStep.value;
  const unionTask = generateSphereUnionBoundary(cutters[0], cutters[1], { maxAngle, maxTriangles, maxChecks }, subject.center);
  let unionStep = unionTask.next(), checks = 0;
  while (unionStep.done !== true) {
    if (unionStep.value.phase === "certification") {
      checks = unionStep.value.completed;
    }
    yield { phase: unionStep.value.phase === "patches" ? "union-patches" : "union-certification", completed: unionStep.value.completed, total: unionStep.value.total };
    unionStep = unionTask.next();
  }
  const union = unionStep.value;
  const cavityTask = generateSphereCavity(subject, cutters[2], { maxAngle, maxTriangles });
  let cavityStep = cavityTask.next();
  while (cavityStep.done !== true) {
    yield { phase: "cavity", completed: cavityStep.value.completedRings, total: cavityStep.value.totalRings };
    cavityStep = cavityTask.next();
  }
  const cavity = cavityStep.value;
  const totalTriangles = (stock.subjectIndices.length + union.sphereIndices[0].length + union.sphereIndices[1].length + cavity.cutterIndices.length) / 3;
  if (totalTriangles > maxTriangles) {
    throw new RangeError("Overlapping-cavities triangle budget exceeded");
  }
  const positions: number[] = [], subjectIndices = stock.subjectIndices;
  const assemblyTotal = stock.positions.length + union.positions.length + union.sphereIndices[0].length + union.sphereIndices[1].length + cavity.cutterIndices.length;
  let assembled = 0;
  for (const value of stock.positions) {
    const rounded = Math.fround(value);
    if (!Number.isFinite(rounded)) {
      throw new RangeError("Unrepresentable Float32 stock");
    }
    positions.push(rounded);
    if (++assembled % 768 === 0) {
      yield { phase: "assembly", completed: assembled, total: assemblyTotal };
    }
  }
  const offset = positions.length / 3;
  for (let i = 0; i < union.positions.length; i++) {
    positions.push(union.positions[i]);
    if (++assembled % 768 === 0) {
      yield { phase: "assembly", completed: assembled, total: assemblyTotal };
    }
  }
  const cutterIndices: [
    number[],
    number[],
    number[]
  ] = [[], [], []];
  for (let k = 0; k < 2; k++) {
    for (let i = 0; i < union.sphereIndices[k].length; i += 3) {
      const face = union.sphereIndices[k];
      cutterIndices[k].push(offset + face[i], offset + face[i + 2], offset + face[i + 1]);
      assembled += 3;
      if (assembled % 768 < 3) {
        yield { phase: "assembly", completed: assembled, total: assemblyTotal };
      }
    }
  }
  const remap = new Map<number, number>();
  for (let i = 0; i < cavity.cutterIndices.length; i++) {
    const old = cavity.cutterIndices[i];
    let id = remap.get(old);
    if (id === undefined) {
      id = positions.length / 3;
      const point = cavity.positions.slice(3 * old, 3 * old + 3).map(Math.fround);
      if (!point.every(Number.isFinite)) {
        throw new RangeError("Unrepresentable Float32 cavity");
      }
      positions.push(...point);
      remap.set(old, id);
    }
    cutterIndices[2].push(id);
    if (++assembled % 768 === 0) {
      yield { phase: "assembly", completed: assembled, total: assemblyTotal };
    }
  }
  yield { phase: "assembly", completed: assembled, total: assemblyTotal };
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
  const points: Point[] = [];
  for (let i = 0; i < positions.length; i += 3) {
    if (++checks > maxChecks) {
      throw new RangeError("Overlapping-cavities certification exceeds work budget");
    }
    points.push([exact(positions[i]), exact(positions[i + 1]), exact(positions[i + 2])]);
    if (checks % 256 === 0) {
      yield { phase: "certification", completed: checks, total: maxChecks };
    }
  }
  const centerPoints: Point[] = [[0n, 0n, 0n], [exact(centers[2][0]), exact(centers[2][1]), exact(centers[2][2])]];
  let lastYield = checks;
  for (const [k, indices] of [subjectIndices, cutterIndices[2]].entries()) {
    const edges = new Map<string, {
      count: number;
      direction: number;
    }>();
    for (let i = 0; i < indices.length; i += 3) {
      if (++checks > maxChecks) {
        throw new RangeError("Overlapping-cavities certification exceeds work budget");
      }
      const ids = indices.slice(i, i + 3), [a, b, c] = ids.map((id) => points[id]), center = centerPoints[k];
      const ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
      const side = (ab[1] * ac[2] - ab[2] * ac[1]) * (center[0] - a[0]) + (ab[2] * ac[0] - ab[0] * ac[2]) * (center[1] - a[1]) + (ab[0] * ac[1] - ab[1] * ac[0]) * (center[2] - a[2]);
      if (k === 0 ? side >= 0n : side <= 0n) {
        throw new RangeError("Degenerate or inverted Float32 spherical shell");
      }
      for (let j = 0; j < 3; j++) {
        const a = ids[j], b = ids[(j + 1) % 3], key = `${Math.min(a, b)}:${Math.max(a, b)}`, edge = edges.get(key) ?? { count: 0, direction: 0 };
        edge.count++;
        edge.direction += a < b ? 1 : -1;
        edges.set(key, edge);
      }
      if (checks - lastYield >= 256) {
        lastYield = checks;
        yield { phase: "certification", completed: checks, total: maxChecks };
      }
    }
    if ([...edges.values()].some((edge) => edge.count !== 2 || edge.direction !== 0)) {
      throw new RangeError("Spherical shell is not oriented and watertight");
    }
  }
  yield { phase: "certification", completed: maxChecks, total: maxChecks };
  return { origin: subject.center, positions, subjectIndices, cutterIndices, unionRim: union.rim, sampling: { maxAngle: Math.max(stock.sampling.maxAngle, union.sampling.maxAngle, cavity.sampling.maxAngle), clearance: stock.sampling.clearance, checks } };
}

import { appendCutCavities } from "./multi-cut-cavities.ts";
import { planSphereCuts, type SphereCutsPlan } from "./multi-cut.ts";
import { planCavityStock, type SphereCutOptions, type SphereCutProgress, type SphereCutResult, type SphereCutSphere, type SphereCutVector } from "./🟦️.ts";

export type OpposedSphereCutsResult = { origin: SphereCutVector; positions: number[]; subjectIndices: number[]; cutterIndices: number[][]; cavityIndices: number[][]; rims: SphereCutResult["rim"][]; sampling: { maxAngle: number; longitudeSegments: number; subjectRings: number; cutterRings: [number, number] } };
type Quad = [number, number, number, number];

/** 🧱 Builds and certifies a closed sphere with two opposed coaxial transverse cutters. */
export function* generateOpposedSphereCuts(subject: SphereCutSphere, cutters: readonly SphereCutSphere[], options: SphereCutOptions, cavities: readonly SphereCutSphere[] = []): Generator<SphereCutProgress, OpposedSphereCutsResult, void> {
  if (cutters.length !== 2) throw new RangeError("Exactly two opposed cutters are required");
  options = { ...options };
  cavities = cavities.map((cavity) => ({ center: [...cavity.center], radius: cavity.radius }));
  subject = { center: [...subject.center], radius: subject.radius };
  cutters = cutters.map<SphereCutSphere>((c) => ({ center: [...c.center], radius: c.radius }));
  if (cavities.length) planCavityStock(subject, cavities, options, cavities.length);
  const planner = planSphereCuts(subject, cutters, options);
  let plan: SphereCutsPlan;
  for (;;) {
    const step = planner.next();
    if (step.done === true) { plan = step.value; break; }
    yield { completedRings: step.value.completedPairs / (20 * step.value.totalPairs) * (cavities.length ? 0.9 : 1), totalRings: 1 };
  }
  const [first, second] = plan.cuts, [axis, opposite] = [first.rim.axis, second.rim.axis];
  if (cutters.some((cut) => cut.radius > 1024 * subject.radius)) throw new RangeError("Cutter scale exceeds certification range");
  if (!axis.every((v, i) => v === -opposite[i])) throw new RangeError("Cutters must be exactly coaxial and opposed");
  const n = first.rim.count, angle = Math.PI - first.subjectAngle - second.subjectAngle;
  const rings = Math.max(1, Math.ceil(angle / options.maxAngle));
  const triangles = 2 * n * rings + plan.cutterTriangles;
  if (!Number.isSafeInteger(triangles) || triangles > options.maxTriangles) throw new RangeError("Sphere cut sampling exceeds work budget");
  const outerVertices = n * (rings + 1), innerVertices = plan.cuts.map((cut) => n * (cut.cutterRings - 1) + 1);
  const stockFaces = 2 * n * rings, comparisons = stockFaces * (outerVertices + innerVertices[0] + innerVertices[1] + 2 * n) + plan.cuts.reduce((sum, cut, i) => sum + cut.cutterTriangles * (innerVertices[i] + n), 0);
  if (!Number.isSafeInteger(comparisons) || comparisons > 2000000) throw new RangeError("Sphere cut certification exceeds work budget");
  const ticks = Math.ceil(comparisons / 512), totalRings = rings + first.cutterRings + second.cutterRings + ticks + 1;
  const progress = (completed: number): SphereCutProgress => ({ completedRings: (totalRings + 19 * completed) / (20 * totalRings) * (cavities.length ? 0.9 : 1), totalRings: 1 });
  let completedRings = 0;
  const positions: number[] = [], stockQuads: Quad[] = [], cutterQuads: Quad[][] = [[], []], cutterFans: number[][] = [[], []];
  const u = first.rim.u, v = first.rim.v, oppositeV: SphereCutVector = [-v[0], -v[1], -v[2]];
  const rims: SphereCutResult["rim"][] = [first.rim, { ...second.rim, u, v: oppositeV }];
  const append = (x: number, y: number, z: number) => { if (![x, y, z].every(Number.isFinite)) throw new RangeError("Unrepresentable sphere cut vertex"); positions.push(x, y, z); };
  const ring = (center: SphereCutVector, radial: number, ru: SphereCutVector, rv: SphereCutVector, reverse = false) => {
    for (let j = 0; j < n; j++) { const phi = 2 * Math.PI * (reverse ? -j : j) / n, c = Math.cos(phi), s = Math.sin(phi); append(center[0] + radial * (ru[0] * c + rv[0] * s), center[1] + radial * (ru[1] * c + rv[1] * s), center[2] + radial * (ru[2] * c + rv[2] * s)); }
  };
  ring(rims[0].center, rims[0].radius, u, v);
  for (let i = 1; i <= rings; i++) {
    const theta = first.subjectAngle + angle * i / rings;
    if (i === rings) ring(rims[1].center, rims[1].radius, u, oppositeV, true);
    else ring([axis[0] * subject.radius * Math.cos(theta), axis[1] * subject.radius * Math.cos(theta), axis[2] * subject.radius * Math.cos(theta)], subject.radius * Math.sin(theta), u, v);
    for (let j = 0; j < n; j++) { const next = (j + 1) % n; stockQuads.push([(i - 1) * n + j, i * n + j, (i - 1) * n + next, i * n + next]); }
    yield progress(++completedRings);
  }
  const cutterVertexIndices: number[][] = [[], []];
  for (let k = 0; k < 2; k++) {
    const cut = plan.cuts[k], a = cut.rim.axis, rv = k === 0 ? v : oppositeV, center: SphereCutVector = [cutters[k].center[0] - subject.center[0], cutters[k].center[1] - subject.center[1], cutters[k].center[2] - subject.center[2]];
    let previous = Array.from({ length: n }, (_, j) => k === 0 ? j : rings * n + (n - j) % n);
    cutterVertexIndices[k].push(...previous);
    for (let i = 1; i < cut.cutterRings; i++) {
      const theta = cut.cutterAngle + (Math.PI - cut.cutterAngle) * i / cut.cutterRings, axial = cutters[k].radius * Math.cos(theta), radial = cutters[k].radius * Math.sin(theta), start = positions.length / 3;
      ring([center[0] + a[0] * axial, center[1] + a[1] * axial, center[2] + a[2] * axial], radial, u, rv);
      const current = Array.from({ length: n }, (_, j) => start + j);
      cutterVertexIndices[k].push(...current);
      for (let j = 0; j < n; j++) { const next = (j + 1) % n; cutterQuads[k].push([previous[j], current[j], previous[next], current[next]]); }
      previous = current;
      yield progress(++completedRings);
    }
    const pole = positions.length / 3;
    append(center[0] - a[0] * cutters[k].radius, center[1] - a[1] * cutters[k].radius, center[2] - a[2] * cutters[k].radius);
    cutterVertexIndices[k].push(pole);
    for (let j = 0; j < n; j++) cutterFans[k].push(previous[j], pole, previous[(j + 1) % n]);
    yield progress(++completedRings);
  }
  const bytes = new DataView(new ArrayBuffer(4));
  const exact = (value: number): bigint => {
    bytes.setFloat32(0, value);
    const bits = bytes.getUint32(0), exponent = (bits >>> 23) & 255, mantissa = bits & 0x7fffff;
    if (exponent === 255) throw new RangeError("Sphere cut exceeds Float32 range");
    const integer = exponent === 0 ? BigInt(mantissa) : BigInt(mantissa | 0x800000) << BigInt(exponent - 1);
    return bits >>> 31 ? -integer : integer;
  };
  const points: [bigint, bigint, bigint][] = [];
  for (let i = 0; i < positions.length; i += 3) points.push([exact(positions[i]), exact(positions[i + 1]), exact(positions[i + 2])]);
  const stockCenter = points.length;
  points.push([0n, 0n, 0n]);
  const cutterCenters = cutters.map((cut) => { const index = points.length; points.push([exact(cut.center[0] - subject.center[0]), exact(cut.center[1] - subject.center[1]), exact(cut.center[2] - subject.center[2])]); return index; });
  const facePlane = (a: number, b: number, c: number) => {
    const [ax, ay, az] = points[a], [bx, by, bz] = points[b], [cx, cy, cz] = points[c];
    const x = bx - ax, y = by - ay, z = bz - az, u = cx - ax, v = cy - ay, w = cz - az;
    const nx = y * w - z * v, ny = z * u - x * w, nz = x * v - y * u;
    const offset = nx * ax + ny * ay + nz * az;
    return (index: number) => {
      const [px, py, pz] = points[index];
      return nx * px + ny * py + nz * pz - offset;
    };
  };
  const subjectIndices: number[] = [], cutterIndices: number[][] = [[], []];
  const split = ([a, b, c, d]: Quad, target: number[], inward: boolean) => {
    const faces = facePlane(a, b, c)(d) <= 0n ? [a, b, c, c, b, d] : [a, b, d, a, d, c];
    for (let i = 0; i < faces.length; i += 3) inward ? target.push(faces[i], faces[i + 2], faces[i + 1]) : target.push(faces[i], faces[i + 1], faces[i + 2]);
  };
  for (const quad of stockQuads) split(quad, subjectIndices, false);
  for (let k = 0; k < 2; k++) { for (const quad of cutterQuads[k]) split(quad, cutterIndices[k], true); for (let i = 0; i < cutterFans[k].length; i += 3) cutterIndices[k].push(cutterFans[k][i], cutterFans[k][i + 2], cutterFans[k][i + 1]); }
  let checked = 0;
  const cutterVertices = cutterVertexIndices.flat();
  for (let i = 0; i < subjectIndices.length; i += 3) {
    const sideOf = facePlane(subjectIndices[i], subjectIndices[i + 1], subjectIndices[i + 2]);
    if (sideOf(stockCenter) >= 0n) throw new RangeError("Degenerate or inverted Float32 stock face");
    const quad = stockQuads[Math.floor(i / 6)];
    for (let vertex = 0; vertex < outerVertices; vertex++) {
      if (sideOf(vertex) > 0n) throw new RangeError("Float32 stock is not convex");
      if (++checked % 512 === 0) yield progress(++completedRings);
    }
    for (const vertex of cutterVertices) {
      const side = sideOf(vertex);
      if (side > 0n || (side === 0n && !quad.includes(vertex))) throw new RangeError("Float32 cutter crosses stock");
      if (++checked % 512 === 0) yield progress(++completedRings);
    }
  }
  for (let cutter = 0; cutter < 2; cutter++) {
    const faces = cutterIndices[cutter];
    for (let i = 0; i < faces.length; i += 3) {
      const sideOf = facePlane(faces[i], faces[i + 2], faces[i + 1]);
      if (sideOf(cutterCenters[cutter]) >= 0n) throw new RangeError("Degenerate or inverted Float32 cutter face");
      for (const vertex of cutterVertexIndices[cutter]) {
        if (sideOf(vertex) > 0n) throw new RangeError("Float32 cutter is not convex");
        if (++checked % 512 === 0) yield progress(++completedRings);
      }
    }
  }
  yield progress(totalRings);
  const cavityWork = appendCutCavities(subject, cutters, cavities, options, { positions, subjectIndices, cutterIndices }, 2000000 - comparisons);
  let cavityIndices: number[][];
  for (;;) {
    const step = cavityWork.next();
    if (step.done === true) { cavityIndices = step.value; break; }
    yield { completedRings: 0.9 + 0.1 * step.value, totalRings: 1 };
  }
  return { origin: [...subject.center], positions, subjectIndices, cutterIndices, cavityIndices, rims, sampling: { maxAngle: options.maxAngle, longitudeSegments: n, subjectRings: rings, cutterRings: [first.cutterRings, second.cutterRings] } };
}

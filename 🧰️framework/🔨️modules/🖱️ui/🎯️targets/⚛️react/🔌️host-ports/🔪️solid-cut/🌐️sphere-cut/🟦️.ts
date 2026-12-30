export type SphereCutVector = readonly [number, number, number];
export type SphereCutSphere = { center: SphereCutVector; radius: number };
export type SphereCutOptions = { maxAngle: number; maxTriangles: number };
export type SphereCutProgress = { completedRings: number; totalRings: number };
export type SphereCutResult = {
  origin: SphereCutVector;
  positions: number[];
  subjectIndices: number[];
  cutterIndices: number[];
  rim: { center: SphereCutVector; axis: SphereCutVector; u: SphereCutVector; v: SphereCutVector; radius: number; count: number };
  sampling: { longitudeSegments: number; subjectRings: number; cutterRings: number; maxAngle: number };
};
export type SphereCavityResult = {
  origin: SphereCutVector;
  positions: number[];
  subjectIndices: number[];
  cutterIndices: number[];
  sampling: { longitudeSegments: number; latitudeSegments: number; maxAngle: number; clearance: number };
};

const cross = (a: SphereCutVector, b: SphereCutVector): SphereCutVector => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

/** 🌐 Tessellates a strictly transverse sphere difference in subject-local coordinates. Angular spacing is bounded; projected error depends on the camera. */
export function* generateSphereCut(subject: SphereCutSphere, cutter: SphereCutSphere, options: SphereCutOptions): Generator<SphereCutProgress, SphereCutResult, void> {
  const { maxAngle, maxTriangles } = options;
  if (![...subject.center, ...cutter.center, subject.radius, cutter.radius, maxAngle, maxTriangles].every(Number.isFinite) || subject.radius <= 0 || cutter.radius <= 0 || maxAngle <= 0 || maxAngle > Math.PI / 2 || !Number.isSafeInteger(maxTriangles) || maxTriangles <= 0) throw new RangeError("Invalid sphere cut input or budget");
  const delta: SphereCutVector = [cutter.center[0] - subject.center[0], cutter.center[1] - subject.center[1], cutter.center[2] - subject.center[2]];
  const distance = Math.hypot(...delta);
  const scale = Math.max(subject.radius, cutter.radius, distance);
  if (!Number.isFinite(scale) || !Number.isFinite(distance) || distance === 0) throw new RangeError("Unrepresentable sphere separation");
  const r = subject.radius / scale, t = cutter.radius / scale, d = distance / scale;
  const margin = 64 * Number.EPSILON;
  if (!(d > Math.abs(r - t) + margin && d < r + t - margin)) throw new RangeError("Spheres must intersect strictly and transversely");
  const a = (d + ((r - t) * (r + t)) / d) / 2;
  const h = Math.sqrt((r - a) * (r + a));
  const rimRadius = h * scale;
  if (!Number.isFinite(rimRadius) || rimRadius <= 0) throw new RangeError("Unrepresentable intersection circle");
  const axis: SphereCutVector = [delta[0] / distance, delta[1] / distance, delta[2] / distance];
  const helper: SphereCutVector = Math.abs(axis[0]) < 0.8 ? [1, 0, 0] : [0, 1, 0];
  const raw = cross(axis, helper), length = Math.hypot(...raw);
  const u: SphereCutVector = [raw[0] / length, raw[1] / length, raw[2] / length];
  const v = cross(axis, u);
  const subjectAngle = Math.atan2(h, a), cutterAngle = Math.atan2(h, a - d);
  const longitudeSegments = Math.max(4, Math.ceil(2 * Math.PI / maxAngle));
  const subjectRings = Math.max(1, Math.ceil((Math.PI - subjectAngle) / maxAngle));
  const cutterRings = Math.max(1, Math.ceil((Math.PI - cutterAngle) / maxAngle));
  const triangleCount = longitudeSegments * (2 * (subjectRings + cutterRings) - 2);
  if (!Number.isSafeInteger(triangleCount) || triangleCount > maxTriangles || longitudeSegments > 4096) throw new RangeError("Sphere cut sampling exceeds work budget");
  const positions: number[] = [], subjectIndices: number[] = [], cutterIndices: number[] = [];
  const rimCenter: SphereCutVector = [axis[0] * a * scale, axis[1] * a * scale, axis[2] * a * scale];
  const append = (x: number, y: number, z: number) => { if (![x, y, z].every(Number.isFinite)) throw new RangeError("Unrepresentable sphere cut vertex"); positions.push(x, y, z); };
  for (let j = 0; j < longitudeSegments; j++) {
    const phi = 2 * Math.PI * j / longitudeSegments, c = Math.cos(phi), s = Math.sin(phi);
    append(rimCenter[0] + rimRadius * (u[0] * c + v[0] * s), rimCenter[1] + rimRadius * (u[1] * c + v[1] * s), rimCenter[2] + rimRadius * (u[2] * c + v[2] * s));
  }
  let completedRings = 0;
  const totalRings = subjectRings + cutterRings;
  function* patch(center: SphereCutVector, radius: number, angle: number, rings: number, indices: number[], inward: boolean): Generator<SphereCutProgress, void, void> {
    let previous = 0;
    const triangle = (a: number, b: number, c: number) => { if (inward) indices.push(a, c, b); else indices.push(a, b, c); };
    for (let i = 1; i < rings; i++) {
      const theta = angle + (Math.PI - angle) * i / rings, axial = radius * Math.cos(theta), radial = radius * Math.sin(theta), start = positions.length / 3;
      for (let j = 0; j < longitudeSegments; j++) {
        const phi = 2 * Math.PI * j / longitudeSegments, c = Math.cos(phi), s = Math.sin(phi);
        append(center[0] + axis[0] * axial + radial * (u[0] * c + v[0] * s), center[1] + axis[1] * axial + radial * (u[1] * c + v[1] * s), center[2] + axis[2] * axial + radial * (u[2] * c + v[2] * s));
      }
      for (let j = 0; j < longitudeSegments; j++) {
        const next = (j + 1) % longitudeSegments;
        triangle(previous + j, start + j, previous + next);
        triangle(previous + next, start + j, start + next);
      }
      previous = start;
      yield { completedRings: ++completedRings, totalRings };
    }
    const pole = positions.length / 3;
    append(center[0] - axis[0] * radius, center[1] - axis[1] * radius, center[2] - axis[2] * radius);
    for (let j = 0; j < longitudeSegments; j++) triangle(previous + j, pole, previous + (j + 1) % longitudeSegments);
    yield { completedRings: ++completedRings, totalRings };
  }
  yield* patch([0, 0, 0], subject.radius, subjectAngle, subjectRings, subjectIndices, false);
  yield* patch(delta, cutter.radius, cutterAngle, cutterRings, cutterIndices, true);
  return { origin: [...subject.center], positions, subjectIndices, cutterIndices, rim: { center: rimCenter, axis, u, v, radius: rimRadius, count: longitudeSegments }, sampling: { longitudeSegments, subjectRings, cutterRings, maxAngle } };
}

/** 🫧 Tessellates a strictly enclosed spherical cavity with conservative shell clearance. */
export function* generateSphereCavity(subject: SphereCutSphere, cutter: SphereCutSphere, options: SphereCutOptions): Generator<SphereCutProgress, SphereCavityResult, void> {
  const { maxAngle, maxTriangles } = options;
  if (![...subject.center, ...cutter.center, subject.radius, cutter.radius, maxAngle, maxTriangles].every(Number.isFinite) || subject.radius <= 0 || cutter.radius <= 0 || maxAngle <= 0 || maxAngle > Math.PI / 2 || !Number.isSafeInteger(maxTriangles) || maxTriangles <= 0) throw new RangeError("Invalid sphere cavity input or budget");
  const delta: SphereCutVector = [cutter.center[0] - subject.center[0], cutter.center[1] - subject.center[1], cutter.center[2] - subject.center[2]];
  const distance = Math.hypot(...delta), scale = Math.max(subject.radius, cutter.radius, distance);
  if (!Number.isFinite(scale) || !Number.isFinite(distance)) throw new RangeError("Unrepresentable sphere separation");
  const r = subject.radius / scale, t = cutter.radius / scale, d = distance / scale, gap = r - d - t;
  if (!(gap > 64 * Number.EPSILON)) throw new RangeError("Cutter must be strictly inside subject");
  const angle = Math.min(maxAngle, Math.asin(Math.sqrt(gap / (2 * r))) / 2);
  const longitudeSegments = Math.max(4, Math.ceil(2 * Math.PI / angle));
  const latitudeSegments = Math.max(2, Math.ceil(Math.PI / angle));
  const triangleCount = 4 * longitudeSegments * (latitudeSegments - 1);
  if (!Number.isSafeInteger(triangleCount) || triangleCount > maxTriangles || longitudeSegments > 4096) throw new RangeError("Sphere cavity sampling exceeds work budget");
  const clearance = (r * Math.cos(2 * angle) - d - t) * scale;
  if (!(clearance > 0) || !Number.isFinite(clearance)) throw new RangeError("Unrepresentable sphere cavity clearance");
  const positions: number[] = [], subjectIndices: number[] = [], cutterIndices: number[] = [];
  const append = (x: number, y: number, z: number) => { if (![x, y, z].every(Number.isFinite)) throw new RangeError("Unrepresentable sphere cavity vertex"); positions.push(x, y, z); };
  let completedRings = 0;
  const totalRings = 2 * latitudeSegments;
  function* shell(center: SphereCutVector, radius: number, indices: number[], inward: boolean): Generator<SphereCutProgress, void, void> {
    const triangle = (a: number, b: number, c: number) => { if (inward) indices.push(a, c, b); else indices.push(a, b, c); };
    const north = positions.length / 3;
    append(center[0], center[1], center[2] + radius);
    let previous = -1;
    for (let i = 1; i < latitudeSegments; i++) {
      const theta = Math.PI * i / latitudeSegments, axial = radius * Math.cos(theta), radial = radius * Math.sin(theta), start = positions.length / 3;
      for (let j = 0; j < longitudeSegments; j++) {
        const phi = 2 * Math.PI * j / longitudeSegments;
        append(center[0] + radial * Math.cos(phi), center[1] + radial * Math.sin(phi), center[2] + axial);
      }
      for (let j = 0; j < longitudeSegments; j++) {
        const next = (j + 1) % longitudeSegments;
        if (previous < 0) triangle(north, start + j, start + next);
        else { triangle(previous + j, start + j, previous + next); triangle(previous + next, start + j, start + next); }
      }
      previous = start;
      yield { completedRings: ++completedRings, totalRings };
    }
    const south = positions.length / 3;
    append(center[0], center[1], center[2] - radius);
    for (let j = 0; j < longitudeSegments; j++) triangle(previous + j, south, previous + (j + 1) % longitudeSegments);
    yield { completedRings: ++completedRings, totalRings };
  }
  yield* shell([0, 0, 0], subject.radius, subjectIndices, false);
  yield* shell(delta, cutter.radius, cutterIndices, true);
  return { origin: [...subject.center], positions, subjectIndices, cutterIndices, sampling: { longitudeSegments, latitudeSegments, maxAngle: angle, clearance } };
}

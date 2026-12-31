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

export type SphereCavitiesResult = Omit<SphereCavityResult, "cutterIndices"> & { cutterIndices: number[][]; cavityRim?: SphereCutResult["rim"] };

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

export function planCavityStock(subject: SphereCutSphere, cutters: readonly SphereCutSphere[], options: SphereCutOptions, shells: number) {
  const { maxAngle, maxTriangles } = options;
  if (!cutters.length || ![...subject.center, subject.radius, maxAngle, maxTriangles].every(Number.isFinite) || subject.radius <= 0 || maxAngle <= 0 || maxAngle > Math.PI / 2 || !Number.isSafeInteger(maxTriangles) || maxTriangles <= 0) throw new RangeError("Invalid sphere cavity input or budget");
  if (cutters.length > 362 || 8 * shells > maxTriangles) throw new RangeError("Sphere cavity sampling exceeds work budget");
  let angle = maxAngle, minimumGap = Infinity;
  const deltas: SphereCutVector[] = [];
  for (const cutter of cutters) {
    if (![...cutter.center, cutter.radius].every(Number.isFinite) || cutter.radius <= 0) throw new RangeError("Invalid sphere cavity input or budget");
    const delta: SphereCutVector = [cutter.center[0] - subject.center[0], cutter.center[1] - subject.center[1], cutter.center[2] - subject.center[2]];
    const distance = Math.hypot(...delta), scale = Math.max(subject.radius, cutter.radius, distance);
    if (!Number.isFinite(scale) || !Number.isFinite(distance)) throw new RangeError("Unrepresentable sphere separation");
    const r = subject.radius / scale, t = cutter.radius / scale, d = distance / scale, gap = r - d - t;
    if (!(gap > 64 * Number.EPSILON)) throw new RangeError("Cutter must be strictly inside subject");
    angle = Math.min(angle, Math.asin(Math.sqrt(gap / (2 * r))) / 2);
    deltas.push(delta); minimumGap = Math.min(minimumGap, gap * scale);
  }
  const longitudeSegments = Math.max(4, Math.ceil(2 * Math.PI / angle));
  const latitudeSegments = Math.max(2, Math.ceil(Math.PI / angle));
  const triangleCount = 2 * shells * longitudeSegments * (latitudeSegments - 1);
  if (!Number.isSafeInteger(triangleCount) || triangleCount > maxTriangles || longitudeSegments > 4096) throw new RangeError("Sphere cavity sampling exceeds work budget");
  const roundingMargin = 2 * Math.sqrt(3) * (subject.radius * 2 ** -23 + 2 ** -149);
  if (subject.radius + roundingMargin > 3.4028234663852886e38) throw new RangeError("Sphere cavity exceeds Float32 range");
  const minimumFeature = Math.sin(Math.PI / latitudeSegments) * Math.sin(Math.PI / longitudeSegments);
  if (cutters.some((cutter) => cutter.radius * minimumFeature <= 2 * roundingMargin)) throw new RangeError("Sphere cavity features exceed Float32 precision");
  const clearance = minimumGap - subject.radius * (1 - Math.cos(2 * angle));
  if (!(clearance > roundingMargin) || !Number.isFinite(clearance)) throw new RangeError("Unrepresentable sphere cavity clearance");
  return { deltas, angle, longitudeSegments, latitudeSegments, roundingMargin, clearance };
}

export function* sampleCavityShell(center: SphereCutVector, radius: number, longitudeSegments: number, latitudeSegments: number, positions: number[], indices: number[], inward: boolean): Generator<void, void, void> {
  const append = (x: number, y: number, z: number) => { if (![x, y, z].every(Number.isFinite)) throw new RangeError("Unrepresentable sphere cavity vertex"); positions.push(x, y, z); };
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
    yield;
  }
  const south = positions.length / 3;
  append(center[0], center[1], center[2] - radius);
  for (let j = 0; j < longitudeSegments; j++) triangle(previous + j, south, previous + (j + 1) % longitudeSegments);
  yield;
}

/** 🌕 Samples an enclosing stock shell with a certified clearance from every supplied ball. */
export function* generateSphereCavityStock(subject: SphereCutSphere, cutters: readonly SphereCutSphere[], options: SphereCutOptions): Generator<SphereCutProgress, Omit<SphereCavityResult, "cutterIndices">, void> {
  subject = { center: [...subject.center], radius: subject.radius };
  const { angle, longitudeSegments, latitudeSegments, clearance } = planCavityStock(subject, cutters, options, 1);
  const positions: number[] = [], subjectIndices: number[] = [];
  let completedRings = 0;
  for (const _ of sampleCavityShell([0, 0, 0], subject.radius, longitudeSegments, latitudeSegments, positions, subjectIndices, false)) {
    yield { completedRings: ++completedRings, totalRings: latitudeSegments };
  }
  return { origin: [...subject.center], positions, subjectIndices, sampling: { longitudeSegments, latitudeSegments, maxAngle: angle, clearance } };
}

export function* checkCavityPairs(cutters: readonly SphereCutSphere[], deltas: readonly SphereCutVector[], roundingMargin: number): Generator<void, void, void> {
  let checkedPairs = 0;
  for (let i = 0; i < cutters.length; i++) for (let j = 0; j < i; j++) {
    const distance = Math.hypot(deltas[i][0] - deltas[j][0], deltas[i][1] - deltas[j][1], deltas[i][2] - deltas[j][2]);
    const scale = Math.max(distance, cutters[i].radius, cutters[j].radius);
    if (!Number.isFinite(distance) || !((distance / scale - cutters[i].radius / scale - cutters[j].radius / scale) * scale > Math.max(64 * Number.EPSILON * scale, roundingMargin))) throw new RangeError("Cutters must be strictly disjoint");
    if (++checkedPairs % 128 === 0) yield;
  }
}

/** 🫧 Tessellates strictly enclosed, pairwise disjoint spherical cavities. */
export function* generateSphereCavities(subject: SphereCutSphere, cutters: readonly SphereCutSphere[], options: SphereCutOptions): Generator<SphereCutProgress, SphereCavitiesResult, void> {
  const { deltas, angle, longitudeSegments, latitudeSegments, roundingMargin, clearance } = planCavityStock(subject, cutters, options, cutters.length + 1);
  const totalRings = (cutters.length + 1) * latitudeSegments;
  for (const _ of checkCavityPairs(cutters, deltas, roundingMargin)) yield { completedRings: 0, totalRings };
  const positions: number[] = [], subjectIndices: number[] = [], cutterIndices: number[][] = cutters.map(() => []);
  let completedRings = 0;
  for (const _ of sampleCavityShell([0, 0, 0], subject.radius, longitudeSegments, latitudeSegments, positions, subjectIndices, false)) yield { completedRings: ++completedRings, totalRings };
  for (let i = 0; i < cutters.length; i++) {
    for (const _ of sampleCavityShell(deltas[i], cutters[i].radius, longitudeSegments, latitudeSegments, positions, cutterIndices[i], true)) yield { completedRings: ++completedRings, totalRings };
  }
  return { origin: [...subject.center], positions, subjectIndices, cutterIndices, sampling: { longitudeSegments, latitudeSegments, maxAngle: angle, clearance } };
}

/** 🪺 Tessellates a strictly enclosed spherical cavity with conservative shell clearance. */
export function* generateSphereCavity(subject: SphereCutSphere, cutter: SphereCutSphere, options: SphereCutOptions): Generator<SphereCutProgress, SphereCavityResult, void> {
  const result = yield* generateSphereCavities(subject, [cutter], options);
  return { ...result, cutterIndices: result.cutterIndices[0] };
}

export type SphereCutWithCavitiesResult = SphereCutResult & { cavityIndices: number[][] };

/** 🪨 Tessellates a transverse spherical cut with separate enclosed spherical cavities. */
export function* generateSphereCutWithCavities(subject: SphereCutSphere, cutter: SphereCutSphere, cavities: readonly SphereCutSphere[], options: SphereCutOptions): Generator<SphereCutProgress, SphereCutWithCavitiesResult, void> {
  if (!cavities.length) return { ...(yield* generateSphereCut(subject, cutter, options)), cavityIndices: [] };
  const { maxAngle, maxTriangles } = options;
  if (cavities.length > 362 || ![...subject.center, ...cutter.center, subject.radius, cutter.radius, maxAngle, maxTriangles].every(Number.isFinite) || subject.radius <= 0 || cutter.radius <= 0 || maxAngle <= 0 || maxAngle > Math.PI / 2 || !Number.isSafeInteger(maxTriangles) || maxTriangles <= 0) throw new RangeError("Invalid mixed sphere cut input or budget");
  subject = { center: [...subject.center], radius: subject.radius };
  cutter = { center: [...cutter.center], radius: cutter.radius };
  cavities = cavities.map<SphereCutSphere>((cavity) => ({ center: [...cavity.center], radius: cavity.radius }));
  const delta: SphereCutVector = [cutter.center[0] - subject.center[0], cutter.center[1] - subject.center[1], cutter.center[2] - subject.center[2]];
  const distance = Math.hypot(...delta), scale = Math.max(subject.radius, cutter.radius, distance);
  if (!Number.isFinite(distance) || distance === 0 || !Number.isFinite(scale)) throw new RangeError("Unrepresentable sphere separation");
  const r = subject.radius / scale, t = cutter.radius / scale, d = distance / scale;
  if (!(d > Math.abs(r - t) + 64 * Number.EPSILON && d < r + t - 64 * Number.EPSILON)) throw new RangeError("Spheres must intersect strictly and transversely");
  const a = (d + ((r - t) * (r + t)) / d) / 2, h = Math.sqrt((r - a) * (r + a));
  const axis: SphereCutVector = [delta[0] / distance, delta[1] / distance, delta[2] / distance];
  const { deltas, angle, longitudeSegments, latitudeSegments, roundingMargin } = planCavityStock(subject, cavities, options, cavities.length);
  for (const [index, cavity] of cavities.entries()) {
    const local = deltas[index];
    const axial = axis[0] * (local[0] / scale) + axis[1] * (local[1] / scale) + axis[2] * (local[2] / scale);
    if (!((a - axial - cavity.radius / scale) * scale > roundingMargin)) throw new RangeError("Cavity must lie behind the radical plane");
    const separation = Math.hypot(local[0] - delta[0], local[1] - delta[1], local[2] - delta[2]);
    const pairScale = Math.max(separation, cavity.radius, cutter.radius);
    if (!Number.isFinite(separation) || !((separation / pairScale - cavity.radius / pairScale - cutter.radius / pairScale) * pairScale > Math.max(64 * Number.EPSILON * pairScale, roundingMargin))) throw new RangeError("Cavity must be disjoint from transverse cutter");
  }
  const subjectRings = Math.max(1, Math.ceil((Math.PI - Math.atan2(h, a)) / angle));
  const cutterRings = Math.max(1, Math.ceil((Math.PI - Math.atan2(h, a - d)) / angle));
  const cutTriangles = longitudeSegments * (2 * (subjectRings + cutterRings) - 2);
  const cavityTriangles = 2 * cavities.length * longitudeSegments * (latitudeSegments - 1);
  if (longitudeSegments > 4096 || !Number.isSafeInteger(cutTriangles + cavityTriangles) || cutTriangles + cavityTriangles > maxTriangles) throw new RangeError("Mixed sphere cut sampling exceeds work budget");
  const subjectSpan = Math.PI - Math.atan2(h, a), cutterSpan = Math.PI - Math.atan2(h, a - d);
  const cutFeature = Math.min(h * scale, subject.radius * Math.sin(subjectSpan / subjectRings), cutter.radius * Math.sin(cutterSpan / cutterRings)) * Math.sin(Math.PI / longitudeSegments);
  if (!(cutFeature > 2 * roundingMargin)) throw new RangeError("Sphere cut features exceed Float32 precision");
  const cutRings = subjectRings + cutterRings;
  const totalRings = cavities.length * latitudeSegments + cutRings + 1;
  for (const _ of checkCavityPairs(cavities, deltas, roundingMargin)) yield { completedRings: 0, totalRings };
  const cut = generateSphereCut(subject, cutter, { maxAngle: angle, maxTriangles });
  let step = cut.next();
  while (step.done !== true) {
    yield { completedRings: step.value.completedRings, totalRings };
    step = cut.next();
  }
  const mesh = step.value;
  const cavityIndices: number[][] = [];
  let completedRings = cutRings;
  for (const [index, cavity] of cavities.entries()) {
    const indices: number[] = [];
    for (const _ of sampleCavityShell(deltas[index], cavity.radius, longitudeSegments, latitudeSegments, mesh.positions, indices, true)) {
      yield { completedRings: ++completedRings, totalRings };
    }
    cavityIndices.push(indices);
  }
  yield { completedRings: totalRings, totalRings };
  return { ...mesh, cavityIndices };
}

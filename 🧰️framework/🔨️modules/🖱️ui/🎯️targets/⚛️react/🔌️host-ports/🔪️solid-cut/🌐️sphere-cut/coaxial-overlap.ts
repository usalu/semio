import { generateSphereCut, type SphereCutOptions, type SphereCutResult, type SphereCutSphere, type SphereCutVector } from "./🟦️.ts";
import { generateSphereUnionBoundary } from "./sphere-union.ts";

export type CoaxialOverlapOptions = SphereCutOptions & { maxChecks: number };
export type CoaxialOverlapProgress = { phase: "stock" | "union-patches" | "union-certification" | "belt" | "certification"; completed: number; total: number };
export type CoaxialOverlapResult = { origin: SphereCutVector; positions: number[]; subjectIndices: number[]; cutterIndices: [number[], number[]]; rims: [SphereCutResult["rim"], SphereCutResult["rim"]]; sampling: { maxAngle: number; maxEdgeAngle: number; longitudeSegments: number } };
type ExactPoint = [bigint, bigint, bigint];

/** 🪨 Certifies a coaxial stock cut with one enclosed overlapping spherical cutter. */
export function* generateCoaxialOverlappingCut(subject: SphereCutSphere, crossing: SphereCutSphere, enclosed: SphereCutSphere, options: CoaxialOverlapOptions): Generator<CoaxialOverlapProgress, CoaxialOverlapResult, void> {
  subject = { center: [...subject.center], radius: subject.radius }; crossing = { center: [...crossing.center], radius: crossing.radius }; enclosed = { center: [...enclosed.center], radius: enclosed.radius }; options = { ...options };
  const { maxAngle, maxTriangles, maxChecks } = options;
  if (![...subject.center, ...crossing.center, ...enclosed.center, subject.radius, crossing.radius, enclosed.radius, maxAngle, maxTriangles, maxChecks].every(Number.isFinite) || subject.radius <= 0 || crossing.radius <= 0 || enclosed.radius <= 0 || maxAngle <= 0 || maxAngle > Math.PI / 2 || !Number.isSafeInteger(maxTriangles) || maxTriangles <= 0 || !Number.isSafeInteger(maxChecks) || maxChecks < 1 || maxChecks > 2000000) throw new RangeError("Invalid coaxial overlap input or budget");
  const crossingDelta: SphereCutVector = [crossing.center[0] - subject.center[0], crossing.center[1] - subject.center[1], crossing.center[2] - subject.center[2]], enclosedDelta: SphereCutVector = [enclosed.center[0] - subject.center[0], enclosed.center[1] - subject.center[1], enclosed.center[2] - subject.center[2]];
  const axes = crossingDelta.map((v, i) => v !== 0 ? i : -1).filter((i) => i >= 0);
  const cardinal = axes.length === 1 && enclosedDelta.every((v, i) => i === axes[0] || v === 0), axisIndex = cardinal ? axes[0] : 0, sign = Math.sign(crossingDelta[axisIndex]);
  const distance = Math.hypot(...enclosedDelta), scale = Math.max(subject.radius, enclosed.radius, distance), margin = 2 * Math.sqrt(3) * (subject.radius * 2 ** -23 + 2 ** -149);
  if (!Number.isFinite(distance) || !((subject.radius / scale - distance / scale - enclosed.radius / scale) * scale > Math.max(64 * Number.EPSILON * scale, margin))) throw new RangeError("Overlapping cutter must be strictly enclosed");
  let longitude = Math.max(4, Math.ceil(2 * Math.PI / maxAngle)); if (longitude % 2) longitude++;
  if (!Number.isSafeInteger(longitude) || longitude > 128) throw new RangeError("Coaxial overlap sampling exceeds work budget");
  const angle = Math.min(maxAngle, 2 * Math.PI / (longitude - 0.125));
  const stockGen = generateSphereCut(subject, crossing, { maxAngle: angle, maxTriangles: Math.min(maxTriangles, 30000) });
  let stockStep = stockGen.next();
  while (stockStep.done !== true) { yield { phase: "stock", completed: stockStep.value.completedRings, total: stockStep.value.totalRings }; stockStep = stockGen.next(); }
  const stock = stockStep.value;
  if (stock.sampling.longitudeSegments !== longitude) throw new RangeError("Inconsistent stock rim sampling");
  const unionGen = generateSphereUnionBoundary(crossing, enclosed, { maxAngle: angle, maxTriangles: Math.min(maxTriangles, 30000), maxChecks }, subject.center);
  let unionStep = unionGen.next(), checks = 0;
  while (unionStep.done !== true) { if (unionStep.value.phase === "certification") checks = unionStep.value.completed; yield { phase: unionStep.value.phase === "patches" ? "union-patches" : "union-certification", completed: unionStep.value.completed, total: unionStep.value.total }; unionStep = unionGen.next(); }
  const union = unionStep.value, axis = stock.rim.axis;
  const axisError = Math.hypot(...axis.map((v, i) => v + union.rim.axis[i])), uError = Math.hypot(...stock.rim.u.map((v, i) => v + union.rim.u[i])), vError = Math.hypot(...stock.rim.v.map((v, i) => v - union.rim.v[i]));
  if (union.rim.count !== longitude || axisError > 256 * Number.EPSILON || uError > 256 * Number.EPSILON || vError > 256 * Number.EPSILON) throw new RangeError("Sphere centers must be coaxial and the enclosed cutter must face stock");
  const axial = (p: SphereCutVector) => p[0] * axis[0] + p[1] * axis[1] + p[2] * axis[2];
  const a = crossingDelta, stockAxial = axial([stock.rim.center[0] - a[0], stock.rim.center[1] - a[1], stock.rim.center[2] - a[2]]), unionAxial = axial([union.rim.center[0] - a[0], union.rim.center[1] - a[1], union.rim.center[2] - a[2]]);
  const firstAngle = Math.atan2(stock.rim.radius, stockAxial), secondAngle = Math.atan2(union.rim.radius, unionAxial), span = secondAngle - firstAngle;
  if (!(span > 128 * Number.EPSILON)) throw new RangeError("Overlapping cutter rims are not strictly separated");
  const beltRings = Math.max(1, Math.ceil(span / angle)), triangles = (stock.subjectIndices.length + union.sphereIndices[1].length) / 3 + 2 * longitude * beltRings;
  if (!Number.isSafeInteger(triangles) || triangles > maxTriangles) throw new RangeError("Coaxial overlap output exceeds triangle budget");
  const positions: number[] = [], occupied = new Set<string>();
  const append = (p: number[]) => { const q = p.map(Math.fround), key = q.join(":"); if (!q.every(Number.isFinite) || occupied.has(key) || positions.length / 3 >= 1536) throw new RangeError("Collapsed or excessive Float32 overlap vertices"); occupied.add(key); const id = positions.length / 3; positions.push(...q); return id; };
  for (let j = 0; j < longitude; j++) append(stock.positions.slice(3 * j, 3 * j + 3));
  const stockRemap = new Map<number, number>();
  for (let j = 0; j < longitude; j++) stockRemap.set(j, j);
  const subjectIndices: number[] = [], stockVertices = Array.from({ length: longitude }, (_, i) => i);
  for (const old of stock.subjectIndices) { let id = stockRemap.get(old); if (id === undefined) { id = append(stock.positions.slice(3 * old, 3 * old + 3)); stockRemap.set(old, id); stockVertices.push(id); } subjectIndices.push(id); }
  const unionRemap = new Map<number, number>(), unionRim: number[] = [];
  for (let j = 0; j < longitude; j++) { const id = append(union.positions.slice(3 * j, 3 * j + 3)); unionRemap.set(j, id); unionRim.push(id); }
  const enclosedIndices: number[] = [], enclosedVertices = [...unionRim];
  for (let i = 0; i < union.sphereIndices[1].length; i += 3) {
    const face: number[] = [];
    for (const old of union.sphereIndices[1].slice(i, i + 3)) { let id = unionRemap.get(old); if (id === undefined) { id = append(union.positions.slice(3 * old, 3 * old + 3)); unionRemap.set(old, id); enclosedVertices.push(id); } face.push(id); }
    enclosedIndices.push(face[0], face[2], face[1]);
  }
  let previous = Array.from({ length: longitude }, (_, j) => j);
  const beltVertices = [...previous, ...unionRim], beltIndices: number[] = [];
  for (let i = 1; i <= beltRings; i++) {
    let current: number[];
    if (i === beltRings) current = Array.from({ length: longitude }, (_, j) => unionRim[(longitude / 2 - j + longitude) % longitude]);
    else {
      current = []; const theta = firstAngle + span * i / beltRings, axialPart = crossing.radius * Math.cos(theta), radial = crossing.radius * Math.sin(theta);
      for (let j = 0; j < longitude; j++) { const phi = 2 * Math.PI * j / longitude, c = Math.cos(phi), s = Math.sin(phi); current.push(append([a[0] + axis[0] * axialPart + radial * (stock.rim.u[0] * c + stock.rim.v[0] * s), a[1] + axis[1] * axialPart + radial * (stock.rim.u[1] * c + stock.rim.v[1] * s), a[2] + axis[2] * axialPart + radial * (stock.rim.u[2] * c + stock.rim.v[2] * s)])); }
      beltVertices.push(...current);
    }
    for (let j = 0; j < longitude; j++) { const next = (j + 1) % longitude; beltIndices.push(previous[j], previous[next], current[j], previous[next], current[next], current[j]); }
    previous = current; yield { phase: "belt", completed: i, total: beltRings };
  }
  if (cardinal) {
    const zStock = sign * positions[axisIndex], zUnion = sign * positions[3 * unionRim[0] + axisIndex], stockRim = new Set(Array.from({ length: longitude }, (_, i) => i)), innerRim = new Set(unionRim);
    if (!(zStock > zUnion)) throw new RangeError("Rounded overlap rims are not separated");
    for (const id of stockVertices) { const z = sign * positions[3 * id + axisIndex]; if (stockRim.has(id) ? z !== zStock : !(z < zStock)) throw new RangeError("Float32 stock patch crosses its rim plane"); }
    for (const id of enclosedVertices) { const z = sign * positions[3 * id + axisIndex]; if (innerRim.has(id) ? z !== zUnion : !(z < zUnion)) throw new RangeError("Float32 enclosed patch crosses its rim plane"); }
    for (const id of beltVertices) { const z = sign * positions[3 * id + axisIndex]; if (stockRim.has(id) ? z !== zStock : innerRim.has(id) ? z !== zUnion : !(z > zUnion && z < zStock)) throw new RangeError("Float32 belt crosses its rim planes"); }
  }
  const view = new DataView(new ArrayBuffer(4));
  const exact = (value: number): bigint => { view.setFloat32(0, value); const bits = view.getUint32(0), exponent = (bits >>> 23) & 255, mantissa = bits & 0x7fffff; if (exponent === 255) throw new RangeError("Unrepresentable Float32 coordinate"); const integer = exponent === 0 ? BigInt(mantissa) : BigInt(mantissa | 0x800000) << BigInt(exponent - 1); return bits >>> 31 ? -integer : integer; };
  const points: ExactPoint[] = [];
  for (let i = 0; i < positions.length; i += 3) points.push([exact(positions[i]), exact(positions[i + 1]), exact(positions[i + 2])]);
  const stockCenter = points.length; points.push([0n, 0n, 0n]);
  const crossingCenter = points.length; points.push([exact(a[0]), exact(a[1]), exact(a[2])]);
  let lastYield = checks;
  const charge = () => { if (++checks > maxChecks) throw new RangeError("Coaxial overlap certification exceeds work budget"); };
  const orient = (a: number, b: number, c: number, p: number): bigint => { charge(); const A = points[a], B = points[b], C = points[c], P = points[p], x = B[0] - A[0], y = B[1] - A[1], z = B[2] - A[2], X = C[0] - A[0], Y = C[1] - A[1], Z = C[2] - A[2]; return (y * Z - z * Y) * (P[0] - A[0]) + (z * X - x * Z) * (P[1] - A[1]) + (x * Y - y * X) * (P[2] - A[2]); };
  for (let i = 0; i < (stock.sampling.subjectRings - 1) * longitude * 6; i += 6) { const a = subjectIndices[i], b = subjectIndices[i + 1], c = subjectIndices[i + 2], d = subjectIndices[i + 5]; if (orient(a, b, c, d) > 0n) subjectIndices.splice(i, 6, a, b, d, a, d, c); if (checks - lastYield >= 256) { lastYield = checks; yield { phase: "certification", completed: checks, total: maxChecks }; } }
  for (let i = 0; i < beltIndices.length; i += 6) { const a = beltIndices[i], c = beltIndices[i + 1], b = beltIndices[i + 2], d = beltIndices[i + 4]; if (orient(a, b, c, d) > 0n) beltIndices.splice(i, 6, a, d, b, a, c, d); if (checks - lastYield >= 256) { lastYield = checks; yield { phase: "certification", completed: checks, total: maxChecks }; } }
  const edges = new Map<string, { count: number; direction: number }>();
  for (const indices of [subjectIndices, beltIndices, enclosedIndices]) for (let i = 0; i < indices.length; i += 3) for (let j = 0; j < 3; j++) { const a = indices[i + j], b = indices[i + (j + 1) % 3], key = `${Math.min(a, b)}:${Math.max(a, b)}`, e = edges.get(key) ?? { count: 0, direction: 0 }; e.count++; e.direction += a < b ? 1 : -1; edges.set(key, e); }
  if ([...edges.values()].some((e) => e.count !== 2 || e.direction !== 0)) throw new RangeError("Coaxial overlap mesh is not watertight and oriented");
  for (let i = 0; i < subjectIndices.length; i += 3) {
    const a = subjectIndices[i], b = subjectIndices[i + 1], c = subjectIndices[i + 2];
    if (orient(a, b, c, stockCenter) >= 0n) throw new RangeError("Degenerate or inverted Float32 stock face");
    const end = (stock.sampling.subjectRings - 1) * longitude * 6, allowed = i < end ? subjectIndices.slice(Math.floor(i / 6) * 6, Math.floor(i / 6) * 6 + 6) : [a, b, c];
    for (const p of stockVertices) { const side = orient(a, b, c, p); if (side > 0n || side === 0n && !allowed.includes(p)) throw new RangeError("Float32 stock patch is not strictly convex"); if (checks - lastYield >= 256) { lastYield = checks; yield { phase: "certification", completed: checks, total: maxChecks }; } }
    for (const p of beltVertices) { const side = orient(a, b, c, p); if (side > 0n || side === 0n && !allowed.includes(p)) throw new RangeError("Float32 crossing cutter crosses stock"); if (checks - lastYield >= 256) { lastYield = checks; yield { phase: "certification", completed: checks, total: maxChecks }; } }
    for (const p of enclosedVertices) { if (orient(a, b, c, p) >= 0n) throw new RangeError("Float32 enclosed cutter crosses stock"); if (checks - lastYield >= 256) { lastYield = checks; yield { phase: "certification", completed: checks, total: maxChecks }; } }
  }
  for (let i = 0; i < beltIndices.length; i += 3) {
    const a = beltIndices[i], b = beltIndices[i + 2], c = beltIndices[i + 1], allowed = beltIndices.slice(Math.floor(i / 6) * 6, Math.floor(i / 6) * 6 + 6);
    if (orient(a, b, c, crossingCenter) >= 0n) throw new RangeError("Degenerate or inverted Float32 belt face");
    for (const p of beltVertices) { const side = orient(a, b, c, p); if (side > 0n || side === 0n && !allowed.includes(p)) throw new RangeError("Float32 belt is not strictly convex"); if (checks - lastYield >= 256) { lastYield = checks; yield { phase: "certification", completed: checks, total: maxChecks }; } }
  }
  let maxEdgeAngle = 0;
  const sources = [subject, crossing, enclosed], groups = [subjectIndices, beltIndices, enclosedIndices];
  for (let k = 0; k < groups.length; k++) {
    const center = sources[k].center.map((value, i) => value - subject.center[i]);
    for (let i = 0; i < groups[k].length; i += 3) for (let j = 0; j < 3; j++) { const x = groups[k][i + j] * 3, y = groups[k][i + (j + 1) % 3] * 3, u = [positions[x] - center[0], positions[x + 1] - center[1], positions[x + 2] - center[2]], v = [positions[y] - center[0], positions[y + 1] - center[1], positions[y + 2] - center[2]], lu = Math.hypot(...u), lv = Math.hypot(...v); if (!(lu > 0) || !(lv > 0)) throw new RangeError("Unrepresentable overlap edge"); const dot = u.reduce((sum, value, axis) => sum + value / lu * (v[axis] / lv), 0); maxEdgeAngle = Math.max(maxEdgeAngle, Math.acos(Math.max(-1, Math.min(1, dot)))); }
  }
  if (maxEdgeAngle > 2 * maxAngle + 64 * Number.EPSILON) throw new RangeError("Coaxial overlap exceeds angular work budget");
  yield { phase: "certification", completed: checks, total: maxChecks };
  return { origin: [...subject.center], positions, subjectIndices, cutterIndices: [beltIndices, enclosedIndices], rims: [stock.rim, union.rim], sampling: { maxAngle: angle, maxEdgeAngle, longitudeSegments: longitude } };
}

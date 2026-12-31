import { checkCavityPairs, planCavityStock, sampleCavityShell, type SphereCutOptions, type SphereCutSphere } from "./🟦️.ts";

type Mesh = { positions: number[]; subjectIndices: number[]; cutterIndices: number[][] };

/** 🫧 Adds disjoint inward cavity shells inside the certified stock boundary. */
export function* appendCutCavities(subject: SphereCutSphere, cutters: readonly SphereCutSphere[], cavities: readonly SphereCutSphere[], options: SphereCutOptions, mesh: Mesh, maxChecks: number): Generator<number, number[][], void> {
  if (!cavities.length) return [];
  const remaining = options.maxTriangles - (mesh.subjectIndices.length + mesh.cutterIndices.reduce((sum, indices) => sum + indices.length, 0)) / 3;
  const plan = planCavityStock(subject, cavities, { ...options, maxTriangles: remaining }, cavities.length);
  let checks = 0;
  const budget = () => { if (++checks > maxChecks) throw new RangeError("Cavity certification exceeds work budget"); };
  const pairs = cavities.length * (cavities.length - 1) / 2;
  if (pairs > maxChecks) throw new RangeError("Cavity certification exceeds work budget");
  for (const _ of checkCavityPairs(cavities, plan.deltas, plan.roundingMargin)) yield 0;
  checks += pairs;
  for (const [i, cavity] of cavities.entries()) for (const cutter of cutters) {
    budget();
    if (checks % 128 === 0) yield 0;
    const delta = plan.deltas[i], separation = Math.hypot(delta[0] - (cutter.center[0] - subject.center[0]), delta[1] - (cutter.center[1] - subject.center[1]), delta[2] - (cutter.center[2] - subject.center[2]));
    const scale = Math.max(separation, cavity.radius, cutter.radius);
    if (!Number.isFinite(separation) || !((separation / scale - cavity.radius / scale - cutter.radius / scale) * scale > Math.max(64 * Number.EPSILON * scale, plan.roundingMargin))) throw new RangeError("Cavity must be disjoint from transverse cutter");
  }
  const indices: number[][] = [], starts: number[] = [];
  let rings = 0;
  for (const [i, cavity] of cavities.entries()) {
    starts.push(mesh.positions.length / 3);
    const shell: number[] = [];
    for (const _ of sampleCavityShell(plan.deltas[i], cavity.radius, plan.longitudeSegments, plan.latitudeSegments, mesh.positions, shell, true)) yield 0.5 * ++rings / (cavities.length * plan.latitudeSegments);
    indices.push(shell);
  }
  const start = starts[0], vertexCount = mesh.positions.length / 3 - start, faces = mesh.subjectIndices.length / 3;
  if (!Number.isSafeInteger(checks + vertexCount * faces) || checks + vertexCount * faces > maxChecks) throw new RangeError("Cavity certification exceeds work budget");
  const view = new DataView(new ArrayBuffer(4));
  const exact = (value: number): bigint => { view.setFloat32(0, value); const bits = view.getUint32(0), exponent = (bits >>> 23) & 255, mantissa = bits & 0x7fffff; if (exponent === 255) throw new RangeError("Unrepresentable cavity vertex"); const integer = exponent === 0 ? BigInt(mantissa) : BigInt(mantissa | 0x800000) << BigInt(exponent - 1); return bits >>> 31 ? -integer : integer; };
  const points: [bigint, bigint, bigint][] = [];
  for (let i = 0; i < mesh.positions.length; i += 3) points.push([exact(mesh.positions[i]), exact(mesh.positions[i + 1]), exact(mesh.positions[i + 2])]);
  let completed = 0;
  for (let i = 0; i < mesh.subjectIndices.length; i += 3) {
    const [a, b, c] = mesh.subjectIndices.slice(i, i + 3).map((id) => points[id]);
    const x = b[0] - a[0], y = b[1] - a[1], z = b[2] - a[2], u = c[0] - a[0], v = c[1] - a[1], w = c[2] - a[2];
    const nx = y * w - z * v, ny = z * u - x * w, nz = x * v - y * u;
    for (let j = start; j < points.length; j++) {
      const point = points[j];
      if (nx * (point[0] - a[0]) + ny * (point[1] - a[1]) + nz * (point[2] - a[2]) >= 0n) throw new RangeError("Cavity crosses Float32 stock boundary");
      if (++completed % 512 === 0) yield 0.5 + 0.5 * completed / (vertexCount * faces);
    }
  }
  yield 1;
  return indices;
}

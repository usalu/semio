import type { SphereCutOptions, SphereCutResult, SphereCutSphere, SphereCutVector } from "./🟦️.ts";

export type SphereCutsPlanProgress = { completedPairs: number; totalPairs: number };
export type SphereCutsPlan = {
  origin: SphereCutVector;
  cuts: { rim: SphereCutResult["rim"]; subjectAngle: number; cutterAngle: number; cutterRings: number; cutterTriangles: number }[];
  cutterTriangles: number;
  remainingTriangles: number;
  maxAngle: number;
  minimumCapClearance: number;
};

const cross = (a: SphereCutVector, b: SphereCutVector): SphereCutVector => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

/** 🧭 Plans exact rim loops for strictly disjoint transverse sphere cutters without tessellating the stock. */
export function* planSphereCuts(subject: SphereCutSphere, cutters: readonly SphereCutSphere[], options: SphereCutOptions & { allowExternalIntersection?: boolean }): Generator<SphereCutsPlanProgress, SphereCutsPlan, void> {
  const { maxAngle, maxTriangles } = options;
  if (cutters.length < 2 || cutters.length > 362 || ![...subject.center, subject.radius, maxAngle, maxTriangles].every(Number.isFinite) || subject.radius <= 0 || maxAngle <= 0 || maxAngle > Math.PI / 2 || !Number.isSafeInteger(maxTriangles) || maxTriangles <= 0) throw new RangeError("Invalid multi-cut input or budget");
  subject = { center: [...subject.center], radius: subject.radius };
  cutters = cutters.map<SphereCutSphere>((cutter) => ({ center: [...cutter.center], radius: cutter.radius }));
  const roundingMargin = 2 * Math.sqrt(3) * (subject.radius * 2 ** -23 + 2 ** -149);
  if (subject.radius + roundingMargin > 3.4028234663852886e38) throw new RangeError("Sphere cut exceeds Float32 range");
  const longitudeSegments = Math.max(4, Math.ceil(2 * Math.PI / maxAngle));
  if (!Number.isSafeInteger(longitudeSegments) || longitudeSegments > 4096) throw new RangeError("Sphere cut sampling exceeds work budget");
  const deltas: SphereCutVector[] = [], cuts: SphereCutsPlan["cuts"] = [];
  let cutterTriangles = 0;
  for (const cutter of cutters) {
    if (![...cutter.center, cutter.radius].every(Number.isFinite) || cutter.radius <= 0) throw new RangeError("Invalid sphere cutter");
    const delta: SphereCutVector = [cutter.center[0] - subject.center[0], cutter.center[1] - subject.center[1], cutter.center[2] - subject.center[2]];
    const distance = Math.hypot(...delta), scale = Math.max(subject.radius, cutter.radius, distance);
    if (!Number.isFinite(distance) || distance === 0 || !Number.isFinite(scale)) throw new RangeError("Unrepresentable sphere separation");
    const r = subject.radius / scale, t = cutter.radius / scale, d = distance / scale, margin = 64 * Number.EPSILON;
    if (!(d > Math.abs(r - t) + margin && d < r + t - margin)) throw new RangeError("Spheres must intersect strictly and transversely");
    const a = (d + ((r - t) * (r + t)) / d) / 2, h = Math.sqrt((r - a) * (r + a));
    const axis: SphereCutVector = [delta[0] / distance, delta[1] / distance, delta[2] / distance];
    const helper: SphereCutVector = Math.abs(axis[0]) < 0.8 ? [1, 0, 0] : [0, 1, 0], raw = cross(axis, helper), length = Math.hypot(...raw);
    const u: SphereCutVector = [raw[0] / length, raw[1] / length, raw[2] / length], v = cross(axis, u);
    const radius = h * scale, subjectAngle = Math.atan2(h, a), cutterAngle = Math.atan2(h, a - d);
    const cutterRings = Math.max(1, Math.ceil((Math.PI - cutterAngle) / maxAngle));
    const triangles = longitudeSegments * (2 * cutterRings - 1);
    cutterTriangles += triangles;
    if (!Number.isSafeInteger(cutterTriangles) || cutterTriangles > maxTriangles) throw new RangeError("Cutter patches exceed work budget");
    const feature = Math.min(radius, cutter.radius * Math.sin((Math.PI - cutterAngle) / cutterRings)) * Math.sin(Math.PI / longitudeSegments);
    if (!Number.isFinite(radius) || !(feature > 2 * roundingMargin)) throw new RangeError("Sphere cut features exceed Float32 precision");
    const center: SphereCutVector = [axis[0] * a * scale, axis[1] * a * scale, axis[2] * a * scale];
    deltas.push(delta); cuts.push({ rim: { center, axis, u, v, radius, count: longitudeSegments }, subjectAngle, cutterAngle, cutterRings, cutterTriangles: triangles });
  }
  const totalPairs = cutters.length * (cutters.length - 1) / 2;
  let completedPairs = 0, minimumCapClearance = Infinity;
  for (let i = 0; i < cutters.length; i++) for (let j = 0; j < i; j++) {
    const distance = Math.hypot(deltas[i][0] - deltas[j][0], deltas[i][1] - deltas[j][1], deltas[i][2] - deltas[j][2]);
    const scale = Math.max(distance, cutters[i].radius, cutters[j].radius);
    const disjoint = Number.isFinite(distance) && (distance / scale - cutters[i].radius / scale - cutters[j].radius / scale) * scale > Math.max(64 * Number.EPSILON * scale, roundingMargin);
    if (!disjoint) {
      const d = distance / scale, r = cutters[i].radius / scale, t = cutters[j].radius / scale;
      if (!options.allowExternalIntersection || !(d > Math.abs(r - t) + 128 * Number.EPSILON && d < r + t - 128 * Number.EPSILON)) throw new RangeError("Cutters must be strictly disjoint or intersect outside stock");
      const axis: SphereCutVector = [(deltas[j][0] - deltas[i][0]) / distance, (deltas[j][1] - deltas[i][1]) / distance, (deltas[j][2] - deltas[i][2]) / distance];
      const along = (d + (r - t) * (r + t) / d) / 2, radius = Math.sqrt((r - along) * (r + along));
      const center: SphereCutVector = [deltas[i][0] / scale + axis[0] * along, deltas[i][1] / scale + axis[1] * along, deltas[i][2] / scale + axis[2] * along];
      const projection = center[0] * axis[0] + center[1] * axis[1] + center[2] * axis[2];
      const perpendicular = Math.hypot(center[0] - projection * axis[0], center[1] - projection * axis[1], center[2] - projection * axis[2]);
      const nearest = Math.hypot(projection, perpendicular - radius);
      if (!(nearest > subject.radius / scale + Math.max(roundingMargin / scale, 256 * Number.EPSILON))) throw new RangeError("Cutter intersection is not strictly outside stock");
    }
    const axisA = cuts[i].rim.axis, axisB = cuts[j].rim.axis;
    const separation = Math.atan2(Math.hypot(...cross(axisA, axisB)), axisA[0] * axisB[0] + axisA[1] * axisB[1] + axisA[2] * axisB[2]);
    const gap = separation - cuts[i].subjectAngle - cuts[j].subjectAngle;
    const clearance = 2 * subject.radius * Math.sin(gap / 2);
    if (!(gap > 128 * Number.EPSILON) || !(clearance > roundingMargin)) throw new RangeError("Removed spherical caps must be strictly disjoint");
    minimumCapClearance = Math.min(minimumCapClearance, clearance);
    completedPairs++;
    if (completedPairs % 128 === 0 || completedPairs === totalPairs) yield { completedPairs, totalPairs };
  }
  return { origin: [...subject.center], cuts, cutterTriangles, remainingTriangles: maxTriangles - cutterTriangles, maxAngle, minimumCapClearance };
}

/** 🌐 Validates a native spherical difference preview against its two input spheres. */
import { validateExactPreviewIdentity, type ExactCutWorkerResult } from "../../../../../🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts";

import type { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";

export interface PreviewSphere { readonly center: readonly [number, number, number]; readonly radius: number }
type V3 = readonly [number, number, number];
const MAX_SCALARS = 1_200_000;
const UNLABELED_VERTEX = 0xffffffff;
const SPHERE_TOPOLOGY_VERTICES = 3;
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const norm = (a: V3) => Math.hypot(...a);
const finiteSphere = (s: PreviewSphere) => s && s.center.length === 3 && s.center.every(Number.isFinite) && Number.isFinite(s.radius) && s.radius > 0;

function boundedStreams(result: ExactCutWorkerResult): boolean {
  const { positions, normals, indices, vertexIds, faceIds, triangleSources, edgePositions, edgeIds, edgeSeams } = result;
  return !(!(positions instanceof Float32Array) || !(normals instanceof Float32Array) || !(indices instanceof Uint32Array)
    || !(vertexIds instanceof Uint32Array) || !(faceIds instanceof Uint32Array) || !(triangleSources instanceof Uint8Array)
    || !(edgePositions instanceof Float32Array) || !(edgeIds instanceof Uint32Array) || !(edgeSeams instanceof Uint8Array)
    || !positions.length || positions.length > MAX_SCALARS || positions.length % 3 || normals.length !== positions.length
    || vertexIds.length !== positions.length / 3 || !indices.length || indices.length > MAX_SCALARS || indices.length % 3
    || faceIds.length !== indices.length / 3 || triangleSources.length !== faceIds.length || !edgeIds.length
    || edgeIds.length > MAX_SCALARS / 6 || edgePositions.length !== edgeIds.length * 6 || edgeSeams.length !== edgeIds.length);
}

function finiteVector(value: unknown): value is V3 {
  return Array.isArray(value) && value.length === 3 && Number.isFinite(value[0]) && Number.isFinite(value[1]) && Number.isFinite(value[2]);
}

function boundedLabels(entries: ExactCutWorkerResult["labels"]["faces"]): boolean {
  return Array.isArray(entries) && entries.length <= 8192
    && entries.every(entry => entry && Number.isSafeInteger(entry.id) && typeof entry.label === "string");
}

function finiteRim(rim: ExactCutWorkerResult["sphereRim"]): rim is NonNullable<ExactCutWorkerResult["sphereRim"]> {
  return !!rim && finiteVector(rim.center) && finiteVector(rim.normal) && Number.isFinite(rim.radius)
    && rim.radius > 0 && Number.isSafeInteger(rim.edgeId);
}

/** 📦 Captures the bounded exact-worker result before any asynchronous validation can yield. */
export function captureSpherePreview(result: ExactCutWorkerResult): ExactCutWorkerResult | undefined {
  if (!result || !boundedStreams(result) || result.certificate?.family !== "sphere" || !finiteRim(result.sphereRim)
    || !result.labels || !boundedLabels(result.labels.faces) || !boundedLabels(result.labels.edges)
    || result.edgeSources !== undefined || result.edgeFeatures !== undefined) return;
  const { certificate, labels, sphereRim } = result;
  return {
    certificate: { family: certificate.family, solidLabel: certificate.solidLabel, cutterCount: certificate.cutterCount },
    labels: { faces: labels.faces.map(({ id, label }) => ({ id, label })), edges: labels.edges.map(({ id, label }) => ({ id, label })) },
    sphereRim: { edgeId: sphereRim.edgeId, center: [...sphereRim.center], normal: [...sphereRim.normal], radius: sphereRim.radius },
    positions: result.positions.slice(), normals: result.normals.slice(), indices: result.indices.slice(),
    vertexIds: result.vertexIds.slice(), faceIds: result.faceIds.slice(), triangleSources: result.triangleSources.slice(),
    edgePositions: result.edgePositions.slice(), edgeIds: result.edgeIds.slice(), edgeSeams: result.edgeSeams.slice(),
  };
}

/** 🔬 Rejects malformed, mislabeled, unoriented or geometrically inconsistent sphere previews. */
export async function validateSpherePreview(result: ExactCutWorkerResult, stock: PreviewSphere, cutter: PreviewSphere, slices: Slices): Promise<boolean> {
  slices.signal?.throwIfAborted();
  if (!finiteSphere(stock) || !finiteSphere(cutter) || !result || result.certificate?.family !== "sphere") return false;
  const { positions, normals, indices, vertexIds, faceIds, triangleSources, edgePositions, edgeIds, edgeSeams, sphereRim } = result;
  if (!boundedStreams(result) || !positions.every(Number.isFinite) || !normals.every(Number.isFinite) || !edgePositions.every(Number.isFinite)
    || !indices.every(i => i < vertexIds.length)) return false;
  try { validateExactPreviewIdentity(result, 1); } catch { return false; }
  if (!finiteRim(sphereRim)) return false;
  const axis = sub(cutter.center, stock.center), distance = norm(axis);
  if (!(distance > Math.abs(stock.radius - cutter.radius) && distance < stock.radius + cutter.radius)) return false;
  const unit: V3 = [axis[0] / distance, axis[1] / distance, axis[2] / distance];
  const level = (stock.radius ** 2 - cutter.radius ** 2 + distance ** 2) / (2 * distance);
  const radius = Math.sqrt(stock.radius ** 2 - level ** 2);
  const center: V3 = [stock.center[0] + unit[0] * level, stock.center[1] + unit[1] * level, stock.center[2] + unit[2] * level];
  const scale = Math.max(1, stock.radius, cutter.radius, ...stock.center.map(Math.abs), ...cutter.center.map(Math.abs));
  const tolerance = scale * 2e-5;
  if (!Number.isFinite(radius) || !(radius > 0) || tolerance > Math.min(stock.radius, cutter.radius) * 1e-3) return false;
  if (norm(sub(sphereRim.center, center)) > tolerance || Math.abs(sphereRim.radius - radius) > tolerance
    || norm(cross(sphereRim.normal, unit)) > 2e-5) return false;
  const point = (index: number): V3 => [positions[index * 3]!, positions[index * 3 + 1]!, positions[index * 3 + 2]!];
  const primitive = vertexIds[0] === UNLABELED_VERTEX;
  const sampled = primitive ? indices.length : vertexIds.length;
  if (primitive && vertexIds.length !== sampled + SPHERE_TOPOLOGY_VERTICES) return false;
  const vertices = new Map<number, V3>();
  const coordinates = new Map<string, number>();
  const primitiveKeys = primitive ? new Uint32Array(sampled) : undefined;
  for (let i = 0; i < vertexIds.length; i++) {
    if (slices.due()) await slices.pause();
    const id = vertexIds[i]!;
    const p = point(i), normal = Math.hypot(normals[3 * i]!, normals[3 * i + 1]!, normals[3 * i + 2]!);
    if (i >= sampled) {
      if (id !== i - sampled || normal !== 0) return false;
    } else if (primitiveKeys) {
      if (id !== UNLABELED_VERTEX || !(normal > 0)) return false;
      const coordinate = p.join(":");
      const key = coordinates.get(coordinate) ?? coordinates.size;
      coordinates.set(coordinate, key);
      primitiveKeys[i] = key;
    } else {
      if (id === UNLABELED_VERTEX || !(normal > 0)) return false;
      const old = vertices.get(id);
      if (old && norm(sub(old, p)) > tolerance) return false;
      vertices.set(id, p);
    }
  }
  const edges = new Map<string, { count: number; direction: number }>();
  for (let i = 0; i < faceIds.length; i++) {
    if (slices.due()) await slices.pause();
    const ids = [indices[3 * i]!, indices[3 * i + 1]!, indices[3 * i + 2]!];
    if (primitive && ids.some(j => Math.floor(j / 3) !== i)) return false;
    const keys = ids.map(j => primitiveKeys?.[j] ?? vertexIds[j]!);
    if (keys[0] === keys[1] || keys[1] === keys[2] || keys[2] === keys[0]) return false;
    const points = ids.map(point), role = triangleSources[i]!;
    if (role !== 0 && role !== 1) return false;
    const own = role === 0 ? stock : cutter, other = role === 0 ? cutter : stock;
    for (const p of points) {
      if (Math.abs(norm(sub(p, own.center)) - own.radius) > tolerance) return false;
      const outside = norm(sub(p, other.center)) - other.radius;
      if (role === 0 ? outside < -tolerance : outside > tolerance) return false;
    }
    const normal = cross(sub(points[1]!, points[0]!), sub(points[2]!, points[0]!));
    const centroid: V3 = [0, 1, 2].map(a => (points[0]![a]! + points[1]![a]! + points[2]![a]!) / 3) as unknown as V3;
    if (dot(normal, normal) <= tolerance ** 4 || (role === 0 ? 1 : -1) * dot(normal, sub(centroid, own.center)) <= 0) return false;
    for (let e = 0; e < 3; e++) {
      const a = keys[e]!, b = keys[(e + 1) % 3]!, key = a < b ? a + ":" + b : b + ":" + a;
      const record = edges.get(key) ?? { count: 0, direction: 0 };
      record.count++; record.direction += a < b ? 1 : -1; edges.set(key, record);
    }
  }
  for (const edge of edges.values()) {
    if (slices.due()) await slices.pause();
    if (edge.count !== 2 || edge.direction !== 0) return false;
  }
  let rimSegments = 0;
  for (let i = 0; i < edgeIds.length; i++) {
    if (slices.due()) await slices.pause();
    if (edgeIds[i] !== sphereRim.edgeId) continue;
    rimSegments++;
    for (let j = 0; j < 2; j++) {
      const p: V3 = [edgePositions[6 * i + 3 * j]!, edgePositions[6 * i + 3 * j + 1]!, edgePositions[6 * i + 3 * j + 2]!];
      const radial = sub(p, center);
      if (Math.abs(dot(radial, unit)) > tolerance || Math.abs(norm(radial) - radius) > tolerance) return false;
    }
  }
  return rimSegments >= 3;
}

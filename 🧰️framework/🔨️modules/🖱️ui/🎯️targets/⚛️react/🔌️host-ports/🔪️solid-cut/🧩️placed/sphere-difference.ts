/** 🌐️ Consumes a certified single transverse sphere difference in the stock frame. */
import * as THREE from "three";
import { validateExactPreviewIdentity, type ExactCutWorkerResult } from "../../../../../🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts";
import { verifySphereSource } from "../🌐️sphere-source/🟦️.ts";
import { registerGeneratedSphereSection } from "../../🖋️drawing/✂️section/🌐️sphere/cavities.ts";
import { ICON_CUTTER_SOURCE, ICON_SOURCE_LAYER, ICON_SOURCE_NODE, ICON_SOURCE_ROOT } from "../../🖋️drawing/🗂️layers/🟦️.ts";
import type { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";
import { exactCutFraction } from "./exact-progress.ts";
import type { PlacedCutModel, RenderExactCut } from "./🟦️.ts";

const PREVIEW_RELATIVE_DEFLECTION = 0.001;

function orientedAffine(matrix: THREE.Matrix4): boolean {
  const m = matrix.elements;
  return m.every(Number.isFinite) && m[3] === 0 && m[7] === 0 && m[11] === 0 && m[15] === 1 && matrix.determinant() > 0;
}

/** 🪚️ Returns a native sphere preview only when source, placement, identity and circle proofs agree. */
export async function nativeSphereDifference(stock: PlacedCutModel, cutter: PlacedCutModel, sourceIndex: number, slices: Slices, progress?: (value: number) => void, render?: RenderExactCut): Promise<PlacedCutModel | undefined> {
  if (!render || !stock.sphere || !cutter.sphere || !stock.exactGlb || !cutter.exactGlb) return;
  const frames = [stock.sphere.frame, cutter.sphere.frame], matrices = frames.map(frame => frame.matrixWorld.clone());
  if (!matrices.every(orientedAffine)) return;
  const relative = matrices[0]!.clone().invert().multiply(matrices[1]!), m = relative.elements;
  const sources = [await slices.drain(verifySphereSource(stock)), await slices.drain(verifySphereSource(cutter))];
  if (!sources[0] || !sources[1]) return;
  const centers = [new THREE.Vector3(...stock.sphere.band.frame.origin), new THREE.Vector3(...cutter.sphere.band.frame.origin).applyMatrix4(relative)];
  const scale = new THREE.Vector3().setFromMatrixColumn(relative, 0).length();
  const radii = [stock.sphere.band.radius, cutter.sphere.band.radius * scale];
  const axis = centers[1]!.clone().sub(centers[0]!);
  const distance = axis.length(), tolerance = Math.max(...radii, distance) * 1e-7;
  if (!(distance > Math.abs(radii[0]! - radii[1]!) + tolerance && distance < radii[0]! + radii[1]! - tolerance)) return;
  axis.divideScalar(distance);
  const level = (distance * distance + radii[0]! ** 2 - radii[1]! ** 2) / (2 * distance);
  const center = centers[0]!.clone().addScaledVector(axis, level), radius = Math.sqrt(radii[0]! ** 2 - level ** 2);
  const placementsMatch = () => frames.every((frame, i) => frame.matrixWorld.equals(matrices[i]!));
  if (!placementsMatch()) return;
  let raw: ExactCutWorkerResult;
  let reported = 0;
  try {
    raw = await render({ stock: stock.exactGlb, cutters: [{ bytes: cutter.exactGlb, relativeTransform: Float64Array.from([0,4,8,12,1,5,9,13,2,6,10,14], index => m[index]!) }], tolerance: Math.max(...radii) * PREVIEW_RELATIVE_DEFLECTION }, {
      signal: slices.signal, onProgress: progress && (event => { const fraction = exactCutFraction(event, 1); if (fraction > reported) { reported = fraction; progress(fraction); } }),
    });
    slices.signal?.throwIfAborted();
  } catch (error) {
    if (slices.signal?.aborted || error instanceof Error && (error.name === "AbortError" || error.message === "geometry.exact-solid-cancelled")) throw error;
    return;
  }
  if (!placementsMatch()) return;
  const checked = [await slices.drain(verifySphereSource(stock)), await slices.drain(verifySphereSource(cutter))];
  if (checked.some((source, i) => !source || source.object !== sources[i]!.object || source.material !== sources[i]!.material
    || source.radius !== sources[i]!.radius || source.center.some((value, axis) => value !== sources[i]!.center[axis]))) return;
  if (!placementsMatch() || !raw || raw.certificate?.family !== "sphere" || !raw.sphereRim
    || !(raw.positions instanceof Float32Array) || !(raw.normals instanceof Float32Array) || !(raw.indices instanceof Uint32Array)
    || !(raw.faceIds instanceof Uint32Array) || !(raw.triangleSources instanceof Uint8Array) || !(raw.vertexIds instanceof Uint32Array)
    || !(raw.edgePositions instanceof Float32Array) || !(raw.edgeIds instanceof Uint32Array) || !(raw.edgeSeams instanceof Uint8Array)
    || !raw.labels || !Array.isArray(raw.labels.faces) || !Array.isArray(raw.labels.edges)
    || !Array.isArray(raw.sphereRim.center) || raw.sphereRim.center.length !== 3 || !Array.isArray(raw.sphereRim.normal) || raw.sphereRim.normal.length !== 3) return;
  const arrays = [raw.positions, raw.normals, raw.indices, raw.faceIds, raw.triangleSources, raw.vertexIds, raw.edgePositions, raw.edgeIds, raw.edgeSeams];
  if (arrays.some(array => array.length > 300_000) || raw.labels.faces.length > 300_000 || raw.labels.edges.length > 300_000) return;
  const result = { ...raw, labels: { faces: raw.labels.faces.map(row => ({...row})), edges: raw.labels.edges.map(row => ({...row})) },
    positions: raw.positions.slice(), normals: raw.normals.slice(), indices: raw.indices.slice(), faceIds: raw.faceIds.slice(), triangleSources: raw.triangleSources.slice(), vertexIds: raw.vertexIds.slice(), edgePositions: raw.edgePositions.slice(), edgeIds: raw.edgeIds.slice(), edgeSeams: raw.edgeSeams.slice(),
    sphereRim: { ...raw.sphereRim, center: [...raw.sphereRim.center] as [number, number, number], normal: [...raw.sphereRim.normal] as [number, number, number] } };
  try { validateExactPreviewIdentity(result, 1); } catch { return; }
  const { positions, normals, indices, faceIds, triangleSources, vertexIds, edgePositions, edgeIds, edgeSeams, sphereRim } = result;
  if (!positions.length || positions.length % 3 || normals.length !== positions.length || vertexIds.length !== positions.length / 3
    || !indices.length || indices.length % 3 || faceIds.length !== indices.length / 3 || triangleSources.length !== faceIds.length
    || edgePositions.length !== edgeIds.length * 6 || edgeSeams.length !== edgeIds.length
    || !positions.every(Number.isFinite) || !normals.every(Number.isFinite) || !edgePositions.every(Number.isFinite)
    || !indices.every(index => index < vertexIds.length)) return;
  const normal = new THREE.Vector3(...sphereRim.normal), rimCenter = new THREE.Vector3(...sphereRim.center);
  if (![...sphereRim.center, ...sphereRim.normal, sphereRim.radius].every(Number.isFinite) || Math.abs(normal.length() - 1) > 1e-7
    || Math.abs(Math.abs(normal.dot(axis)) - 1) > 1e-7 || rimCenter.distanceTo(center) > tolerance || Math.abs(sphereRim.radius - radius) > tolerance) return;
  const degenerate = new Set<number>();
  for (let i = 0; i < indices.length; i += 3) {
    if (slices.due()) await slices.pause();
    const source = triangleSources[i / 3]!;
    if (source > 1) return;
    const points = [0,1,2].map(j => new THREE.Vector3().fromArray(positions, indices[i + j]! * 3));
    if (points.some(point => Math.abs(point.distanceTo(centers[source]!) - radii[source]!) > tolerance * 4
      || (source === 0 ? point.distanceTo(centers[1]!) < radii[1]! - tolerance * 4 : point.distanceTo(centers[0]!) > radii[0]! + tolerance * 4))) return;
    const faceNormal = points[1]!.clone().sub(points[0]!).cross(points[2]!.clone().sub(points[0]!));
    if (faceNormal.length() <= 1e-12 * radii[source]! ** 2) { degenerate.add(i / 3); continue; }
    if (faceNormal.dot(points[0]!.clone().sub(centers[source]!)) * (source ? -1 : 1) <= 0) return;
    for (let j = 0; j < 3; j++) {
      const vector = new THREE.Vector3().fromArray(normals, indices[i+j]! * 3);
      if (!(vector.dot(points[j]!.clone().sub(centers[source]!)) * (source ? -1 : 1) > 0)) return;
    }
  }
  for (let i = 0; i < edgeIds.length; i++) {
    if (slices.due()) await slices.pause();
    if (edgeIds[i] !== sphereRim.edgeId) continue;
    for (let j = 0; j < 2; j++) {
      const point = new THREE.Vector3().fromArray(edgePositions, i * 6 + j * 3).sub(rimCenter);
      if (Math.abs(point.length() - radius) > tolerance * 4 || Math.abs(point.dot(normal)) > tolerance * 4) return;
    }
  }
  if (!placementsMatch()) return;
  const model = new THREE.Group(), geometries: THREE.BufferGeometry[] = [];
  model.matrixAutoUpdate = false; model.matrix.copy(matrices[0]!); model.userData[ICON_SOURCE_ROOT] = true;
  try {
    for (let source = 0; source < 2; source++) {
      const vertices: number[] = [], vectors: number[] = [];
      for (let i = 0; i < triangleSources.length; i++) {
        if (slices.due()) await slices.pause();
        if (triangleSources[i] !== source || degenerate.has(i)) continue;
        for (let j = 0; j < 3; j++) { const at = indices[3*i+j]! * 3; vertices.push(...positions.subarray(at, at+3)); vectors.push(...normals.subarray(at, at+3)); }
      }
      if (!vertices.length) { for (const geometry of geometries) geometry.dispose(); return; }
      const geometry = new THREE.BufferGeometry(); geometries.push(geometry);
      geometry.setAttribute("position", new THREE.Float32BufferAttribute(vertices, 3)); geometry.setAttribute("normal", new THREE.Float32BufferAttribute(vectors, 3));
      const input = sources[source]!, mesh = new THREE.Mesh(geometry, input.material);
      mesh.castShadow = input.object.castShadow; mesh.receiveShadow = input.object.receiveShadow;
      mesh.userData[ICON_SOURCE_LAYER] = input.object.userData[ICON_SOURCE_LAYER]; mesh.userData[ICON_SOURCE_NODE] = 0;
      if (source) mesh.userData[ICON_CUTTER_SOURCE] = sourceIndex;
      model.add(mesh);
    }
    slices.signal?.throwIfAborted();
    if (!placementsMatch()) { for (const geometry of geometries) geometry.dispose(); return; }
    const helper = Math.abs(normal.x) < .9 ? new THREE.Vector3(1,0,0) : new THREE.Vector3(0,1,0);
    const u = helper.cross(normal).normalize().multiplyScalar(radius), v = normal.clone().cross(u);
    const label = result.labels.edges.find(row => row.id === sphereRim.edgeId)!.label;
    const sphereCavities = registerGeneratedSphereSection({ shells: [{ center: sources[0]!.center, radius: sources[0]!.radius }], crossings: [{ center: sources[1]!.center, radius: sources[1]!.radius }], maxAngle: Math.PI / 40 });
    return { model, sphereCavities, cutLinework: { version: 1, edges: [{ id: "native-" + label, layer: sources[1]!.object.userData[ICON_SOURCE_LAYER], curve: { kind: "ellipse", center: rimCenter.toArray(), majorAxis: u.toArray(), minorAxis: v.toArray(), range: [0, 2 * Math.PI] } }] }, dispose: () => { for (const geometry of geometries) geometry.dispose(); } };
  } catch (error) { for (const geometry of geometries) geometry.dispose(); throw error; }
}

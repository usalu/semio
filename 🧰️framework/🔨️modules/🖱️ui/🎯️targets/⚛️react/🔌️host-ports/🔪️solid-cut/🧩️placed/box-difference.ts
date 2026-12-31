/** 📦️ Reconstructs certified ordered orthogonal box differences in the stock frame. */
import * as THREE from "three";
import {MAX_EXACT_CUTTERS, validateExactPreviewIdentity, type ExactCutWorkerResult} from "../../../../../🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts";
import {analyticCutMesh} from "../../🧊️scene-objects/🟦️.ts";
import {ICON_CUTTER_SOURCE, ICON_SOURCE_LAYER, ICON_SOURCE_NODE, ICON_SOURCE_ROOT} from "../../🖋️drawing/🗂️layers/🟦️.ts";
import type {Slices} from "../../🖋️drawing/⏱️slices/🟦️.ts";
import {verifyBoxMesh} from "./box-bore.ts";
import {exactCutFraction} from "./exact-progress.ts";
import type {PlacedCutModel, RenderExactCut} from "./🟦️.ts";

const MAX_PREVIEW_SCALARS = 8192;

function affine(matrix: THREE.Matrix4): boolean {
  const m = matrix.elements;
  return m.every(Number.isFinite) && m[3] === 0 && m[7] === 0 && m[11] === 0 && m[15] === 1;
}

function snapshot(result: ExactCutWorkerResult): ExactCutWorkerResult | undefined {
  if (!result || !(result.positions instanceof Float32Array) || !(result.normals instanceof Float32Array)
    || !(result.indices instanceof Uint32Array) || !(result.faceIds instanceof Uint32Array)
    || !(result.triangleSources instanceof Uint8Array) || !(result.edgePositions instanceof Float32Array)
    || !(result.edgeIds instanceof Uint32Array) || !(result.edgeSeams instanceof Uint8Array)
    || !(result.vertexIds instanceof Uint32Array) || !(result.edgeSources instanceof Uint8Array)
    || !(result.edgeFeatures instanceof Uint8Array) || !result.labels
    || !Array.isArray(result.labels.faces) || !Array.isArray(result.labels.edges)) return;
  const arrays = [result.positions, result.normals, result.indices, result.faceIds, result.triangleSources,
    result.edgePositions, result.edgeIds, result.edgeSeams, result.vertexIds, result.edgeSources, result.edgeFeatures];
  if (arrays.some(array => array.length > MAX_PREVIEW_SCALARS)
    || result.labels.faces.length > MAX_PREVIEW_SCALARS || result.labels.edges.length > MAX_PREVIEW_SCALARS) return;
  return {
    certificate: result.certificate && {...result.certificate},
    labels: {faces: result.labels.faces.map(row => ({...row})), edges: result.labels.edges.map(row => ({...row}))},
    positions: result.positions.slice(), normals: result.normals.slice(), indices: result.indices.slice(),
    faceIds: result.faceIds.slice(), triangleSources: result.triangleSources.slice(),
    edgePositions: result.edgePositions.slice(), edgeIds: result.edgeIds.slice(),
    edgeSeams: result.edgeSeams.slice(), vertexIds: result.vertexIds.slice(),
    edgeSources: result.edgeSources.slice(), edgeFeatures: result.edgeFeatures.slice(),
  };
}

async function valid(result: ExactCutWorkerResult, slices: Slices, size: readonly number[], cutterCount: number): Promise<boolean> {
  const {certificate, positions, normals, indices, faceIds, triangleSources, edgePositions, edgeIds, edgeSeams, vertexIds} = result;
  if (certificate?.family !== "orthogonal" || !positions.length || positions.length % 3
    || normals.length !== positions.length || !indices.length || indices.length % 3
    || faceIds.length !== indices.length / 3 || triangleSources.length !== faceIds.length
    || vertexIds.length !== positions.length / 3 || !edgeIds.length
    || edgePositions.length !== edgeIds.length * 6 || edgeSeams.length !== edgeIds.length) return false;
  try { validateExactPreviewIdentity(result, cutterCount); } catch { return false; }
  if (!positions.every(Number.isFinite) || !normals.every(Number.isFinite) || !edgePositions.every(Number.isFinite)
    || !indices.every(index => index < vertexIds.length)) return false;
  const inside = (value: number, axis: number) => value >= -Math.max(1, size[axis]!) * 1e-6 && value <= size[axis]! + Math.max(1, size[axis]!) * 1e-6;
  for (let index = 0; index < positions.length; index++) {
    if (slices.due()) await slices.pause();
    if (!inside(positions[index]!, index % 3)) return false;
  }
  for (let index = 0; index < normals.length; index += 3) {
    if (slices.due()) await slices.pause();
    if (!(Math.hypot(normals[index]!, normals[index + 1]!, normals[index + 2]!) > 0)) return false;
  }
  for (let index = 0; index < edgePositions.length; index += 6) {
    if (slices.due()) await slices.pause();
    if (![0, 1, 2, 3, 4, 5].every(offset => inside(edgePositions[index + offset]!, offset % 3))) return false;
    if (edgePositions[index] === edgePositions[index + 3] && edgePositions[index + 1] === edgePositions[index + 4]
      && edgePositions[index + 2] === edgePositions[index + 5]) return false;
  }
  for (let index = 0; index < faceIds.length; index++) {
    if (slices.due()) await slices.pause();
    const a = indices[3 * index]!, b = indices[3 * index + 1]!, c = indices[3 * index + 2]!;
    if (a === b || b === c || a === c) return false;
    const origin = new THREE.Vector3().fromArray(positions, 3 * a);
    const u = new THREE.Vector3().fromArray(positions, 3 * b).sub(origin);
    const v = new THREE.Vector3().fromArray(positions, 3 * c).sub(origin);
    if (!(u.cross(v).lengthSq() > 0)) return false;
  }
  return true;
}

function authoredBox(source: PlacedCutModel): boolean {
  return source.exactGlb !== undefined && source.exactBox?.size.every(value => Number.isSafeInteger(value) && value > 0) === true;
}

/** 🪚️ Accepts an attested ordered orthogonal result with verified source meshes. */
export async function boxDifference(stock: PlacedCutModel, cutters: readonly { source: PlacedCutModel; sourceIndex: number }[], slices: Slices, progress?: (value: number) => void, render?: RenderExactCut): Promise<PlacedCutModel | undefined> {
  if (!render || !cutters.length || cutters.length > MAX_EXACT_CUTTERS || !authoredBox(stock) || cutters.some(({ source }) => !authoredBox(source))) return;
  const box = stock.exactBox!;
  const placement = box.frame.matrixWorld.clone();
  if (!affine(placement) || placement.determinant() <= 0) return;
  const inverse = placement.clone().invert();
  const matrices: { frame: THREE.Object3D; matrix: THREE.Matrix4 }[] = [];
  const meshes = [], tools = [];
  for (const [ordinal, source] of [stock, ...cutters.map(({ source }) => source)].entries()) {
    const { frame, size } = source.exactBox!;
    const matrix = frame.matrixWorld.clone();
    if (!affine(matrix)) return;
    if (ordinal !== 0) {
      const relative = inverse.clone().multiply(matrix), m = relative.elements;
      const columns = [[m[0], m[1], m[2]], [m[4], m[5], m[6]], [m[8], m[9], m[10]]];
      const determinant = relative.determinant();
      if (!affine(relative) || !Number.isFinite(determinant) || determinant <= 0
        || columns.some(column => column.filter(value => value !== 0).length !== 1)) return;
      tools.push({ bytes: source.exactGlb!, relativeTransform: Float64Array.from([0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14], index => m[index]!) });
    }
    const mesh = await slices.drain(analyticCutMesh(source.model, frame));
    if (!mesh || !await slices.drain(verifyBoxMesh(mesh.object.geometry, size))) return;
    meshes.push(mesh);
    matrices.push({ frame, matrix });
  }
  const placementsMatch = () => matrices.every(({ frame, matrix }) => frame.matrixWorld.equals(matrix));
  if (!placementsMatch()) return;
  let preview: ExactCutWorkerResult | undefined;
  let reported = 0;
  try {
    const result = await render({stock: stock.exactGlb!, cutters: tools, tolerance: 0.001}, {
      signal: slices.signal,
      onProgress: progress && (event => {
        const fraction = exactCutFraction(event, cutters.length);
        if (fraction > reported) { reported = fraction; progress(fraction); }
      }),
    });
    slices.signal?.throwIfAborted();
    preview = snapshot(result);
  } catch (error) {
    if (slices.signal?.aborted || error instanceof Error && (error.name === "AbortError" || error.message === "geometry.exact-solid-cancelled")) throw error;
    return;
  }
  if (!preview || !await valid(preview, slices, box.size, cutters.length) || !placementsMatch()) return;
  const model = new THREE.Group(), geometries: THREE.BufferGeometry[] = [];
  model.matrixAutoUpdate = false;
  model.matrix.copy(placement);
  model.userData[ICON_SOURCE_ROOT] = true;
  try {
    const pieces = meshes.map(() => ({ vertices: [] as number[], normals: [] as number[] }));
    for (const [index, source] of preview.triangleSources.entries()) {
      if (slices.due()) await slices.pause();
      const { vertices, normals } = pieces[source]!;
      for (let corner = 0; corner < 3; corner++) {
        const first = preview.indices[3 * index + corner]! * 3;
        vertices.push(preview.positions[first]!, preview.positions[first + 1]!, preview.positions[first + 2]!);
        normals.push(preview.normals[first]!, preview.normals[first + 1]!, preview.normals[first + 2]!);
      }
    }
    for (const [source, { vertices, normals }] of pieces.entries()) {
      if (!vertices.length) continue;
      const input = meshes[source]!;
      const geometry = new THREE.BufferGeometry();
      geometries.push(geometry);
      geometry.setAttribute("position", new THREE.Float32BufferAttribute(vertices, 3));
      geometry.setAttribute("normal", new THREE.Float32BufferAttribute(normals, 3));
      const mesh = new THREE.Mesh(geometry, input.material);
      mesh.castShadow = input.object.castShadow;
      mesh.receiveShadow = input.object.receiveShadow;
      mesh.userData[ICON_SOURCE_LAYER] = input.object.userData[ICON_SOURCE_LAYER];
      mesh.userData[ICON_SOURCE_NODE] = 0;
      if (source > 0) mesh.userData[ICON_CUTTER_SOURCE] = cutters[source - 1]!.sourceIndex;
      model.add(mesh);
    }
    const labels = new Map(preview.labels.edges.map(row => [row.id, row.label]));
    const edges = [];
    for (let index = 0; index < preview.edgeIds.length; index++) {
      if (slices.due()) await slices.pause();
      if (preview.edgeFeatures![index] !== 1) continue;
      const source = meshes[preview.edgeSources![index]!]!;
      const first = index * 6;
      const origin: [number, number, number] = [preview.edgePositions[first]!, preview.edgePositions[first + 1]!, preview.edgePositions[first + 2]!];
      const direction: [number, number, number] = [preview.edgePositions[first + 3]! - origin[0], preview.edgePositions[first + 4]! - origin[1], preview.edgePositions[first + 5]! - origin[2]];
      edges.push({id: "native-" + labels.get(preview.edgeIds[index]!) + "-" + index, layer: source.object.userData[ICON_SOURCE_LAYER],
        curve: {kind: "line" as const, origin, direction, range: [0, 1] as [number, number]}});
    }
    return {model, cutLinework: {version: 1, edges}, dispose: () => {for (const geometry of geometries) geometry.dispose();}};
  } catch (error) {
    for (const geometry of geometries) geometry.dispose();
    throw error;
  }
}

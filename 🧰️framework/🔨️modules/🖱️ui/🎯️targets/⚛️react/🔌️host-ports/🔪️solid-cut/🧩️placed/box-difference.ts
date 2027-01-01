/** 📦️ Reconstructs certified ordered orthogonal box differences in the stock frame. */
import * as THREE from "three";
import {MAX_EXACT_CUTTERS, MAX_EXACT_PREVIEW_LABELS, validateExactPreviewIdentity, type ExactCutWorkerResult, type ExactCutWorkerRequest} from "../../../../../🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts";
import {decodePayload} from "../../../../../🎬️scene/📐️math/🧊️brep/🟦️.ts";
import {corroborateBoxDifferenceAssembly, MAX_ASSEMBLY_EVIDENCE_BYTES} from "../../assembly-corroboration/🟦️.ts";
import {analyticCutMesh, snapshotMesh} from "../../🧊️scene-objects/🟦️.ts";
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

export function snapshot(result: ExactCutWorkerResult, limit = MAX_PREVIEW_SCALARS): ExactCutWorkerResult | undefined {
  if (!result || !(result.positions instanceof Float32Array) || !(result.normals instanceof Float32Array)
    || !(result.indices instanceof Uint32Array) || !(result.faceIds instanceof Uint32Array)
    || !(result.triangleSources instanceof Uint8Array) || !(result.edgePositions instanceof Float32Array)
    || !(result.edgeIds instanceof Uint32Array) || !(result.edgeSeams instanceof Uint8Array)
    || !(result.vertexIds instanceof Uint32Array) || !(result.edgeSources instanceof Uint8Array)
    || !(result.edgeFeatures instanceof Uint8Array) || !result.labels
    || !Array.isArray(result.labels.faces) || !Array.isArray(result.labels.edges)) return;
  const arrays = [result.positions, result.normals, result.indices, result.faceIds, result.triangleSources,
    result.edgePositions, result.edgeIds, result.edgeSeams, result.vertexIds, result.edgeSources, result.edgeFeatures];
  if (arrays.some(array => array.length > limit)
    || result.labels.faces.length > MAX_EXACT_PREVIEW_LABELS || result.labels.edges.length > MAX_EXACT_PREVIEW_LABELS) return;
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

export async function valid(result: ExactCutWorkerResult, slices: Slices, size: readonly number[], cutterCount: number, family: "orthogonal" | "multi-bore" = "orthogonal"): Promise<boolean> {
  const {certificate, positions, normals, indices, faceIds, triangleSources, edgePositions, edgeIds, edgeSeams, vertexIds} = result;
  if (certificate?.family !== family || !positions.length || positions.length % 3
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
  const origin = new THREE.Vector3(), u = new THREE.Vector3(), v = new THREE.Vector3();
  for (let index = 0; index < faceIds.length; index++) {
    if (slices.due()) await slices.pause();
    const a = indices[3 * index]!, b = indices[3 * index + 1]!, c = indices[3 * index + 2]!;
    if (a === b || b === c || a === c) return false;
    origin.fromArray(positions, 3 * a);
    u.fromArray(positions, 3 * b).sub(origin);
    v.fromArray(positions, 3 * c).sub(origin);
    if (!(u.cross(v).lengthSq() > 0)) return false;
  }
  return true;
}

type BoxOperand = {
  readonly frame: THREE.Object3D;
  readonly matrix: THREE.Matrix4;
  readonly sharedFrameOnly?: boolean;
  readonly size: readonly [number, number, number];
  readonly object: THREE.Mesh;
  readonly material: THREE.Material;
  readonly input: Pick<ExactCutWorkerRequest["cutters"][number], "bytes" | "format" | "source">;
};

type BoxInventory = {
  readonly boxes: readonly BoxOperand[];
  readonly evidenceBytes: number;
  current(): Promise<boolean>;
};

function boxCount(source: PlacedCutModel): number {
  return source.exactGlb && source.exactBox ? 1 : source.exactAssembly?.length ?? 0;
}

/** 📦️ Bounds the stock and flattened cutter candidates before display corroboration. */
export function hasExactBoxInputs(stock: PlacedCutModel, cutters: readonly { source: PlacedCutModel }[]): boolean {
  if (boxCount(stock) !== 1 || !cutters.length || cutters.length > MAX_EXACT_CUTTERS) return false;
  const counts = cutters.map(({ source }) => boxCount(source));
  return counts.every(Boolean) && counts.reduce((total, count) => total + count, 0) <= MAX_EXACT_CUTTERS;
}

function comparePaths(a: readonly number[], b: readonly number[]): number {
  for (let index = 0; index < Math.min(a.length, b.length); index++) {
    if (a[index] !== b[index]) return a[index]! - b[index]!;
  }
  return a.length - b.length;
}

async function captureBoxes(source: PlacedCutModel, slices: Slices, maximumBytes: number, admitted?: (source: PlacedCutModel) => boolean): Promise<BoxInventory | undefined> {
  if (source.exactGlb && source.exactBox) {
    const root = source.model, box = source.exactBox, original = source.exactGlb;
    const { frame } = box, size = [...box.size] as [number, number, number];
    if (original.byteLength > maximumBytes || !size.every(value => Number.isSafeInteger(value) && value > 0)) return;
    const matrix = frame.matrixWorld.clone(), bytes = new Uint8Array(original);
    const mesh = await slices.drain(analyticCutMesh(root, frame));
    if (!mesh) return;
    const geometry = mesh.object.geometry;
    const evidence = snapshotMesh(geometry, Math.min(4 << 20, maximumBytes - bytes.byteLength));
    if (!await slices.drain(verifyBoxMesh(geometry, size)) || (evidence && !evidence.current())) return;
    const current = async () => {
      if (source.model !== root || source.exactBox !== box || box.frame !== frame
        || !size.every((value, axis) => value === box.size[axis]) || source.exactGlb !== original || original.length !== bytes.length) return false;
      for (let i = 0; i < bytes.length; i++) if (bytes[i] !== original[i]) return false;
      frame.updateWorldMatrix(true, false);
      if (!frame.matrixWorld.equals(matrix)) return false;
      const active = await slices.drain(analyticCutMesh(root, frame));
      return active?.object === mesh.object && active.material === mesh.material && active.object.geometry === geometry
        && (evidence ? evidence.current() : await slices.drain(verifyBoxMesh(geometry, size)));
    };
    return { boxes: [{ frame, matrix, size, ...mesh, input: { bytes } }], evidenceBytes: bytes.byteLength + (evidence?.bytes ?? 0), current };
  }
  const root = source.model, assembly = source.exactAssembly;
  if (!assembly?.length || !admitted?.(source)) return;
  const paths = assembly.map(part => [...part.path]);
  const receipt = await slices.drain(corroborateBoxDifferenceAssembly(root, assembly, maximumBytes));
  if (!receipt || source.model !== root || source.exactAssembly !== assembly) return;
  const parts = receipt.parts.map((part, index) => ({ part, path: paths[index]! })).sort((a, b) => comparePaths(a.path, b.path));
  const boxes: BoxOperand[] = [];
  for (const { part } of parts) {
    if (part.kind !== "box" || Array.isArray(part.object.material)) return;
    const bytes = part.topology, pairedSource = part.source;
    const size = decodePayload(bytes).box;
    if (!size || !size.every(value => Number.isSafeInteger(value) && value > 0)) return;
    boxes.push({ frame: part.object, matrix: part.matrixWorld, sharedFrameOnly: !part.scaledBoxPlacement, size, object: part.object, material: part.object.material,
      input: { bytes, format: "topology", ...(pairedSource ? { source: pairedSource } : {}) } });
  }
  return { boxes, evidenceBytes: receipt.evidenceBytes,
    current: async () => source.model === root && source.exactAssembly === assembly && admitted(source) && await slices.drain(receipt.current()) };
}

/** 🪚️ Accepts an attested ordered orthogonal result with verified source meshes. */
export async function boxDifference(stock: PlacedCutModel, cutters: readonly { source: PlacedCutModel; sourceIndex: number }[], slices: Slices,
  progress?: (value: number) => void, render?: RenderExactCut, admitted?: (source: PlacedCutModel) => boolean): Promise<PlacedCutModel | undefined> {
  if (!render || !hasExactBoxInputs(stock, cutters)) return;
  let budget = MAX_ASSEMBLY_EVIDENCE_BYTES;
  const stockInventory = await captureBoxes(stock, slices, budget, admitted);
  if (!stockInventory || stockInventory.boxes.length !== 1 || !affine(stockInventory.boxes[0]!.matrix)) return;
  budget -= stockInventory.evidenceBytes;
  const inventories = [stockInventory], meshes = [...stockInventory.boxes], cutterOwners: number[] = [];
  for (const { source, sourceIndex } of cutters) {
    const captured = await captureBoxes(source, slices, budget, admitted);
    if (!captured || captured.boxes.some(box => !affine(box.matrix))
      || cutterOwners.length + captured.boxes.length > MAX_EXACT_CUTTERS) return;
    budget -= captured.evidenceBytes;
    inventories.push(captured);
    for (const box of captured.boxes) {
      meshes.push(box);
      cutterOwners.push(sourceIndex);
    }
  }
  const box = meshes[0]!, placement = box.matrix;
  const placementDeterminant = placement.determinant();
  if (!Number.isFinite(placementDeterminant) || placementDeterminant <= 0) return;
  const inverse = placement.clone().invert();
  const tools: ExactCutWorkerRequest["cutters"][number][] = [];
  for (const operand of meshes.slice(1)) {
    const sameLinear = [0, 1, 2, 4, 5, 6, 8, 9, 10].every(index => placement.elements[index] === operand.matrix.elements[index]);
    if (meshes.some(box => box.sharedFrameOnly) && !sameLinear) return;
    const relative = sameLinear
      ? new THREE.Matrix4().setPosition(new THREE.Vector3().setFromMatrixPosition(operand.matrix).sub(new THREE.Vector3().setFromMatrixPosition(placement)).applyMatrix3(new THREE.Matrix3().setFromMatrix4(inverse)))
      : inverse.clone().multiply(operand.matrix);
    const m = relative.elements;
    const columns = [[m[0], m[1], m[2]], [m[4], m[5], m[6]], [m[8], m[9], m[10]]];
    const determinant = relative.determinant();
    if (!affine(relative) || !Number.isFinite(determinant) || determinant <= 0
      || columns.some(column => column.filter(value => value !== 0).length !== 1)) return;
    tools.push({ ...operand.input, relativeTransform: Float64Array.from([0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14], index => m[index]!) });
  }
  const sourcesCurrent = async () => {
    for (const inventory of inventories) if (!await inventory.current()) return false;
    return meshes.every(({ frame, matrix }) => frame.matrixWorld.equals(matrix));
  };
  if (!await sourcesCurrent()) return;
  let preview: ExactCutWorkerResult | undefined;
  let reported = 0;
  try {
    const request: ExactCutWorkerRequest = { stock: box.input.bytes, cutters: tools, tolerance: .001,
      ...(box.input.format ? { stockFormat: box.input.format } : {}), ...(box.input.source ? { stockSource: box.input.source } : {}) };
    const result = await render(request, {
      signal: slices.signal,
      onProgress: progress && (event => {
        const fraction = exactCutFraction(event, tools.length);
        if (fraction > reported) { reported = fraction; progress(fraction); }
      }),
    });
    slices.signal?.throwIfAborted();
    preview = snapshot(result);
  } catch (error) {
    if (slices.signal?.aborted || error instanceof Error && (error.name === "AbortError" || error.message === "geometry.exact-solid-cancelled")) throw error;
    return;
  }
  if (!preview || !await valid(preview, slices, box.size, tools.length) || !await sourcesCurrent()) return;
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
      mesh.userData[ICON_SOURCE_NODE] = box.object.userData[ICON_SOURCE_NODE] ?? 0;
      if (source > 0) mesh.userData[ICON_CUTTER_SOURCE] = cutterOwners[source - 1]!;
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
    if (!await sourcesCurrent()) { for (const geometry of geometries) geometry.dispose(); return; }
    return { model, cutLinework: { version: 1, edges }, ...(meshes.some(operand => operand.input.source) ? { pairedSourceVerified: true } : {}),
      dispose: () => { for (const geometry of geometries) geometry.dispose(); } };
  } catch (error) {
    for (const geometry of geometries) geometry.dispose();
    throw error;
  }
}

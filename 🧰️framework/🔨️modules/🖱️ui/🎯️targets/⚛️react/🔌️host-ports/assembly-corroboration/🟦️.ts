import * as THREE from "three";
import { decodePayload } from "../../../../🎬️scene/📐️math/🧊️brep/🟦️.ts";
import { isExactPairedSource, MAX_EXACT_PAIRED_SOURCE_BYTES } from "../../../../🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts";
import { analyticCutMesh } from "../🧊️scene-objects/🟦️.ts";
import { ICON_SOURCE_LAYER, ICON_SOURCE_NODE } from "../🖋️drawing/🗂️layers/🟦️.ts";
import { verifyBoxMesh } from "../🔪️solid-cut/🧩️placed/box-bore.ts";
import { verifySphereGeometry } from "../🔪️solid-cut/🌐️sphere-source/🟦️.ts";
import { verifyCylinderGeometry } from "../🔪️solid-cut/🪈️cylinder-source/🟦️.ts";

export interface AssemblyPart {
  readonly node: number;
  readonly path: readonly number[];
  readonly topologyBytes?: Uint8Array;
  readonly sourceBytes?: Uint8Array;
}

export const MAX_ASSEMBLY_EVIDENCE_BYTES = 64 << 20;

export interface DisplayCorroboration {
  readonly kind: "box" | "sphere" | "cylinder";
  readonly object: THREE.Mesh;
  readonly matrixWorld: THREE.Matrix4;
  readonly scaledBoxPlacement: boolean;
  readonly evidenceBytes: number;
  readonly topology: Uint8Array;
  readonly source?: Uint8Array;
  current(): Generator<void, boolean>;
}

export interface AssemblyCorroboration {
  readonly evidenceBytes: number;
  readonly parts: readonly DisplayCorroboration[];
  current(): Generator<void, boolean>;
}

function bytes(array: ArrayBufferView): Uint8Array {
  return new Uint8Array(array.buffer, array.byteOffset, array.byteLength);
}

function* same(actual: Uint8Array, expected: Uint8Array): Generator<void, boolean> {
  if (actual.length !== expected.length) return false;
  for (let i = 0; i < actual.length; i++) {
    if (i % 8192 === 0) yield;
    if (actual[i] !== expected[i]) return false;
  }
  return true;
}

function supportedPlacement(matrix: THREE.Matrix4, unitAxes: boolean): boolean {
  const m = matrix.elements, determinant = matrix.determinant();
  if (!m.every(Number.isFinite) || m[3] !== 0 || m[7] !== 0 || m[11] !== 0 || m[15] !== 1
    || !Number.isFinite(determinant) || determinant <= 0 || unitAxes && determinant !== 1) return false;
  for (let i = 0; i < 3; i++) {
    const row = [m[i]!, m[i + 4]!, m[i + 8]!], column = [m[4 * i]!, m[4 * i + 1]!, m[4 * i + 2]!];
    if (row.filter(value => value !== 0).length !== 1 || column.filter(value => value !== 0).length !== 1
      || unitAxes && row.some(value => value !== 0 && Math.abs(value) !== 1)) return false;
  }
  return true;
}

/** 🧷️ Corroborates one original node's static display against its retained topology, without proving native identity or separation. */
function* captureDisplay(root: THREE.Object3D, part: AssemblyPart, placement: "rigid" | "scaled-box" | "box-difference", maximumBytes: number): Generator<void, DisplayCorroboration | undefined> {
  const topology = part.topologyBytes, source = part.sourceBytes;
  if (!topology || !(topology.buffer instanceof ArrayBuffer) || source !== undefined && !isExactPairedSource(source) || !Number.isSafeInteger(part.node) || part.node < 0 || !part.path.length) return;
  const node = part.node, path = [...part.path], chain = [root];
  for (const index of path) {
    if (!Number.isSafeInteger(index) || index < 0) return;
    const child = chain.at(-1)!.children[index];
    if (!child || child.parent !== chain.at(-1)) return;
    chain.push(child);
  }
  const anchor = chain.at(-1)!;
  if (chain.some(object => !object.visible) || anchor.children.length || anchor.userData[ICON_SOURCE_NODE] !== part.node) return;
  anchor.updateWorldMatrix(true, false);
  const matrix = anchor.matrixWorld.clone();
  const rootParent = root.parent, local = chain.map(object => object.matrix.clone()), layers = chain.map(object => object.userData[ICON_SOURCE_LAYER]);
  const scaledBoxPlacement = supportedPlacement(matrix, false);
  if (placement === "box-difference") {
    const m = matrix.elements, determinant = matrix.determinant();
    if (!m.every(Number.isFinite) || m[3] !== 0 || m[7] !== 0 || m[11] !== 0 || m[15] !== 1 || !Number.isFinite(determinant) || determinant <= 0) return;
  } else if (!supportedPlacement(matrix, placement === "rigid")) return;
  const selected = yield* analyticCutMesh(anchor, anchor);
  if (!selected || selected.object !== anchor) return;
  const { object, material } = selected, geometry = object.geometry;
  const position = geometry.getAttribute("position"), index = geometry.getIndex();
  if (!position || !(position instanceof THREE.BufferAttribute) || !(position.array instanceof Float32Array) || !(position.array.buffer instanceof ArrayBuffer) ||
    !position.array.byteLength || position.array.byteLength > 3_600_000 || index && (!(index.array.buffer instanceof ArrayBuffer) || !index.array.byteLength || index.array.byteLength > 1_200_000) ||
    !topology.byteLength || topology.byteLength > 262144 || source !== undefined && !isExactPairedSource(source)) return;
  const evidenceBytes = position.array.byteLength + (index?.array.byteLength ?? 0) + topology.byteLength + (source?.byteLength ?? 0);
  if (evidenceBytes > maximumBytes) return;
  const positionArray = position.array, indexArray = index?.array;
  const positionSize = position.itemSize, positionCount = position.count, positionNormalized = position.normalized;
  const indexSize = index?.itemSize, indexCount = index?.count, indexNormalized = index?.normalized;
  const positionBytes = bytes(positionArray).slice(), indexBytes = indexArray && bytes(indexArray).slice(), topologyCopy = topology.slice(), sourceCopy = source?.slice();
  const groups = JSON.stringify(geometry.groups), drawStart = geometry.drawRange.start, drawCount = geometry.drawRange.count;
  let payload: ReturnType<typeof decodePayload>;
  try { payload = decodePayload(topologyCopy); } catch { return; }
  if (payload.version !== 2 || payload.polyhedron || payload.cone || payload.torus) return;
  const kinds = [payload.box && "box", payload.sphere && "sphere", payload.cylinder && "cylinder"].filter(Boolean);
  if (kinds.length !== 1) return;
  const kind = kinds[0] as DisplayCorroboration["kind"];
  if ((source || placement !== "rigid") && kind !== "box") return;
  const current = function* (): Generator<void, boolean> {
    if (part.node !== node || root.parent !== rootParent || object.userData[ICON_SOURCE_NODE] !== node || part.sourceBytes !== source || part.topologyBytes !== topology || part.path.length !== path.length ||
      part.path.some((value, i) => value !== path[i]) || chain.some((node, i) => !node.visible || i > 0 && (node.parent !== chain[i - 1] || chain[i - 1]!.children[path[i - 1]!] !== node)) ||
      anchor.children.length || object.geometry !== geometry || object.material !== material || !material.visible || geometry.getAttribute("position") !== position ||
      position.array !== positionArray || geometry.getIndex() !== index || index?.array !== indexArray ||
      position.itemSize !== positionSize || position.count !== positionCount || position.normalized !== positionNormalized ||
      index?.itemSize !== indexSize || index?.count !== indexCount || index?.normalized !== indexNormalized || geometry.drawRange.start !== drawStart || geometry.drawRange.count !== drawCount || JSON.stringify(geometry.groups) !== groups) return false;
    anchor.updateWorldMatrix(true, false);
    if (!anchor.matrixWorld.equals(matrix) || chain.some((node, i) => !node.matrix.equals(local[i]!) || node.userData[ICON_SOURCE_LAYER] !== layers[i])) return false;
    const active = yield* analyticCutMesh(anchor, anchor);
    if (!active || active.object !== object || active.material !== material) return false;
    if (!(yield* same(topology, topologyCopy)) || source && sourceCopy && !(yield* same(source, sourceCopy)) || !(yield* same(bytes(position.array), positionBytes))) return false;
    return !index || !!indexBytes && (yield* same(bytes(index.array), indexBytes));
  };
  const verified = kind === "box" ? yield* verifyBoxMesh(geometry, payload.box!) : kind === "sphere" ? yield* verifySphereGeometry(geometry, payload.sphere!) : yield* verifyCylinderGeometry(geometry, payload.cylinder!);
  if (!verified || !(yield* current())) return;
  return { kind, object, evidenceBytes, scaledBoxPlacement, get matrixWorld() { return matrix.clone(); }, get topology() { return topologyCopy.slice(); }, get source() { return sourceCopy?.slice(); }, current };
}

export function* corroborateAssemblyDisplay(root: THREE.Object3D, part: AssemblyPart, placement: "rigid" | "scaled-box" = "rigid", maximumBytes = MAX_ASSEMBLY_EVIDENCE_BYTES): Generator<void, DisplayCorroboration | undefined> {
  return yield* captureDisplay(root, part, placement, maximumBytes);
}

function* complete(root: THREE.Object3D, receipts: readonly DisplayCorroboration[]): Generator<void, boolean> {
  const expected = new Set(receipts.map(receipt => receipt.object));
  if (expected.size !== receipts.length) return false;
  const pending = [root], visited = new Set<THREE.Object3D>();
  while (pending.length) {
    yield;
    const node = pending.pop()!;
    if (visited.has(node) || visited.size >= 16384) return false;
    visited.add(node);
    for (const child of node.children) {
      if (child.parent !== node) return false;
      pending.push(child);
    }
    const drawable = node as THREE.Object3D & { isMesh?: boolean; isLine?: boolean; isPoints?: boolean; isSprite?: boolean };
    if (drawable.isLine || drawable.isPoints || drawable.isSprite) return false;
    if (drawable.isMesh && !expected.delete(node as THREE.Mesh)) return false;
  }
  return expected.size === 0;
}

/** 🧩️ Requires exactly one corroborated part for every assembly drawable. */
function* captureAssembly(root: THREE.Object3D, parts: readonly AssemblyPart[], placement: "rigid" | "scaled-box" | "box-difference", maximumBytes: number): Generator<void, AssemblyCorroboration | undefined> {
  if (!parts.length || parts.length > 4096) return;
  const original = [...parts];
  const receipts: DisplayCorroboration[] = [];
  let retainedBytes = 0, pairedBytes = 0;
  for (const part of original) {
    const receipt = yield* captureDisplay(root, part, placement, maximumBytes - retainedBytes);
    if (!receipt) return;
    pairedBytes += part.sourceBytes?.byteLength ?? 0;
    retainedBytes += receipt.evidenceBytes;
    if (pairedBytes > MAX_EXACT_PAIRED_SOURCE_BYTES) return;
    receipts.push(receipt);
  }
  const current = function* (): Generator<void, boolean> {
    if (parts.length !== original.length || parts.some((part, index) => part !== original[index])) return false;
    if (!(yield* complete(root, receipts))) return false;
    for (const receipt of receipts) if (!(yield* receipt.current())) return false;
    return yield* complete(root, receipts);
  };
  if (!(yield* current())) return;
  return { evidenceBytes: retainedBytes, get parts() { return receipts.slice(); }, current };
}

/** 🧩️ Requires exactly one corroborated part for every assembly drawable. */
export function* corroborateAssembly(root: THREE.Object3D, parts: readonly AssemblyPart[], placement: "rigid" | "scaled-box" = "rigid", maximumBytes = MAX_ASSEMBLY_EVIDENCE_BYTES): Generator<void, AssemblyCorroboration | undefined> {
  return yield* captureAssembly(root, parts, placement, maximumBytes);
}

/** 📦️ Captures box frames for the shared-frame difference gate. */
export function* corroborateBoxDifferenceAssembly(root: THREE.Object3D, parts: readonly AssemblyPart[], maximumBytes = MAX_ASSEMBLY_EVIDENCE_BYTES): Generator<void, AssemblyCorroboration | undefined> {
  return yield* captureAssembly(root, parts, "box-difference", maximumBytes);
}

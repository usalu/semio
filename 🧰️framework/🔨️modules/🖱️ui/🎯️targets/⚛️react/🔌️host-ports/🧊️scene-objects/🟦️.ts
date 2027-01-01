import { Group, type BufferGeometry, type InstancedMesh, type Line, type Material, type Mesh, type Object3D, type SkinnedMesh, type Texture } from "three";

/** 📐️ Converts the GLB attachment basis by an exact quarter turn and keeps it independent of the source placement. */
export function iconGlbAttachmentFrame(scene: Object3D): Group {
  const frame = new Group();
  frame.matrixAutoUpdate = false;
  frame.matrix.set(
    1, 0, 0, 0,
    0, 0, -1, 0,
    0, 1, 0, 0,
    0, 0, 0, 1,
  );
  frame.add(scene);
  return frame;
}

/** 🔺️ Recognizes Three mesh objects using their class marker. */
export function isIconMesh(object: Object3D): object is Mesh {
  return "isMesh" in object && object.isMesh === true;
}

/** 🪢️ Recognizes Three line objects and line segments. */
export function isIconLine(object: Object3D): object is Line {
  return "isLine" in object && object.isLine === true;
}

/** 🧬️ Recognizes instances whose bounds must account for per-instance transforms. */
export function isIconInstancedMesh(object: Object3D): object is InstancedMesh {
  return "isInstancedMesh" in object && object.isInstancedMesh === true;
}

/** 🦴️ Recognizes a mesh whose vertices follow a skeleton. */
export function isIconSkinnedMesh(object: Object3D): object is SkinnedMesh {
  return "isSkinnedMesh" in object && object.isSkinnedMesh === true;
}

/** 🔍️ Selects a single static mesh whose untextured material can be reapplied to a generated solid. */
export function* analyticCutMesh(root: Object3D, frame: Object3D): Generator<void, { object: Mesh; material: Material } | undefined> {
  const pending = [root];
  let mesh: Mesh | undefined;
  while (pending.length) {
    yield;
    const node = pending.pop()!;
    if (!node.visible) continue;
    for (const child of node.children) pending.push(child);
    if (isIconLine(node) || isIconInstancedMesh(node) || isIconSkinnedMesh(node)) return;
    if (!isIconMesh(node)) continue;
    if (mesh || node.morphTargetInfluences?.length) return;
    mesh = node;
  }
  if (!mesh || Array.isArray(mesh.material) || !mesh.material.visible || !mesh.matrixWorld.equals(frame.matrixWorld)) return;
  const material = mesh.material;
  if (Object.values(material).some(value => value && typeof value === "object" && (value as Texture).isTexture)
    || material.vertexColors) return;
  return { object: mesh, material };
}

/** 📸️ Captures bounded positions, indices and draw ranges for an exact display custody check. */
export function snapshotMesh(geometry: BufferGeometry, maximumBytes: number): { current(): boolean; bytes: number } | undefined {
  const position = geometry.getAttribute("position"), index = geometry.getIndex();
  if (!position || !(position.array.buffer instanceof ArrayBuffer) || index && !(index.array.buffer instanceof ArrayBuffer)) return;
  const originalPosition = position.array, originalIndex = index?.array;
  if (originalPosition.byteLength + (originalIndex?.byteLength ?? 0) > maximumBytes) return;
  const view = (array: ArrayLike<number> & { buffer: ArrayBufferLike; byteOffset: number; byteLength: number }) =>
    new Uint8Array(array.buffer, array.byteOffset, array.byteLength);
  const positionView = view(originalPosition), indexView = originalIndex && view(originalIndex);
  const positions = positionView.slice(), indices = indexView?.slice();
  const groups = JSON.stringify(geometry.groups), start = geometry.drawRange.start, count = geometry.drawRange.count;
  const positionSize = position.itemSize, positionCount = position.count, positionNormalized = position.normalized;
  const indexSize = index?.itemSize, indexCount = index?.count, indexNormalized = index?.normalized;
  const data = "data" in position ? position.data : undefined;
  const stride = data?.stride, offset = "offset" in position ? position.offset : undefined;
  return { bytes: positions.length + (indices?.length ?? 0), current: () =>
    geometry.getAttribute("position") === position && position.array === originalPosition && geometry.getIndex() === index && index?.array === originalIndex
    && position.itemSize === positionSize && position.count === positionCount && position.normalized === positionNormalized
    && (!("data" in position) || position.data === data && data?.stride === stride && position.offset === offset)
    && index?.itemSize === indexSize && index?.count === indexCount && index?.normalized === indexNormalized
    && geometry.drawRange.start === start && geometry.drawRange.count === count && JSON.stringify(geometry.groups) === groups
    && sameBytes(positionView, positions) && (!indexView || !!indices && sameBytes(indexView, indices)) };
}

function sameBytes(left: Uint8Array, right: Uint8Array): boolean {
  if (left.byteLength !== right.byteLength) return false;
  for (let index = 0; index < left.length; index++) if (left[index] !== right[index]) return false;
  return true;
}

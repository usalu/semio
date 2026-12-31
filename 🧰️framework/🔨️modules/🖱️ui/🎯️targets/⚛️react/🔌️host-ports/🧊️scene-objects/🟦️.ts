import { Group, type InstancedMesh, type Line, type Material, type Mesh, type Object3D, type SkinnedMesh, type Texture } from "three";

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

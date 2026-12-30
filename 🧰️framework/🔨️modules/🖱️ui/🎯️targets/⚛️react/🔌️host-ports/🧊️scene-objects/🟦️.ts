import type { InstancedMesh, Line, Mesh, Object3D, SkinnedMesh } from "three";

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

import { InstancedMesh, Mesh, type MeshBasicMaterial } from "@semio-tech/ui-react";

/** 🔁️ Keeps the stencil pass on the source's active instances and shared transform buffer. */
export function syncWorld3dSectionStencilPass(solid: Mesh, pass: Mesh): void {
  if (!(solid as InstancedMesh).isInstancedMesh || !(pass as InstancedMesh).isInstancedMesh) return;
  const source = solid as InstancedMesh;
  const stencil = pass as InstancedMesh;
  stencil.instanceMatrix = source.instanceMatrix;
  stencil.count = source.count;
}

/** ✂️ Creates one stencil pass as a child of the source solid without duplicating geometry or instance storage. */
export function world3dSectionStencilPass(solid: Mesh, material: MeshBasicMaterial): Mesh {
  if (!(solid as InstancedMesh).isInstancedMesh) return new Mesh(solid.geometry, material);
  const pass = new InstancedMesh(solid.geometry, material, 0);
  pass.frustumCulled = false;
  syncWorld3dSectionStencilPass(solid, pass);
  pass.onBeforeRender = () => syncWorld3dSectionStencilPass(solid, pass);
  return pass;
}

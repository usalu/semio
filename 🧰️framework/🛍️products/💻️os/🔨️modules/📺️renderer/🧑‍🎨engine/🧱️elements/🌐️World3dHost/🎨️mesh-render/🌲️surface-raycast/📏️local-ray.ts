import { Matrix4, type Mesh } from "@semio-tech/ui-react";

type Geometry = InstanceType<typeof Mesh>["geometry"];
type Raycast = InstanceType<typeof Mesh>["raycast"];

/** 🔑️ Names the geometry ranges used to construct a picking hierarchy. */
export function worldRaycastTopology(geometry: Geometry): string {
  return `${geometry.drawRange.start}:${geometry.drawRange.count}|${geometry.groups.map(group => `${group.start}:${group.count}:${group.materialIndex}`).join(",")}`;
}

/** 📏️ Converts a world ray and its distance limits to the mesh local frame. */
export function worldLocalRay(mesh: InstanceType<typeof Mesh>, raycaster: Parameters<Raycast>[0]) {
  const inverse = new Matrix4().copy(mesh.matrixWorld);
  if (inverse.determinant() === 0) return null;
  inverse.invert();
  const { x, y, z } = raycaster.ray.direction;
  const e = inverse.elements;
  const scale = Math.hypot(e[0]! * x + e[4]! * y + e[8]! * z, e[1]! * x + e[5]! * y + e[9]! * z, e[2]! * x + e[6]! * y + e[10]! * z);
  if (!Number.isFinite(scale) || scale === 0) return null;
  return { ray: raycaster.ray.clone().applyMatrix4(inverse), near: raycaster.near * scale, far: raycaster.far * scale };
}

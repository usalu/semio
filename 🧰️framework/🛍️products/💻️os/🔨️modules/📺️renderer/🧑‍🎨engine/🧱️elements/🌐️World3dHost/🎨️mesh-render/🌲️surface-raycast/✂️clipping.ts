import { type Vector3 } from "@semio-tech/ui-react";

/** ✂️ Whether a world-space point survives the material’s local clipping planes. */
export function worldMaterialKeepsPoint(material: { readonly clippingPlanes: readonly { distanceToPoint(point: InstanceType<typeof Vector3>): number }[] | null; readonly clipIntersection: boolean }, point: InstanceType<typeof Vector3>): boolean {
  const planes = material.clippingPlanes;
  if (!planes?.length) return true;
  return material.clipIntersection ? planes.some(plane => plane.distanceToPoint(point) >= 0) : planes.every(plane => plane.distanceToPoint(point) >= 0);
}

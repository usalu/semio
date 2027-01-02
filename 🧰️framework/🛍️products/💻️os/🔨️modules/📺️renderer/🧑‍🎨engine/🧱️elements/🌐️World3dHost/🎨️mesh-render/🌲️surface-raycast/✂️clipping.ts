import { type Vector3 } from "@semio-tech/ui-react";
import { SECTION_CUT_TOLERANCE } from "../../📐️working-plane/🧱️surface/✂️cut-tolerance.ts";

/** ✂️ Whether a world-space point survives the material’s local clipping planes, within the shared section tolerance. */
export function worldMaterialKeepsPoint(material: { readonly clippingPlanes: readonly { distanceToPoint(point: InstanceType<typeof Vector3>): number }[] | null; readonly clipIntersection: boolean }, point: InstanceType<typeof Vector3>): boolean {
  const planes = material.clippingPlanes;
  if (!planes?.length) return true;
  return material.clipIntersection ? planes.some(plane => plane.distanceToPoint(point) >= -SECTION_CUT_TOLERANCE) : planes.every(plane => plane.distanceToPoint(point) >= -SECTION_CUT_TOLERANCE);
}

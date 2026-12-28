/** 🕸️ The wire over a batch: a second instanced draw on the batch's own geometry and matrix buffer that follows its count
 * and is never picked.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | instance-batches}; pinned by `🧪️tests/🕸️batch-overlay`.
 */
import { InstancedMesh, type Material } from "@semio-tech/ui-react";

export function worldInstancedOverlay(batch: InstancedMesh, material: Material): InstancedMesh {
  const wire = new InstancedMesh(batch.geometry, material, batch.instanceMatrix.count);
  wire.instanceMatrix = batch.instanceMatrix;
  Object.defineProperty(wire, "count", { get: () => batch.count, set: () => {} });
  wire.frustumCulled = false;
  wire.renderOrder = 2;
  wire.raycast = () => {};
  return wire;
}

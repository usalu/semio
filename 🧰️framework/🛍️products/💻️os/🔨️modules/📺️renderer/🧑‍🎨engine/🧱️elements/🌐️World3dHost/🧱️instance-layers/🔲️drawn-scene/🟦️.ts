/** 🔲️ Resolves the drawn instance-root matrices used by marquee selection. */
import type { Group } from "@semio-tech/ui-react";
import type { WorldInstanceRecord, WorldMeshRecord } from "../../🔭️scene-schema/🟦️.ts";
import { worldDrawnScene as posedScene } from "../../🎞️rig/🔲️drawn/🟦️.ts";

/** 🎯️ Uses the live root for individually drawn instances; batch-only records retain their scene pose. */
export function worldDrawnScene(group: Group | null, instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[]) {
  const posed = posedScene(group, instances, meshes);
  if (!group) return posed;
  group.updateWorldMatrix(true, true);
  const roots = new Map<string, readonly number[] | null>();
  group.traverse((node) => {
    const id = node.userData.world3dInstanceId;
    if (node.userData.world3dInstanceRoot !== true || typeof id !== "string") return;
    roots.set(id, roots.has(id) ? null : node.matrixWorld.toArray());
  });
  return {
    instances: posed.instances.map((instance) => {
      const matrix = roots.get(instance.id);
      return matrix ? { ...instance, matrix } : instance;
    }),
    meshes: posed.meshes,
  };
}

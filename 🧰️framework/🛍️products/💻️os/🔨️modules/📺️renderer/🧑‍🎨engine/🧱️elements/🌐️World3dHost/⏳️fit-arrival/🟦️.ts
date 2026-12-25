/** ⏳️ When the auto-fit of a 3D world is owed while its shapes are still arriving: once, on the whole document; where
 * the whole takes longer than the patience, or never comes, first on what is there and once more on the whole. A camera
 * the user has moved is never taken. The extent is read from the delivered meshes and recorded GLB corners, so it does
 * not depend on what is mounted.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | World3dHost}. */
import { GLB_MESH_LOCAL_BOUNDS } from "../🎨️mesh-render/🪟️glb-bounds-and-styling/🟦️.ts";
import { world3dAutoFitOwed, type WorldInstanceRecord, type WorldMeshRecord } from "../🔭️scene-schema/🟦️.ts";
import { worldFitBoundsV1, type WorldBoundsV1 } from "../🔍️view-fit/🟦️.ts";

/** ⏱️ How long a fit waits for the whole document before it frames what has arrived. */
export const WORLD_AUTO_FIT_PATIENCE_MS = 1500;

export type WorldAutoFitPhaseV1 = "partial" | "whole";

/** 🧾️ The fit keys already framed on the whole and on a part, and since when the whole has been awaited. */
export type WorldAutoFitMemoryV1 = { readonly whole: string; readonly partial: string; readonly waitingSince: number | null };

export const WORLD_AUTO_FIT_UNFITTED_V1: WorldAutoFitMemoryV1 = { whole: "", partial: "", waitingSince: null };

type RecordedCorners = ReadonlyMap<string, readonly (readonly [number, number, number])[]>;

/** 📐️ The vertices a delivered mesh spans; `undefined` while its content or GLB is still on the way. */
function arrivedPositions(mesh: WorldMeshRecord, recorded: RecordedCorners): number[] | undefined {
  if (mesh.data) return mesh.data.positions.length ? mesh.data.positions : (mesh.data.edgePositions ?? []);
  if (mesh.url) return recorded.get(mesh.url)?.flat();
  return mesh.content ? undefined : [];
}

/** 🧩️ Whether every shape the instances name is here. */
export function worldAutoFitWholeV1(instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[], recorded: RecordedCorners = GLB_MESH_LOCAL_BOUNDS): boolean {
  const byId = new Map(meshes.map((mesh) => [mesh.id, mesh]));
  return instances.every((instance) => {
    if (instance.provisional) return true;
    const mesh = byId.get(instance.meshId ?? instance.id);
    return mesh ? arrivedPositions(mesh, recorded) !== undefined : instance.meshId === undefined;
  });
}

/** 📦️ The box around the instances whose shape is here; `null` when there is none, or when an instance has no mesh
 * record at all and only the drawn scene knows its size. */
export function worldAutoFitBoundsV1(instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[], recorded: RecordedCorners = GLB_MESH_LOCAL_BOUNDS): WorldBoundsV1 | null {
  const byId = new Map(meshes.map((mesh) => [mesh.id, mesh]));
  const shapes = new Map<string, WorldMeshRecord>();
  const arrived: WorldInstanceRecord[] = [];
  for (const instance of instances) {
    if (instance.provisional) continue;
    const meshId = instance.meshId ?? instance.id;
    const mesh = byId.get(meshId);
    if (!mesh) {
      if (instance.meshId === undefined) return null;
      continue;
    }
    const positions = arrivedPositions(mesh, recorded);
    if (!positions) continue;
    shapes.set(meshId, { id: meshId, data: { positions, normals: [], indices: [] } });
    arrived.push({ ...instance, meshId });
  }
  return worldFitBoundsV1(arrived, [...shapes.values()], null);
}

/** 🎯️ Which framing is owed now, with the memory carried on. */
export function worldAutoFitDueV1(memory: WorldAutoFitMemoryV1, fitKey: string, userMoved: boolean, whole: () => boolean, nowMs: number): { readonly phase: WorldAutoFitPhaseV1 | null; readonly memory: WorldAutoFitMemoryV1 } {
  if (!world3dAutoFitOwed(memory.whole, fitKey, userMoved)) return { phase: null, memory: { ...memory, waitingSince: null } };
  if (whole()) return { phase: "whole", memory };
  const waitingSince = memory.waitingSince ?? nowMs;
  const patienceSpent = memory.partial !== fitKey && nowMs - waitingSince >= WORLD_AUTO_FIT_PATIENCE_MS;
  return { phase: patienceSpent ? "partial" : null, memory: { ...memory, waitingSince } };
}

/** ✅️ The memory after a framing was applied. */
export function worldAutoFitAppliedV1(memory: WorldAutoFitMemoryV1, fitKey: string, phase: WorldAutoFitPhaseV1): WorldAutoFitMemoryV1 {
  return phase === "whole" ? { whole: fitKey, partial: "", waitingSince: null } : { ...memory, partial: fitKey };
}

/** ⏳️ When the auto-fit of a 3D world is owed while its shapes are still arriving: once, on the whole document; where
 * the whole takes longer than the patience, or never comes, first on what is there and once more on the whole. A camera
 * the user has moved is never taken. The extent is read from the delivered meshes and recorded GLB corners, so it does
 * not depend on what is mounted.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | World3dHost}. */
import { fnv1aHex } from "../../🔌️PluginRuntime/🪝️wire-codec/🟦️.ts";
import { GLB_MESH_LOCAL_BOUNDS } from "../🎨️mesh-render/🪟️glb-bounds-and-styling/🟦️.ts";
import { world3dAutoFitOwed, type WorldFloatBuffer, type WorldInstanceRecord, type WorldMeshRecord } from "../🔭️scene-schema/🟦️.ts";
import type { WorldSceneContentBounds } from "@semio-tech/framework/infinite/world/r3f";
import { worldFitBoundsV1, type WorldBoundsV1 } from "../🔍️view-fit/🟦️.ts";

/** ⏱️ How long a fit waits for the whole document before it frames what has arrived. */
export const WORLD_AUTO_FIT_PATIENCE_MS = 1500;

export type WorldAutoFitPhaseV1 = "partial" | "whole";

/** 🧾️ The fit keys already framed on the whole and on a part, and since when the whole has been awaited. */
export type WorldAutoFitMemoryV1 = { readonly whole: string; readonly partial: string; readonly waiting: { readonly key: string; readonly since: number } | null };

export const WORLD_AUTO_FIT_UNFITTED_V1: WorldAutoFitMemoryV1 = { whole: "", partial: "", waiting: null };

type RecordedCorners = ReadonlyMap<string, readonly (readonly [number, number, number])[]>;

/** 🧬️ Names the shapes a view shows, whatever order they come in; `null` for an empty view. */
export function worldFramedContentV1(instances: readonly WorldInstanceRecord[]): string | null {
  const shapes = instances.map((instance) => `${instance.id} ${instance.meshId ?? ""}`).sort();
  return shapes.length ? fnv1aHex(new TextEncoder().encode(shapes.join("\n"))) : null;
}

/** 📐️ The vertices a delivered mesh spans; `undefined` while its content or GLB is still on the way. */
function arrivedPositions(mesh: WorldMeshRecord, recorded: RecordedCorners): WorldFloatBuffer | undefined {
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
    shapes.set(meshId, mesh.data ? mesh : { id: meshId, data: { positions, normals: [], indices: [] } });
    arrived.push({ ...instance, meshId });
  }
  return worldFitBoundsV1(arrived, [...shapes.values()], null);
}

/** 📐️ The content a projection pane frames. Shapes that all sit at one place carry their extent in their geometry, so the
 * places alone would frame a point; every other scene keeps the box of its places. */
export function worldShapedContentBoundsV1(places: WorldSceneContentBounds | null, instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[], recorded: RecordedCorners = GLB_MESH_LOCAL_BOUNDS): WorldSceneContentBounds | null {
  const place = (instance: WorldInstanceRecord) => (instance.position ?? [instance.x ?? 0, instance.y ?? 0, instance.z ?? 0]).join(",");
  if (!places || instances.length === 0 || instances.some((instance) => place(instance) !== place(instances[0]!))) return places;
  const shapes = worldAutoFitBoundsV1(instances, meshes, recorded);
  if (!shapes) return places;
  const referenced = places.halfExtent.some((half) => half > 0.5);
  const low = shapes[0].map((value, axis) => (referenced ? Math.min(value, places.center[axis]! - places.halfExtent[axis]!) : value));
  const high = shapes[1].map((value, axis) => (referenced ? Math.max(value, places.center[axis]! + places.halfExtent[axis]!) : value));
  return { center: [0, 1, 2].map((axis) => (low[axis]! + high[axis]!) / 2) as [number, number, number], halfExtent: [0, 1, 2].map((axis) => Math.max((high[axis]! - low[axis]!) / 2, 0.5)) as [number, number, number] };
}

/** 🎯️ Which framing is owed now, with the memory carried on. */
export function worldAutoFitDueV1(memory: WorldAutoFitMemoryV1, fitKey: string, userMoved: boolean, whole: () => boolean, nowMs: number): { readonly phase: WorldAutoFitPhaseV1 | null; readonly memory: WorldAutoFitMemoryV1 } {
  if (!world3dAutoFitOwed(memory.whole, fitKey, userMoved)) return { phase: null, memory: { ...memory, waiting: null } };
  if (whole()) return { phase: "whole", memory };
  const waiting = memory.waiting?.key === fitKey ? memory.waiting : { key: fitKey, since: nowMs };
  const patienceSpent = memory.partial !== fitKey && nowMs - waiting.since >= WORLD_AUTO_FIT_PATIENCE_MS;
  return { phase: patienceSpent ? "partial" : null, memory: { ...memory, waiting } };
}

/** 🫙️ A view whose shapes were all taken away frames the next ones like a first opening. */
export function worldAutoFitAfterEmptyingV1(memory: WorldAutoFitMemoryV1, held: number, count: number): WorldAutoFitMemoryV1 {
  return held > 0 && count === 0 ? WORLD_AUTO_FIT_UNFITTED_V1 : memory;
}

/** ✅️ The memory after a framing was applied. */
export function worldAutoFitAppliedV1(memory: WorldAutoFitMemoryV1, fitKey: string, phase: WorldAutoFitPhaseV1): WorldAutoFitMemoryV1 {
  return phase === "whole" ? { whole: fitKey, partial: "", waiting: null } : { ...memory, partial: fitKey };
}

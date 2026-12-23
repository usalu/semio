/** 🔍️ Zoom to everything and to the selection in a 3D world: the bounds come from the meshes the host holds, the camera flies there briefly, at once under reduced motion. */
import type { WorldInstanceRecord, WorldMeshRecord } from "../🔭️scene-schema/🟦️.ts";

export type WorldBoundsV1 = readonly [readonly [number, number, number], readonly [number, number, number]];

/** ⏱️ How long the camera flies to a fit. */
export const WORLD_VIEW_FIT_MS = 200;

/** 📦️ The box around the instances named by `ids` (all of them when `null`), from each mesh's vertices under the instance's scale, rotation and place; an instance without vertices counts as its place. */
export function worldFitBoundsV1(instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[], ids: ReadonlySet<string> | null): WorldBoundsV1 | null {
  const byId = new Map(meshes.map((mesh) => [mesh.id, mesh.data?.positions]));
  const minimum: [number, number, number] = [Infinity, Infinity, Infinity];
  const maximum: [number, number, number] = [-Infinity, -Infinity, -Infinity];
  for (const instance of instances) {
    if (instance.provisional || (ids && !ids.has(instance.id) && !(instance.interactionId && ids.has(instance.interactionId)))) continue;
    const place = instance.position ?? [instance.x ?? 0, instance.y ?? 0, instance.z ?? 0];
    const [sx, sy, sz] = instance.scale ?? [1, 1, 1];
    const [qx, qy, qz, qw] = instance.rotation ?? [0, 0, 0, 1];
    const vertices = (instance.meshId && byId.get(instance.meshId)) || [0, 0, 0];
    for (let at = 0; at + 2 < vertices.length; at += 3) {
      const x = vertices[at]! * sx;
      const y = vertices[at + 1]! * sy;
      const z = vertices[at + 2]! * sz;
      const tx = 2 * (qy * z - qz * y);
      const ty = 2 * (qz * x - qx * z);
      const tz = 2 * (qx * y - qy * x);
      const point = [x + qw * tx + qy * tz - qz * ty + place[0], y + qw * ty + qz * tx - qx * tz + place[1], z + qw * tz + qx * ty - qy * tx + place[2]];
      for (let axis = 0; axis < 3; axis++) {
        minimum[axis] = Math.min(minimum[axis]!, point[axis]!);
        maximum[axis] = Math.max(maximum[axis]!, point[axis]!);
      }
    }
  }
  return minimum[0] <= maximum[0] ? [minimum, maximum] : null;
}

/** 🛫️ The eased share of a flight that has run `elapsed` ms; `1` at once under reduced motion. */
export function worldViewFitShareV1(elapsed: number, reducedMotion: boolean): number {
  const share = reducedMotion ? 1 : Math.min(Math.max(elapsed / WORLD_VIEW_FIT_MS, 0), 1);
  return share * share * (3 - 2 * share);
}

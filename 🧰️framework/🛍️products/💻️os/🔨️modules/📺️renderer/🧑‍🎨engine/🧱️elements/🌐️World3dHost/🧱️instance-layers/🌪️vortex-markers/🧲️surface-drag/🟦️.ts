/** 🧲️ Dragging a marker over the mesh surface: where the pointer's ray meets it, how the markers preview it and what the release dispatches. */
import { Ray } from "three";
import { Matrix4, Vector3, type BufferGeometry, type Mesh, type Object3D, type ThreePlane } from "@semio-tech/ui-react";
import { raycastWorldSurfaceIndexV1, worldAffineLocalRayV1, worldSurfaceIndexV1, type WorldTrianglesV1 } from "../../../🎨️mesh-render/🌲️surface-raycast/🍰️sliced-index/🟦️.ts";
import { worldInstanceCandidates } from "../../../🎨️mesh-render/🌲️surface-raycast/🟦️.ts";
import { SECTION_CUT_TOLERANCE } from "../../../📐️working-plane/🧱️surface/✂️cut-tolerance.ts";
import type { WorldVortexRecord } from "../../../🔭️scene-schema/🟦️.ts";

export type WorldMarkerSurfaceHitV1 = { readonly position: readonly [number, number, number]; readonly normal: readonly [number, number, number]; readonly objectId: string };

export type WorldMarkerSurfaceDragV1 = { readonly marker: WorldVortexRecord; readonly hit: WorldMarkerSurfaceHitV1 };

/** 💬️ What the pane says while the dragged marker's surface is being indexed. */
export const WORLD_MARKER_SURFACE_LABELS_V1 = {
  preparing: { en: "Preparing the surface", de: "Fläche wird vorbereitet" },
  cancel: { en: "Cancel", de: "Abbrechen" },
} as const;

export type WorldMarkerSurfaceReadV1 = {
  readonly hit: WorldMarkerSurfaceHitV1 | null;
  /** ⏳️ The share of the indexes built under the drawn surfaces; `1` when the hit is final. */
  readonly share: number;
  readonly ready: () => Promise<unknown>;
};

/** 🔢️ The three-component positions and the corner list of a drawn geometry, read in place when its buffers are plain. */
function drawnTriangles(geometry: BufferGeometry): WorldTrianglesV1 {
  const position = geometry.getAttribute("position");
  const plain = !("isInterleavedBufferAttribute" in position) && !position.normalized && position.itemSize === 3;
  let positions: ArrayLike<number> = position.array;
  if (!plain) {
    const copy = new Float32Array(position.count * 3);
    for (let at = 0; at < position.count; at++) copy.set([position.getX(at), position.getY(at), position.getZ(at)], at * 3);
    positions = copy;
  }
  return { positions, indices: geometry.index?.array ?? null };
}

type DrawnSurface = { readonly mesh: Mesh; readonly matrix: Matrix4; readonly objectId: string };

/** 🔲️ Every mesh an instance root draws that stands for a surface: highlight halos and wide lines are not. */
function drawnSurfaces(root: Object3D, ray: Ray): DrawnSurface[] {
  const found: DrawnSurface[] = [];
  const visit = (node: Object3D, objectId: string, inside: boolean): void => {
    if (!node.visible) return;
    const rooted = node.userData.world3dInstanceRoot === true;
    const id = rooted && typeof node.userData.world3dInstanceId === "string" ? node.userData.world3dInstanceId : objectId;
    const mesh = node as Mesh & { readonly isMesh?: boolean; readonly isLineSegments2?: boolean; readonly isInstancedMesh?: boolean; readonly instanceMatrix?: { readonly array: ArrayLike<number> } };
    if ((inside || rooted) && mesh.isMesh && !mesh.isLineSegments2 && !node.userData.world3dSelectionHalo && mesh.geometry.getAttribute("position")) {
      if (!mesh.isInstancedMesh) found.push({ mesh, matrix: mesh.matrixWorld, objectId: id });
      else for (const at of worldInstanceCandidates(mesh as never, ray)) found.push({ mesh, matrix: new Matrix4().fromArray(mesh.instanceMatrix!.array as number[], at * 16).premultiply(mesh.matrixWorld), objectId: id });
    }
    for (const child of node.children) visit(child, id, inside || rooted);
  };
  visit(root, "", false);
  return found;
}

/** 🎯️ The nearest point of the drawn surfaces under the ray, with the normal of the face that was hit turned toward the viewer. A surface whose index is still being built is not met yet. */
export function worldMarkerSurfaceHitV1(root: Object3D, ray: { readonly origin: Vector3; readonly direction: Vector3 }, cut: ThreePlane | null, signal?: AbortSignal): WorldMarkerSurfaceReadV1 {
  root.updateWorldMatrix(true, true);
  let hit: WorldMarkerSurfaceHitV1 | null = null;
  let nearest = Infinity;
  const shares: number[] = [];
  const waiting: (() => Promise<unknown>)[] = [];
  const world = { origin: [ray.origin.x, ray.origin.y, ray.origin.z], direction: [ray.direction.x, ray.direction.y, ray.direction.z] } as const;
  const sectionPoint = new Vector3();
  const kept = cut ? (distance: number) => distance < nearest && cut.distanceToPoint(sectionPoint.copy(ray.direction).multiplyScalar(distance).add(ray.origin)) >= -SECTION_CUT_TOLERANCE : undefined;
  for (const { mesh, matrix, objectId } of drawnSurfaces(root, new Ray(ray.origin, ray.direction))) {
    const local = worldAffineLocalRayV1(matrix.elements, world);
    if (!local) continue;
    const position = mesh.geometry.getAttribute("position");
    const held = worldSurfaceIndexV1(mesh.geometry, "version" in position ? position.version : position.data.version, () => drawnTriangles(mesh.geometry), signal);
    shares.push(held.share);
    if (!held.index) {
      waiting.push(held.ready);
      continue;
    }
    const found = raycastWorldSurfaceIndexV1(held.index, local, kept);
    if (!found || found.distance >= nearest) continue;
    nearest = found.distance;
    const { positions, indices } = held.index.triangles;
    const [a, b, c] = [0, 1, 2].map((corner) => new Vector3().fromArray(positions as number[], (indices ? indices[found.triangle * 3 + corner]! : found.triangle * 3 + corner) * 3));
    const normal = b!.sub(a!).transformDirection(matrix).cross(c!.sub(a!).transformDirection(matrix)).normalize();
    if (normal.dot(ray.direction) > 0) normal.negate();
    const point = ray.direction.clone().multiplyScalar(nearest).add(ray.origin);
    hit = { position: [point.x, point.y, point.z], normal: [normal.x, normal.y, normal.z], objectId };
  }
  return { hit, share: waiting.length ? shares.reduce((sum, share) => sum + share, 0) / shares.length : 1, ready: () => Promise.all(waiting.map((wait) => wait())) };
}

/** ✋️ Where the marker is shown while the surface is not indexed yet: under the pointer, on the plane facing the viewer through where it was. */
export function worldMarkerFreePointV1(marker: readonly [number, number, number], ray: { readonly origin: Vector3; readonly direction: Vector3 }, forward: Vector3): [number, number, number] | null {
  const slope = ray.direction.dot(forward);
  if (Math.abs(slope) < 1e-9) return null;
  const distance = new Vector3(...marker).sub(ray.origin).dot(forward) / slope;
  if (distance < 0) return null;
  const point = ray.direction.clone().multiplyScalar(distance).add(ray.origin);
  return [point.x, point.y, point.z];
}

/** 👻️ Every copy of the dragged marker moved by the drag, facing along the hit normal. */
export function worldMarkersWithSurfaceDragV1(markers: readonly WorldVortexRecord[], drag: WorldMarkerSurfaceDragV1 | null): readonly WorldVortexRecord[] {
  if (!drag) return markers;
  const delta = [0, 1, 2].map((axis) => drag.hit.position[axis]! - drag.marker.position[axis]!);
  const same = (marker: WorldVortexRecord) => (drag.marker.interactionId === undefined ? marker.fullId === drag.marker.fullId : marker.interactionId === drag.marker.interactionId);
  return markers.map((marker) => (same(marker) ? { ...marker, position: [marker.position[0] + delta[0]!, marker.position[1] + delta[1]!, marker.position[2] + delta[2]!] as const, direction: drag.hit.normal } : marker));
}

/** 📤️ The arguments of the marker's drop action. */
export function worldMarkerDropArgsV1(drag: WorldMarkerSurfaceDragV1, windowId: string | undefined): Record<string, unknown> {
  return { id: drag.marker.interactionId ?? drag.marker.fullId, position: [...drag.hit.position], normal: [...drag.hit.normal], objectId: drag.hit.objectId, ...(windowId === undefined ? {} : { windowId }) };
}

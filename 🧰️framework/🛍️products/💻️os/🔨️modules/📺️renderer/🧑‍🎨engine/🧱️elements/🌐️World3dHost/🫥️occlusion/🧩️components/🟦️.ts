/** 🧩️ The components of one instance a marquee may take when only what the eye sees counts. */
import { Quaternion, Vector3, type ThreeCamera } from "@semio-tech/ui-react";
import { projectWorldPoint } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import { type WorldInstanceRecord, type WorldMeshData } from "../../🔭️scene-schema/🟦️.ts";
import { worldOcclusionV1, type WorldPoint } from "../🟦️.ts";

/** 👁️ `ids` of `mode` (`vertex`, `edge`, `face`) with at least one representative point the eye sees: the vertex, an edge's midpoint, or the centroid of one of a face's triangles. */
export function worldVisibleComponentsV1(instance: WorldInstanceRecord, mesh: WorldMeshData, mode: string, ids: readonly number[], camera: ThreeCamera, rect: DOMRect): readonly number[] {
  const position = (instance.position ?? [instance.x ?? 0, instance.y ?? 0, instance.z ?? 0]) as readonly [number, number, number];
  const scale = (instance.scale ?? [1, 1, 1]) as readonly [number, number, number];
  const rotation = instance.rotation ? new Quaternion(instance.rotation[0], instance.rotation[1], instance.rotation[2], instance.rotation[3]) : null;
  const place = (x: number, y: number, z: number): WorldPoint => {
    const point = new Vector3(x * scale[0], y * scale[1], z * scale[2]);
    if (rotation) point.applyQuaternion(rotation);
    return [point.x + position[0], point.y + position[1], point.z + position[2]];
  };
  const vertex = (index: number) => place(mesh.positions[index * 3]!, mesh.positions[index * 3 + 1]!, mesh.positions[index * 3 + 2]!);
  const middle = (points: readonly WorldPoint[]): WorldPoint => [0, 1, 2].map((axis) => points.reduce((sum, point) => sum + point[axis]!, 0) / points.length) as unknown as WorldPoint;
  const corners = mesh.indices.flatMap((index) => vertex(index));
  const gaze = camera.getWorldDirection(new Vector3());
  const view = (camera as { isOrthographicCamera?: boolean }).isOrthographicCamera ? { direction: [gaze.x, gaze.y, gaze.z] as const } : { eye: [camera.position.x, camera.position.y, camera.position.z] as const };
  const visible = worldOcclusionV1(corners, (point) => {
    const screen = projectWorldPoint(point, [0, 0, 0], camera, rect);
    return [screen.x, screen.y];
  }, [rect.width, rect.height], view);
  const wanted = new Set(ids);
  const seen = new Set<number>();
  const offer = (id: number | undefined, point: () => WorldPoint) => {
    if (id !== undefined && wanted.has(id) && !seen.has(id) && visible(point())) seen.add(id);
  };
  if (mode === "vertex") mesh.vertexIds?.forEach((id, index) => offer(id, () => vertex(index)));
  else if (mode === "edge") {
    const ends = mesh.edgePositions ?? [];
    mesh.edgeIds?.forEach((id, index) => offer(id, () => middle([place(ends[index * 6]!, ends[index * 6 + 1]!, ends[index * 6 + 2]!), place(ends[index * 6 + 3]!, ends[index * 6 + 4]!, ends[index * 6 + 5]!)])));
  } else mesh.faceIds?.forEach((id, triangle) => offer(id, () => middle([0, 1, 2].map((corner) => vertex(mesh.indices[triangle * 3 + corner]!)))));
  return ids.filter((id) => seen.has(id));
}

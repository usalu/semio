/** 🧩️ The components of one instance a marquee may take when only what the eye sees counts. */
import { Vector3, type ThreeCamera } from "@semio-tech/ui-react";
import { projectWorldPoint } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import { worldInstancePoint, type WorldInstanceRecord, type WorldMeshData } from "../../🔭️scene-schema/🟦️.ts";
import { worldOcclusionV1, type WorldPoint } from "../🟦️.ts";

/** 👁️ `ids` of `mode` (`vertex`, `edge`, `face`) with at least one representative point the eye sees: the vertex, an edge's midpoint, or the centroid of one of a face's triangles. */
export function worldVisibleComponentsV1(instance: WorldInstanceRecord, mesh: WorldMeshData, mode: string, ids: readonly number[], camera: ThreeCamera, rect: DOMRect): readonly number[] {
  const place = (x: number, y: number, z: number): WorldPoint => worldInstancePoint(instance, x, y, z);
  const vertex = (index: number) => place(mesh.positions[index * 3]!, mesh.positions[index * 3 + 1]!, mesh.positions[index * 3 + 2]!);
  const middle = (points: readonly WorldPoint[]): WorldPoint => [0, 1, 2].map((axis) => points.reduce((sum, point) => sum + point[axis]!, 0) / points.length) as unknown as WorldPoint;
  const corners: number[] = [];
  for (let at = 0; at < mesh.indices.length; at += 1) corners.push(...vertex(mesh.indices[at]!));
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

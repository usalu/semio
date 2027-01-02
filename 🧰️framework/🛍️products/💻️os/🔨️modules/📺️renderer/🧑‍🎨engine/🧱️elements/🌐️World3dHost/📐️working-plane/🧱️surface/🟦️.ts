import { Matrix4, Quaternion, Vector3, type ThreePlane } from "@semio-tech/ui-react";
import { raycastWorldSurfaceIndexV1, raycastWorldTrianglesV1, worldAffineLocalRayV1, worldRayMeetsBoundsV1, worldSurfaceIndexV1, worldTriangleCountV1, type WorldRayV1 } from "../../🎨️mesh-render/🌲️surface-raycast/🍰️sliced-index/🟦️.ts";
import { WORLD_BVH_TRIANGLES } from "../../🎨️mesh-render/🌲️surface-raycast/🟦️.ts";
import { worldInstancePoint, type WorldInstanceRecord, type WorldMeshRecord } from "../../🔭️scene-schema/🟦️.ts";
import { SECTION_CUT_TOLERANCE } from "./✂️cut-tolerance.ts";

/** 📍️ Transforms a mesh-local point into its instance world position. */
export function instancePlacer(instance: WorldInstanceRecord, fallback: readonly [number, number, number] = [0, 0, 0]): (point: readonly [number, number, number]) => Vector3 {
  if (instance.matrix) return (point) => new Vector3(...worldInstancePoint(instance, point[0], point[1], point[2]));
  const position = new Vector3(...((instance.position ?? fallback) as [number, number, number]));
  const scale = new Vector3(...((instance.scale ?? [1, 1, 1]) as [number, number, number]));
  const rotation = instance.rotation ? new Quaternion(instance.rotation[0], instance.rotation[1], instance.rotation[2], instance.rotation[3]) : new Quaternion();
  return (point) => new Vector3(...(point as [number, number, number])).multiply(scale).applyQuaternion(rotation).add(position);
}

/** 📏️ Intersects a ray with either face of a triangle. */
export function rayTriangleDistance(origin: Vector3, direction: Vector3, a: Vector3, b: Vector3, c: Vector3): number | null {
  const ab = b.clone().sub(a), ac = c.clone().sub(a), across = direction.clone().cross(ac), spread = ab.dot(across);
  if (Math.abs(spread) < 1e-12) return null;
  const from = origin.clone().sub(a), u = from.dot(across) / spread, beside = from.cross(ab), v = direction.dot(beside) / spread;
  if (u < 0 || v < 0 || u + v > 1) return null;
  const distance = ac.dot(beside) / spread;
  return distance > 0 ? distance : null;
}

/** 🎯️ Finds the nearest visible triangle of the supplied instances. */
export function raycastSurfaceHit(ray: { origin: Vector3; direction: Vector3 }, instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[], cut: ThreePlane | null): { id: string; distance: number; normal: [number, number, number] } | null {
  const meshById = new Map(meshes.map((mesh) => [mesh.id, mesh]));
  let nearest = Infinity, id: string | null = null, facing = new Vector3();
  const sectionPoint = new Vector3();
  const matrix = new Matrix4();
  const position = new Vector3();
  const scale = new Vector3();
  const rotation = new Quaternion();
  const worldRay: WorldRayV1 = {
    origin: [ray.origin.x, ray.origin.y, ray.origin.z],
    direction: [ray.direction.x, ray.direction.y, ray.direction.z],
  };
  const keep = (distance: number) => distance < nearest && (!cut || cut.distanceToPoint(sectionPoint.copy(ray.direction).multiplyScalar(distance).add(ray.origin)) >= -SECTION_CUT_TOLERANCE);
  instances.forEach((instance, index) => {
    const mesh = meshById.get(instance.meshId ?? instance.id);
    const data = mesh?.data;
    const mode = mesh?.mode ?? data?.mode ?? "triangles";
    if (instance.disabled || instance.provisional || mode !== "triangles" || !data?.positions.length) return;
    if (instance.matrix) {
      matrix.fromArray(instance.matrix);
    } else {
      if (instance.position) position.fromArray(instance.position);
      else position.set(instance.x ?? index, instance.y ?? 0, instance.z ?? 0);
      if (instance.rotation) rotation.fromArray(instance.rotation);
      else rotation.identity();
      if (instance.scale) scale.fromArray(instance.scale);
      else scale.set(1, 1, 1);
      matrix.compose(position, rotation, scale);
    }
    const local = worldAffineLocalRayV1(matrix.elements, worldRay);
    const triangles = { positions: data.positions, indices: data.indices.length ? data.indices : null };
    if (local) {
      const state = worldTriangleCountV1(triangles) < WORLD_BVH_TRIANGLES ? null : worldSurfaceIndexV1(data, 0, () => triangles);
      if (state?.root && !worldRayMeetsBoundsV1(state.root, local, nearest)) return;
      const found = state?.index ? raycastWorldSurfaceIndexV1(state.index, local, keep) : raycastWorldTrianglesV1(triangles, local, keep);
      if (!found) return;
      nearest = found.distance;
      id = instance.id;
      const at = (corner: number) => (data.indices.length ? data.indices[found.triangle * 3 + corner]! : found.triangle * 3 + corner) * 3;
      const first = at(0), second = at(1), third = at(2), e = matrix.elements;
      const edge = (from: number) => {
        const x = data.positions[from]! - data.positions[first]!, y = data.positions[from + 1]! - data.positions[first + 1]!, z = data.positions[from + 2]! - data.positions[first + 2]!;
        return new Vector3(e[0]! * x + e[4]! * y + e[8]! * z, e[1]! * x + e[5]! * y + e[9]! * z, e[2]! * x + e[6]! * y + e[10]! * z);
      };
      facing = edge(second).cross(edge(third)).normalize();
      if (facing.dot(ray.direction) > 0) facing.negate();
      return;
    }
    const place = instancePlacer(instance, [instance.x ?? index, instance.y ?? 0, instance.z ?? 0]);
    const count = data.indices.length || data.positions.length / 3;
    const corner = (at: number): Vector3 => {
      const from = (data.indices.length ? data.indices[at]! : at) * 3;
      return place([data.positions[from]!, data.positions[from + 1]!, data.positions[from + 2]!]);
    };
    for (let at = 0; at + 2 < count; at += 3) {
      const distance = rayTriangleDistance(ray.origin, ray.direction, corner(at), corner(at + 1), corner(at + 2));
      if (distance === null || !keep(distance)) continue;
      nearest = distance;
      id = instance.id;
      facing = corner(at + 1).sub(corner(at)).cross(corner(at + 2).sub(corner(at))).normalize();
      if (facing.dot(ray.direction) > 0) facing.negate();
    }
  });
  return id === null ? null : { id, distance: nearest, normal: [facing.x, facing.y, facing.z] };
}

/** 📍️ Returns the nearest visible surface point along the supplied ray. */
export function raycastSurfaces(ray: { origin: Vector3; direction: Vector3 }, instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[], cut: ThreePlane | null): [number, number, number] | null {
  const hit = raycastSurfaceHit(ray, instances, meshes, cut);
  if (!hit) return null;
  const point = ray.direction.clone().multiplyScalar(hit.distance).add(ray.origin);
  return [point.x, point.y, point.z];
}

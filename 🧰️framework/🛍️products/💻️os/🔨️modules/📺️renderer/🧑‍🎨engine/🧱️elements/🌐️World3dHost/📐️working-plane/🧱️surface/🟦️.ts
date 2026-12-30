import { Matrix4, Quaternion, Vector3, type ThreePlane } from "@semio-tech/ui-react";
import { raycastWorldSurfaceIndexV1, worldSurfaceIndexV1, worldTriangleCountV1 } from "../../🎨️mesh-render/🌲️surface-raycast/🍰️sliced-index/🟦️.ts";
import { WORLD_BVH_TRIANGLES } from "../../🎨️mesh-render/🌲️surface-raycast/🟦️.ts";
import { worldInstancePoint, type WorldInstanceRecord, type WorldMeshRecord } from "../../🔭️scene-schema/🟦️.ts";

export const SECTION_CUT_TOLERANCE = 1e-6;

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
  instances.forEach((instance, index) => {
    const data = meshById.get(instance.meshId ?? instance.id)?.data;
    if (instance.disabled || instance.provisional || !data?.positions.length) return;
    const place = instancePlacer(instance, [instance.x ?? index, instance.y ?? 0, instance.z ?? 0]);
    const triangles = { positions: data.positions, indices: data.indices.length ? data.indices : null };
    const indexed = worldTriangleCountV1(triangles) < WORLD_BVH_TRIANGLES ? null : worldSurfaceIndexV1(data.positions, 0, () => triangles).index;
    if (indexed) {
      const origin = place([0, 0, 0]);
      const axes = [place([1, 0, 0]), place([0, 1, 0]), place([0, 0, 1])].map((axis) => axis.sub(origin));
      const inverse = new Matrix4().makeBasis(axes[0]!, axes[1]!, axes[2]!).setPosition(origin).invert();
      const from = ray.origin.clone().applyMatrix4(inverse);
      const along = ray.origin.clone().add(ray.direction).applyMatrix4(inverse).sub(from);
      const found = raycastWorldSurfaceIndexV1(indexed, { origin: [from.x, from.y, from.z], direction: [along.x, along.y, along.z] }, (distance) => distance < nearest && (!cut || cut.distanceToPoint(ray.direction.clone().multiplyScalar(distance).add(ray.origin)) >= -SECTION_CUT_TOLERANCE));
      if (!found) return;
      nearest = found.distance;
      id = instance.id;
      const [a, b, c] = [0, 1, 2].map((corner) => place([0, 1, 2].map((axis) => data.positions[(data.indices.length ? data.indices[found.triangle * 3 + corner]! : found.triangle * 3 + corner) * 3 + axis]!) as [number, number, number]));
      facing = b!.sub(a!).cross(c!.sub(a!)).normalize();
      if (facing.dot(ray.direction) > 0) facing.negate();
      return;
    }
    const count = data.indices.length || data.positions.length / 3;
    const corner = (at: number): Vector3 => {
      const from = (data.indices.length ? data.indices[at]! : at) * 3;
      return place([data.positions[from]!, data.positions[from + 1]!, data.positions[from + 2]!]);
    };
    for (let at = 0; at + 2 < count; at += 3) {
      const distance = rayTriangleDistance(ray.origin, ray.direction, corner(at), corner(at + 1), corner(at + 2));
      if (distance === null || distance >= nearest) continue;
      if (cut && cut.distanceToPoint(ray.direction.clone().multiplyScalar(distance).add(ray.origin)) < -SECTION_CUT_TOLERANCE) continue;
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

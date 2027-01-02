import { Box3, Matrix4, Raycaster, Vector2, Vector3, type Camera } from "three";

export type Surface = {
  readonly bounds: Box3 | null;
  readonly matrixWorld: Matrix4;
  readonly pending: () => boolean;
  readonly current: () => boolean;
};

export function pendingSurfacePreflight(surfaces: readonly Surface[], camera: Camera, x: number, y: number, width: number, height: number, near: number, far: number): number | null {
  if (!surfaces.some(surface => surface.pending())) return null;
  if (![x, y, width, height, near, far].every(Number.isFinite) || width <= 0 || height <= 0 || near < 0 || far < near) return near;
  const raycaster = new Raycaster();
  raycaster.setFromCamera(new Vector2(x / width * 2 - 1, 1 - y / height * 2), camera);
  const ray = raycaster.ray;
  if (![...ray.origin.toArray(), ...ray.direction.toArray()].every(Number.isFinite) || ray.direction.lengthSq() === 0) return near;
  let lower = Infinity;
  for (const surface of surfaces) {
    if (!surface.pending()) continue;
    if (!surface.current() || !surface.bounds || surface.bounds.isEmpty() || !surface.matrixWorld.elements.every(Number.isFinite)) return near;
    const world = surface.bounds.clone().applyMatrix4(surface.matrixWorld);
    if (![...world.min.toArray(), ...world.max.toArray()].every(Number.isFinite)) return near;
    if (world.containsPoint(ray.origin)) { lower = Math.min(lower, near); continue; }
    const hit = ray.intersectBox(world, new Vector3());
    if (hit) {
      const distance = hit.distanceTo(ray.origin);
      if (distance <= far) lower = Math.min(lower, Math.max(near, distance));
    }
  }
  return Number.isFinite(lower) ? lower : null;
}

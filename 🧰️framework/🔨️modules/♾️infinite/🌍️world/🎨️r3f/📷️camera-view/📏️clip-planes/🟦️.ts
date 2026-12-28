/** 📏️ Keeps orbit frusta stable within distance bands and tracks which renderer operation owns each view. */
export const WORLD_ORBIT_CAMERA_NEAR = 0.01;
const WORLD_ORBIT_NEAR_REFERENCE_EXPONENT = 3;
const cameraOwners = {
  "file-camera": new WeakSet<object>(),
  "projection-transition": new WeakSet<object>(),
};
type WorldCameraOwner = keyof typeof cameraOwners;

/** 📐️ Scales the near plane at whole decades above the reference orbit distance. */
export function adaptiveOrbitCameraNear(distance: number): number {
  if (!Number.isFinite(distance) || distance <= 0) return WORLD_ORBIT_CAMERA_NEAR;
  const band = Math.max(0, Math.floor(Math.log10(distance)) - WORLD_ORBIT_NEAR_REFERENCE_EXPONENT);
  return WORLD_ORBIT_CAMERA_NEAR * 10 ** band;
}

/** 🔐️ Reports whether a file camera or a projection transition owns this frustum. */
export function worldCameraOwned(camera: object): boolean {
  return cameraOwners["file-camera"].has(camera) || cameraOwners["projection-transition"].has(camera);
}

/** 🎬️ Claims or releases only the specified camera operation's frustum ownership. */
export function setWorldCameraOwned(camera: object, owner: WorldCameraOwner, owned: boolean): void {
  if (owned) cameraOwners[owner].add(camera);
  else cameraOwners[owner].delete(camera);
}

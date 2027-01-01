import { BufferGeometry, Line, Light, LoadingManager, Material, Mesh, Points, Skeleton, SkinnedMesh, Texture, type Object3D } from "three";
import { WorldGlbLoader } from "../🧩️glb-surface/🟦️.tsx";
import { applyWorldMaterialOpacityV1 } from "../🎨️mesh-render/🌫️instance-opacity/🟦️.ts";

import { PENDING_WORLD_MESH } from "../../🛠️ShellHelpers/🧊️pending-mesh/🟦️.ts";

type PendingWorldSurface = Readonly<{ scene: Object3D; release(): void }>;

async function waitPendingV1<T>(work: Promise<T>, signal: AbortSignal): Promise<T> {
  let cancel = () => {};
  return new Promise<T>((resolve, reject) => {
    cancel = () => reject(signal.reason);
    signal.addEventListener("abort", cancel, { once: true });
    void work.then(resolve, reject);
    if (signal.aborted) cancel();
  }).finally(() => signal.removeEventListener("abort", cancel));
}

/** 🧊️ Decodes a self-contained mesh into an isolated, noninteractive World surface. */
export async function openPendingWorldSurfaceV1(file: File, signal: AbortSignal): Promise<PendingWorldSurface> {
  signal.throwIfAborted();
  const bytes = await waitPendingV1(file.arrayBuffer(), signal);
  signal.throwIfAborted();
  const manager = new LoadingManager().setURLModifier(url => {
    if (/^(data|blob):/iu.test(url)) return url;
    throw new Error("A pending World mesh cannot load external resources");
  });
  const pending = new WorldGlbLoader(manager).parseAsync(bytes, "")
    .then(result => ownPendingWorldSurfaceV1(result.scene, result.scenes));
  try {
    const surface = await waitPendingV1(pending, signal);
    if (signal.aborted) { surface.release(); signal.throwIfAborted(); }
    return surface;
  } catch (error) {
    void pending.then(surface => surface.release(), () => {}).catch(failure => console.warn("[world] late preview could not be retired", failure));
    throw error;
  }
}

/** 🪶️ Styles the exclusively owned decode and keeps its resources until the preview retires. */
export function ownPendingWorldSurfaceV1(scene: Object3D, scenes: readonly Object3D[]): PendingWorldSurface {
  const geometries = new Set<BufferGeometry>();
  const materials = new Set<Material>();
  const textures = new Set<Texture>();
  const bitmaps = new Set<ImageBitmap>();
  const skeletons = new Set<Skeleton>();
  for (const root of new Set([scene, ...scenes])) root.traverse(object => {
    object.raycast = () => {};
    if (object instanceof SkinnedMesh) skeletons.add(object.skeleton);
    if (object instanceof Light) object.visible = false;
    if (!(object instanceof Mesh || object instanceof Line || object instanceof Points)) return;
    geometries.add(object.geometry);
    for (const material of Array.isArray(object.material) ? object.material : [object.material]) materials.add(material);
  });
  for (const material of materials) {
    applyWorldMaterialOpacityV1(material, 0.48);
    for (const value of Object.values(material)) {
      if (!(value instanceof Texture)) continue;
      textures.add(value);
      if (typeof ImageBitmap !== "undefined" && value.image instanceof ImageBitmap) bitmaps.add(value.image);
    }
  }
  scene.userData[PENDING_WORLD_MESH] = true;
  let active = true;
  return { scene, release() {
    if (!active) return;
    active = false;
    for (const skeleton of skeletons) skeleton.dispose();
    for (const geometry of geometries) geometry.dispose();
    for (const material of materials) material.dispose();
    for (const texture of textures) texture.dispose();
    for (const bitmap of bitmaps) bitmap.close();
  } };
}

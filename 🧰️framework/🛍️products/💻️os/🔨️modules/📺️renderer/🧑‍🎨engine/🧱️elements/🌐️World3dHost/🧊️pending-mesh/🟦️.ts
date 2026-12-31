import { BufferGeometry, Line, Light, LoadingManager, Material, Mesh, Points, Skeleton, SkinnedMesh, Texture, type Object3D } from "three";
import { WorldGlbLoader } from "../🧩️glb-surface/🟦️.tsx";
import { applyWorldMaterialOpacityV1 } from "../🎨️mesh-render/🌫️instance-opacity/🟦️.ts";

import { PENDING_WORLD_MESH } from "../../🛠️ShellHelpers/🧊️pending-mesh/🟦️.ts";

type PendingWorldSurface = Readonly<{ scene: Object3D; release(): void }>;

/** 🧊️ Decodes a self-contained mesh into an isolated, noninteractive World surface. */
export async function openPendingWorldSurfaceV1(file: File, signal: AbortSignal): Promise<PendingWorldSurface> {
  signal.throwIfAborted();
  const bytes = await file.arrayBuffer();
  signal.throwIfAborted();
  const manager = new LoadingManager().setURLModifier(url => {
    if (/^(data|blob):/iu.test(url)) return url;
    throw new Error("A pending World mesh cannot load external resources");
  });
  const result = await new WorldGlbLoader(manager).parseAsync(bytes, "");
  const surface = ownPendingWorldSurfaceV1(result.scene, result.scenes);
  if (signal.aborted) {
    surface.release();
    signal.throwIfAborted();
  }
  return surface;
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

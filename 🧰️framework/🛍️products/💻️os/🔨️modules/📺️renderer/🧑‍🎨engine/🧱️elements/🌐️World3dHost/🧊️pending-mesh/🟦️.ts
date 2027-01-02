import { LoadingManager } from "three";
import { GLTFLoader, enableGltfMeshopt, type Object3D } from "@semio-tech/ui-react";
import { normalizedOriginalModelV1 } from "../../🛠️ShellHelpers/🧊️model-file/🟦️.ts";
import { readBlobBytesBoundedV1 } from "../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";

type Disposable = { dispose(): void };
type ImageOwner = { close(): void };
type LoadedObject = Object3D & { geometry?: Disposable; material?: Disposable | Disposable[]; skeleton?: Disposable };
type LoadedTexture = Disposable & { isTexture: true; image?: unknown };

/** 🧹️ Releases each resource belonging to a decoded provisional scene once. */
function releaseScenes(scenes: readonly Object3D[]): void {
  const geometries = new Set<Disposable>(), materials = new Set<Disposable>(), textures = new Set<LoadedTexture>();
  const images = new Set<ImageOwner>(), skeletons = new Set<Disposable>();
  for (const scene of scenes) scene.traverse(object => {
    const node = object as LoadedObject;
    if (node.geometry) geometries.add(node.geometry);
    if (node.skeleton) skeletons.add(node.skeleton);
    for (const material of node.material ? Array.isArray(node.material) ? node.material : [node.material] : []) {
      materials.add(material);
      for (const value of Object.values(material)) {
        if (value && typeof value === "object" && (value as Partial<LoadedTexture>).isTexture) textures.add(value as LoadedTexture);
      }
    }
  });
  for (const texture of textures) {
    for (const image of Array.isArray(texture.image) ? texture.image : [texture.image]) {
      if (image && typeof image === "object" && typeof (image as Partial<ImageOwner>).close === "function") images.add(image as ImageOwner);
    }
    texture.dispose();
  }
  for (const image of images) image.close();
  for (const material of materials) material.dispose();
  for (const geometry of geometries) geometry.dispose();
  for (const skeleton of skeletons) skeleton.dispose();
}

/** 🌐️ Opens a validated provisional mesh with isolated, cancellable resource custody. */
export async function openPendingWorldSurfaceV1(file: File, signal: AbortSignal): Promise<{ scene: Object3D; release(): void }> {
  signal.throwIfAborted();
  const checked = await normalizedOriginalModelV1(file, file.size, { signal, progress: () => {} });
  const bytes = await readBlobBytesBoundedV1(checked, { signal, maximumBytes: checked.size, chunkBytes: 256 * 1024, progress: () => {} });
  signal.throwIfAborted();
  const manager = new LoadingManager().setURLModifier(url => {
    if (/^(data|blob):/iu.test(url)) return url;
    throw new Error("A pending World mesh cannot load external resources");
  });
  const gltf = await enableGltfMeshopt(new GLTFLoader(manager)).parseAsync(bytes.buffer, "");
  const scenes = [...new Set([...gltf.scenes, gltf.scene])];
  let released = false;
  const release = () => { if (!released) { released = true; releaseScenes(scenes); } };
  if (signal.aborted) { release(); signal.throwIfAborted(); }
  return { scene: gltf.scene, release };
}

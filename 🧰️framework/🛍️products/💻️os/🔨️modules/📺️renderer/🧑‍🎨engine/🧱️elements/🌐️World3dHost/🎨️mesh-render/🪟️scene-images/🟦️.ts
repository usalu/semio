/** 🪟️ The pictures the world surfaces of this page have received, for user interface images that name one as
 * `scene-image:image-{i}`. A name two surfaces fill with different pictures draws nothing rather than the wrong one.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | mesh-render}; pinned by `🧪️tests/🪟️scene-images`.
 */
import { useEffect, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { type WorldImageRecord, type WorldMeshRecord } from "../../🔭️scene-schema/🟦️.ts";
import { decodeWorldBase64 } from "../📦️mesh-body/🟦️.ts";
import { WORLD_IMAGE_MIMES } from "../🖼️image-store/🟦️.ts";

export const WORLD_SCENE_IMAGE_SCHEME = "scene-image:";

type Published = ReadonlyMap<string, WorldImageRecord & { readonly key: string }>;

export function createWorldSceneImages(url: (bytes: Uint8Array, mime: string) => string, revoke: (url: string) => void) {
  const surfaces = new Set<Published>();
  const listeners = new Set<() => void>();
  const urls = new Map<string, { readonly key: string; readonly url: string }>();
  const find = (id: string) => {
    let found: (WorldImageRecord & { readonly key: string }) | null = null;
    for (const surface of surfaces) {
      const image = surface.get(id);
      if (!image) continue;
      if (found && found.key !== image.key) return null;
      found = image;
    }
    return found;
  };
  const changed = () => {
    for (const [id, held] of urls) {
      if (find(id)?.key === held.key) continue;
      urls.delete(id);
      revoke(held.url);
    }
    for (const listener of listeners) listener();
  };
  return {
    publish(images: Published): () => void {
      if (images.size === 0) return () => {};
      surfaces.add(images);
      changed();
      return () => {
        surfaces.delete(images);
        changed();
      };
    },
    /** 🔗️ A URL of the picture `id`, made once and freed when no surface holds it any more. */
    url(id: string): string | undefined {
      const image = find(id);
      if (!image || !WORLD_IMAGE_MIMES.includes(image.mime)) return undefined;
      let held = urls.get(id);
      if (!held) {
        try {
          urls.set(id, (held = { key: image.key, url: url(decodeWorldBase64(image.base64), image.mime) }));
        } catch {
          return undefined;
        }
      }
      return held.url;
    },
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
  };
}

export const WORLD_SCENE_IMAGES = createWorldSceneImages(
  (bytes, mime) => URL.createObjectURL(new Blob([bytes as Uint8Array<ArrayBuffer>], { type: mime })),
  (url) => URL.revokeObjectURL(url),
);

export function useWorldSceneImagePublication(meshes: readonly WorldMeshRecord[]): void {
  useEffect(() => WORLD_SCENE_IMAGES.publish(new Map(meshes.flatMap((mesh) => (mesh.image ? [[mesh.id, { ...mesh.image, key: mesh.content ?? mesh.image.base64 }] as const] : [])))), [meshes]);
}

/** 🖼️ What an image node draws for `src`: the picture of a scene image name, any other source unchanged. */
export function useWorldSceneImageSource(src: string | undefined): string | undefined {
  const id = src?.startsWith(WORLD_SCENE_IMAGE_SCHEME) ? src.slice(WORLD_SCENE_IMAGE_SCHEME.length) : null;
  const read = () => (id === null ? src : WORLD_SCENE_IMAGES.url(id));
  return useSyncExternalStore(WORLD_SCENE_IMAGES.subscribe, read, read);
}

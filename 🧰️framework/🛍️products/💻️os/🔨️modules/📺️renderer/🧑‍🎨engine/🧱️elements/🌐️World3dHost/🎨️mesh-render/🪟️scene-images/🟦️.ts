/** 🪟️ The pictures the world surfaces of this page have received, for user interface images that name one as
 * `scene-image:image-{i}`. A name two surfaces fill with different pictures draws nothing rather than the wrong one.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | mesh-render}; pinned by `🧪️tests/🪟️scene-images`.
 */
import { useCallback, useEffect, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { useLocalDocumentOwnerV1, type LocalDocumentOwnerV1 } from "../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { type WorldImageRecord, type WorldMeshRecord } from "../../🔭️scene-schema/🟦️.ts";
import { decodeWorldBase64 } from "../📦️mesh-body/🟦️.ts";
import { WORLD_IMAGE_MIMES } from "../🖼️image-store/🟦️.ts";

export const WORLD_SCENE_IMAGE_SCHEME = "scene-image:";

type Published = ReadonlyMap<string, WorldImageRecord | null>;

const sameImage = (left: WorldImageRecord, right: WorldImageRecord) => left.mime === right.mime && left.base64 === right.base64;

/** 🖼️ Collects scene pictures, withholding an id with conflicting records. */
export function worldSceneImageRecords(meshes: readonly WorldMeshRecord[]): Published {
  const images = new Map<string, WorldImageRecord | null>();
  for (const mesh of meshes) {
    if (!mesh.image) continue;
    if (!images.has(mesh.id)) images.set(mesh.id, mesh.image);
    else {
      const existing = images.get(mesh.id);
      if (!existing || !sameImage(existing, mesh.image)) images.set(mesh.id, null);
    }
  }
  return images;
}

type Bucket = {
  readonly surfaces: Set<{ images: Published }>;
  readonly listeners: Set<{ notify: () => void }>;
  readonly urls: Map<string, { readonly image: WorldImageRecord; readonly url: string }>;
  unsubscribe: () => void;
};

/** 🧺️ Keeps each picture and its object URL within one exact document lifetime. */
export function createWorldSceneImages(url: (bytes: Uint8Array, mime: string) => string, revoke: (url: string) => void) {
  const owners = new WeakMap<LocalDocumentOwnerV1, Bucket>();
  const find = (bucket: Bucket, id: string) => {
    let found: WorldImageRecord | null = null;
    for (const { images } of bucket.surfaces) {
      const image = images.get(id);
      if (image === undefined) continue;
      if (image === null || (found && !sameImage(found, image))) return null;
      found = image;
    }
    return found;
  };
  const changed = (bucket: Bucket) => {
    for (const [id, held] of bucket.urls) {
      const current = find(bucket, id);
      if (current && sameImage(current, held.image)) continue;
      bucket.urls.delete(id);
      revoke(held.url);
    }
    for (const listener of [...bucket.listeners]) listener.notify();
  };
  const prune = (owner: LocalDocumentOwnerV1, bucket: Bucket) => {
    if (bucket.surfaces.size || bucket.listeners.size || owners.get(owner) !== bucket) return;
    bucket.unsubscribe();
    owners.delete(owner);
  };
  const obtain = (owner: LocalDocumentOwnerV1): Bucket => {
    const existing = owners.get(owner);
    if (existing) return existing;
    const bucket: Bucket = { surfaces: new Set(), listeners: new Set(), urls: new Map(), unsubscribe: () => {} };
    owners.set(owner, bucket);
    bucket.unsubscribe = owner.subscribeRetirement(() => {
      bucket.surfaces.clear();
      changed(bucket);
      bucket.listeners.clear();
      owners.delete(owner);
    });
    return bucket;
  };
  return {
    publish(owner: LocalDocumentOwnerV1 | null, images: Published): () => void {
      if (!owner?.active || images.size === 0) return () => {};
      const bucket = obtain(owner), surface = { images };
      bucket.surfaces.add(surface);
      changed(bucket);
      return () => {
        if (!bucket.surfaces.delete(surface)) return;
        changed(bucket);
        prune(owner, bucket);
      };
    },
    /** 🔗️ Resolves only pictures published by this active owner. */
    url(owner: LocalDocumentOwnerV1 | null, id: string): string | undefined {
      if (!owner?.active) return undefined;
      const bucket = owners.get(owner);
      if (!bucket) return undefined;
      const image = find(bucket, id);
      if (!image || !WORLD_IMAGE_MIMES.includes(image.mime)) return undefined;
      let held = bucket.urls.get(id);
      if (!held) {
        try {
          bucket.urls.set(id, (held = { image, url: url(decodeWorldBase64(image.base64), image.mime) }));
        } catch {
          return undefined;
        }
      }
      return held.url;
    },
    subscribe(owner: LocalDocumentOwnerV1 | null, listener: () => void): () => void {
      if (!owner?.active) return () => {};
      const bucket = obtain(owner);
      const subscription = { notify: listener };
      bucket.listeners.add(subscription);
      return () => {
        bucket.listeners.delete(subscription);
        prune(owner, bucket);
      };
    },
  };
}

export const WORLD_SCENE_IMAGES = createWorldSceneImages(
  (bytes, mime) => URL.createObjectURL(new Blob([bytes as Uint8Array<ArrayBuffer>], { type: mime })),
  (url) => URL.revokeObjectURL(url),
);

export function useWorldSceneImagePublication(meshes: readonly WorldMeshRecord[]): void {
  const owner = useLocalDocumentOwnerV1();
  useEffect(() => WORLD_SCENE_IMAGES.publish(owner, worldSceneImageRecords(meshes)), [owner, meshes]);
}

/** 🖼️ Scene image names resolve within the current document; other sources pass through unchanged. */
export function useWorldSceneImageSource(src: string | undefined): string | undefined {
  const owner = useLocalDocumentOwnerV1();
  const id = src?.startsWith(WORLD_SCENE_IMAGE_SCHEME) ? src.slice(WORLD_SCENE_IMAGE_SCHEME.length) : null;
  const subscribe = useCallback((listener: () => void) => id === null ? () => {} : WORLD_SCENE_IMAGES.subscribe(owner, listener), [owner, id]);
  const read = useCallback(() => id === null ? src : WORLD_SCENE_IMAGES.url(owner, id), [owner, id, src]);
  return useSyncExternalStore(subscribe, read, read);
}

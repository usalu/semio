/** 🖼️ The pictures of a scene: each `image-{i}` record is decoded once, every material that names it shares one texture
 * source (so the pixels are uploaded once), and both are reference counted and disposed.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | mesh-render}.
 */
import { Source, Texture, NoColorSpace, SRGBColorSpace, ClampToEdgeWrapping, RepeatWrapping, MirroredRepeatWrapping, NearestFilter, LinearFilter, NearestMipmapNearestFilter, LinearMipmapNearestFilter, NearestMipmapLinearFilter, LinearMipmapLinearFilter, type MagnificationTextureFilter, type MinificationTextureFilter } from "@semio-tech/ui-react";
import { type WorldImageRecord } from "../../🔭️scene-schema/🟦️.ts";
import { decodeWorldBase64 } from "../📦️mesh-body/🟦️.ts";

export const WORLD_IMAGE_MIMES: readonly string[] = ["image/png", "image/jpeg", "image/webp"];

/** 🧷️ A shared picture under the identity of its content. */
export type WorldImageSource = WorldImageRecord & { readonly key: string };

/** 🎛️ How one material slot samples a picture, in glTF's numbers. */
export type WorldTextureVariant = {
  readonly srgb: boolean;
  readonly channel: number;
  readonly wrapS?: number;
  readonly wrapT?: number;
  readonly magFilter?: number;
  readonly minFilter?: number;
  readonly offset?: readonly [number, number];
  readonly rotation?: number;
  readonly scale?: readonly [number, number];
};

export type WorldTextureLease = {
  readonly texture: Texture;
  /** ⏳️ Calls back once: at once when the pixels are there (`fault` absent) or after decoding settled. */
  readonly whenReady: (listener: (fault?: string) => void) => void;
  readonly release: () => void;
};

export type WorldImageDecoder = (bytes: Uint8Array, mime: string) => Promise<TexImageSource & { close?: () => void }>;

const WRAPS = { 33071: ClampToEdgeWrapping, 33648: MirroredRepeatWrapping, 10497: RepeatWrapping } as const;
const MAG_FILTERS: Record<number, MagnificationTextureFilter> = { 9728: NearestFilter, 9729: LinearFilter };
const MIN_FILTERS: Record<number, MinificationTextureFilter> = { 9728: NearestFilter, 9729: LinearFilter, 9984: NearestMipmapNearestFilter, 9985: LinearMipmapNearestFilter, 9986: NearestMipmapLinearFilter, 9987: LinearMipmapLinearFilter };

const decodeInBrowser: WorldImageDecoder = async (bytes, mime) => {
  const blob = new Blob([bytes as Uint8Array<ArrayBuffer>], { type: mime });
  if (typeof createImageBitmap === "function") return createImageBitmap(blob, { premultiplyAlpha: "none", colorSpaceConversion: "none" });
  const url = URL.createObjectURL(blob);
  try {
    const image = new Image();
    image.src = url;
    await image.decode();
    return image;
  } finally {
    URL.revokeObjectURL(url);
  }
};

type Entry = {
  readonly source: Source;
  readonly textures: Map<string, { readonly texture: Texture; refs: number }>;
  readonly waiting: Set<(fault?: string) => void>;
  state: "pending" | "ready" | "fault";
  fault?: string;
  bitmap?: { close?: () => void };
};

/** 🗄️ One picture store. `later` defers disposal past the frame that replaces a material, so a shared upload survives a material edit. */
export function createWorldImageStore(decode: WorldImageDecoder = decodeInBrowser, later: (sweep: () => void) => void = (sweep) => void setTimeout(sweep, 500)) {
  const entries = new Map<string, Entry>();
  let scheduled = false;
  const sweep = () => {
    scheduled = false;
    for (const [key, entry] of entries) {
      for (const [variant, held] of entry.textures) {
        if (held.refs > 0) continue;
        held.texture.dispose();
        entry.textures.delete(variant);
      }
      if (entry.textures.size > 0) continue;
      entries.delete(key);
      entry.bitmap?.close?.();
    }
  };
  const open = (image: WorldImageSource): Entry => {
    const entry: Entry = { source: new Source(null), textures: new Map(), waiting: new Set(), state: "pending" };
    entries.set(image.key, entry);
    const settle = (fault?: string) => {
      entry.state = fault ? "fault" : "ready";
      entry.fault = fault;
      for (const listener of entry.waiting) listener(fault);
      entry.waiting.clear();
    };
    const run = async () => {
      if (!WORLD_IMAGE_MIMES.includes(image.mime)) throw new Error(`${image.mime} is not a PNG, JPEG or WebP picture`);
      const bitmap = await decode(decodeWorldBase64(image.base64), image.mime);
      if (entries.get(image.key) !== entry) return bitmap.close?.();
      entry.bitmap = bitmap;
      entry.source.data = bitmap;
      entry.source.needsUpdate = true;
      for (const held of entry.textures.values()) held.texture.version += 1;
      settle();
    };
    run().catch((error: unknown) => settle(error instanceof Error ? error.message : String(error)));
    return entry;
  };
  return {
    acquire(image: WorldImageSource, variant: WorldTextureVariant): WorldTextureLease {
      const entry = entries.get(image.key) ?? open(image);
      const { srgb, channel, wrapS = 10497, wrapT = 10497, magFilter = 9729, minFilter = 9987, offset = [0, 0], rotation = 0, scale = [1, 1] } = variant;
      const id = [srgb, channel, wrapS, wrapT, magFilter, minFilter, ...offset, rotation, ...scale].join(":");
      let held = entry.textures.get(id);
      if (!held) {
        const texture = new Texture();
        texture.source = entry.source;
        texture.colorSpace = srgb ? SRGBColorSpace : NoColorSpace;
        texture.channel = channel;
        texture.flipY = false;
        texture.wrapS = WRAPS[wrapS as keyof typeof WRAPS] ?? RepeatWrapping;
        texture.wrapT = WRAPS[wrapT as keyof typeof WRAPS] ?? RepeatWrapping;
        texture.magFilter = MAG_FILTERS[magFilter] ?? LinearFilter;
        texture.minFilter = MIN_FILTERS[minFilter] ?? LinearMipmapLinearFilter;
        texture.offset.set(offset[0], offset[1]);
        texture.rotation = rotation;
        texture.repeat.set(scale[0], scale[1]);
        if (entry.state === "ready") texture.version += 1;
        entry.textures.set(id, (held = { texture, refs: 0 }));
      }
      held.refs += 1;
      const lease = held;
      let released = false;
      return {
        texture: lease.texture,
        whenReady: (listener) => (entry.state === "pending" ? void entry.waiting.add(listener) : listener(entry.fault)),
        release: () => {
          if (released) return;
          released = true;
          lease.refs -= 1;
          if (lease.refs > 0 || scheduled) return;
          scheduled = true;
          later(sweep);
        },
      };
    },
    get size() {
      return entries.size;
    },
  };
}

export type WorldImageStore = ReturnType<typeof createWorldImageStore>;

/** 🗄️ The page's pictures, shared by every world surface. */
export const WORLD_IMAGE_STORE: WorldImageStore = createWorldImageStore();

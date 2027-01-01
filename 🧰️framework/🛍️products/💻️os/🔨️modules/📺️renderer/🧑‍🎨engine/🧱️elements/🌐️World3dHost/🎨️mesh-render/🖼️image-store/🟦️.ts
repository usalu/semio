/** 🖼️ The pictures of a scene: each `image-{i}` record is decoded once, every material that names it shares one texture
 * source (so the pixels are uploaded once), and both are reference counted and disposed.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | mesh-render}.
 */
import { Source, Texture, NoColorSpace, SRGBColorSpace, ClampToEdgeWrapping, RepeatWrapping, MirroredRepeatWrapping, NearestFilter, LinearFilter, NearestMipmapNearestFilter, LinearMipmapNearestFilter, NearestMipmapLinearFilter, LinearMipmapLinearFilter, type MagnificationTextureFilter, type MinificationTextureFilter } from "@semio-tech/ui-react";
import { type WorldImageRecord } from "../../🔭️scene-schema/🟦️.ts";
import { decodeWorldBase64 } from "../📦️mesh-body/🟦️.ts";
import { hostContinuations } from "@semio-tech/framework/async/continuation";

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

export type WorldImageTextures = {
  readonly acquire: (image: WorldImageSource, variant: WorldTextureVariant, retryFailed?: boolean) => WorldTextureLease;
  readonly trackGpu?: (texture: Texture) => void;
  readonly untrackGpu?: (texture: Texture) => void;
};

type ImageViewport = { readonly id: number; readonly textures: Set<Texture> };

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
  readonly textures: Map<string, { readonly texture: Texture; readonly viewport?: ImageViewport; refs: number }>;
  readonly waiting: Set<(fault?: string) => void>;
  state: "pending" | "ready" | "fault";
  fault?: string;
  bitmap?: { close?: () => void };
};

const IMAGE_BASE64_PAGE_CHARACTERS = 128 * 1024;
const BASE64_WHITESPACE = /[\t\n\f\r ]/g;

async function decodePagedImage(
  text: string,
  yieldToHost: () => Promise<void>,
  retained: () => boolean,
): Promise<Uint8Array | undefined> {
  let output: Uint8Array | undefined;
  let written = 0;
  let carry = "";
  let padded = false;
  for (let offset = 0; offset < text.length; offset += IMAGE_BASE64_PAGE_CHARACTERS) {
    await yieldToHost();
    if (!retained()) return undefined;
    const end = Math.min(offset + IMAGE_BASE64_PAGE_CHARACTERS, text.length);
    const clean = carry + text.slice(offset, end).replace(BASE64_WHITESPACE, "");
    const length = end === text.length ? clean.length : clean.length - clean.length % 4;
    carry = clean.slice(length);
    if (!length) continue;
    if (padded) throw new Error("Base64 padding before the end of the image");
    const page = clean.slice(0, length);
    const bytes = decodeWorldBase64(page);
    padded = page.endsWith("=");
    output ??= new Uint8Array(Math.ceil(text.length / 4) * 3);
    output.set(bytes, written);
    written += bytes.byteLength;
  }
  return output?.subarray(0, written) ?? new Uint8Array();
}

/** 🗄️ One picture store. `later` defers disposal past the frame that replaces a material, so a shared upload survives a material edit. */
export function createWorldImageStore(
  decode: WorldImageDecoder = decodeInBrowser,
  later: (sweep: () => void) => void = sweep => void setTimeout(sweep, 500),
  yieldToHost: () => Promise<void> = () => hostContinuations.yieldContinuation(),
) {
  const entries = new Map<string, Entry>();
  const retired = new Map<Entry, string>();
  let scheduled = false;
  let viewportId = 0;
  const sweepEntry = (key: string, entry: Entry) => {
    const unused: Texture[] = [];
    for (const [variant, held] of entry.textures) {
      if (held.refs > 0) continue;
      entry.textures.delete(variant);
      held.viewport?.textures.delete(held.texture);
      unused.push(held.texture);
    }
    const empty = entry.textures.size === 0;
    if (empty && entries.get(key) === entry) entries.delete(key);
    if (empty) retired.delete(entry);
    for (const texture of unused) texture.dispose();
    if (empty) entry.bitmap?.close?.();
  };
  const sweep = () => {
    scheduled = false;
    for (const [key, entry] of [...entries]) sweepEntry(key, entry);
    for (const [entry, key] of [...retired]) sweepEntry(key, entry);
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
      const retained = () => {
        if (entries.get(image.key) !== entry) return false;
        for (const held of entry.textures.values()) if (held.refs > 0) return true;
        sweepEntry(image.key, entry);
        return false;
      };
      const bytes = image.base64.length > IMAGE_BASE64_PAGE_CHARACTERS
        ? await decodePagedImage(image.base64, yieldToHost, retained)
        : decodeWorldBase64(image.base64);
      if (!bytes) return;
      const bitmap = await decode(bytes, image.mime);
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
  const acquire = (image: WorldImageSource, variant: WorldTextureVariant, viewport?: ImageViewport, retryFailed = false): WorldTextureLease => {
    const previous = entries.get(image.key);
    if (previous?.state === "fault" && retryFailed) retired.set(previous, image.key);
    const entry = previous?.state === "fault" && retryFailed ? open(image) : previous ?? open(image);
    const { srgb, channel, wrapS = 10497, wrapT = 10497, magFilter = 9729, minFilter = 9987, offset = [0, 0], rotation = 0, scale = [1, 1] } = variant;
    const id = [viewport?.id ?? 0, srgb, channel, wrapS, wrapT, magFilter, minFilter, ...offset, rotation, ...scale].join(":");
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
      viewport?.textures.add(texture);
      entry.textures.set(id, (held = { texture, viewport, refs: 0 }));
    }
    held.refs += 1;
    const lease = held;
    let released = false;
    const waiting = new Set<(fault?: string) => void>();
    return {
      texture: lease.texture,
      whenReady: (listener) => {
        if (released) return;
        if (entry.state !== "pending") { listener(entry.fault); return; }
        const notify = (fault?: string) => { waiting.delete(notify); if (!released) listener(fault); };
        waiting.add(notify);
        entry.waiting.add(notify);
      },
      release: () => {
        if (released) return;
        released = true;
        for (const listener of waiting) entry.waiting.delete(listener);
        waiting.clear();
        lease.refs -= 1;
        if (lease.refs > 0 || scheduled) return;
        scheduled = true;
        later(sweep);
      },
    };
  };
  return {
    acquire(image: WorldImageSource, variant: WorldTextureVariant, retryFailed = false): WorldTextureLease {
      return acquire(image, variant, undefined, retryFailed);
    },
    /** 🎮️ Shares decoded pixels while keeping each WebGL viewport's texture uploads independently disposable. */
    forViewport() {
      const viewport: ImageViewport = { id: ++viewportId, textures: new Set() };
      return {
        acquire: (image: WorldImageSource, variant: WorldTextureVariant, retryFailed = false) => acquire(image, variant, viewport, retryFailed),
        trackGpu: (texture: Texture) => { viewport.textures.add(texture); },
        untrackGpu: (texture: Texture) => { viewport.textures.delete(texture); },
        retireGpu: () => { for (const texture of viewport.textures) texture.dispose(); },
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

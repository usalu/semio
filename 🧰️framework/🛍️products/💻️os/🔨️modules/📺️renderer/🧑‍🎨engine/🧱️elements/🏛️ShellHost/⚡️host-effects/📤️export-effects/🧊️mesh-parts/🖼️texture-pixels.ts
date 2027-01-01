import { decodeReferenceImage, referenceImageSourceDimensions, streamReferenceImageBitmapRows, type ReferenceImageDimensions } from "../../../../../🎯️targets/🧊️wgpu/🖼️reference-image-decode/🟦️.ts";

type Json = Record<string, any>;
type Uv = readonly [number, number];
type Wrap = (pixel: number, size: number) => number;
export type MeshTexturePixelsV1 = Readonly<{ width: number; height: number; rgba: Uint8Array }>;
export type MeshTextureDecoderV1 = (bytes: Uint8Array, dimensions: ReferenceImageDimensions, signal: AbortSignal) => Promise<MeshTexturePixelsV1>;

const maximumTextureBytes = 64 * 1024 * 1024;

const srgb = Float32Array.from({ length: 256 }, (_, byte) => {
  const value = byte / 255;
  return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
});

const cycle = (value: number, period: number): number => ((value % period) + period) % period;

function pixelWrap(mode: number | undefined): Wrap {
  if (mode === 33071) return (pixel, size) => Math.min(size - 1, Math.max(0, pixel));
  if (mode === 33648) return (pixel, size) => {
    const period = 2 * size;
    const wrapped = cycle(pixel, period);
    return wrapped < size ? wrapped : period - 1 - wrapped;
  };
  return cycle;
}

function wrapCoordinate(value: number, mode: number | undefined): number {
  return mode === 33071 ? Math.min(1, Math.max(0, value)) : cycle(value, mode === 33648 ? 2 : 1);
}

function readBase64(uri: string): Readonly<{ bytes: Uint8Array; mime: string }> {
  const match = /^data:(image\/(?:png|jpeg|webp));base64,/i.exec(uri);
  if (!match) throw new Error("mesh-parts.external-texture");
  if (uri.length - match[0].length > Math.ceil(maximumTextureBytes / 3) * 4) throw new Error("mesh-parts.texture-extent");
  return { bytes: Uint8Array.from(atob(uri.slice(match[0].length)), byte => byte.charCodeAt(0)), mime: match[1]!.toLowerCase() };
}

/** 📐️ Converts an admitted embedded glTF image to sRGB pixels through bounded native readback strips. */
async function browserTexturePixels(bytes: Uint8Array, dimensions: ReferenceImageDimensions, signal: AbortSignal): Promise<MeshTexturePixelsV1> {
  const cancel = Promise.withResolvers<never>();
  const onAbort = () => cancel.reject(signal.reason);
  signal.throwIfAborted();
  signal.addEventListener("abort", onAbort, { once: true });
  const image = new Blob([new Uint8Array(bytes)], { type: dimensions.mediaType });
  const live = () => !signal.aborted;
  try {
    const bitmap = await Promise.race([decodeReferenceImage(image, dimensions, live), cancel.promise]);
    try {
      signal.throwIfAborted();
      const { width, height } = bitmap;
      const rgba = new Uint8Array(width * height * 4);
      await streamReferenceImageBitmapRows(bitmap, width, height, (offset, pixels) => {
        rgba.set(pixels, offset);
        return true;
      }, live, () => new Promise(resolve => setTimeout(resolve, 0)));
      return { width, height, rgba };
    } finally { bitmap.close(); }
  } finally { signal.removeEventListener("abort", onAbort); }
}

export type MeshSurfaceTextureV1 = Readonly<{
  channel: number;
  coordinate: (u: number, v: number) => Uv;
  sample: (u: number, v: number, output: Float32Array) => boolean;
}>;

/** 🧵️ Resolves only embedded, reachable base-colour images and keeps a fixed aggregate pixel budget for one export. */
export function meshSurfaceTexturesV1(signal: AbortSignal, decode: MeshTextureDecoderV1 = browserTexturePixels) {
  let retainedBytes = 0;
  return ({ document, buffers }: { document: Json; buffers: Uint8Array[] }) => {
    const images = new Map<number, MeshTexturePixelsV1>();
    return async (material: Json | undefined): Promise<MeshSurfaceTextureV1 | undefined> => {
      const info = material?.pbrMetallicRoughness?.baseColorTexture;
      if (info === undefined) return undefined;
      const texture = document.textures?.[info.index];
      const index = texture?.extensions?.EXT_texture_webp?.source ?? texture?.source;
      const image = document.images?.[index];
      if (!Number.isSafeInteger(index) || !image) throw new Error("mesh-parts.texture-source");
      let pixels = images.get(index);
      if (pixels === undefined) {
        const view = document.bufferViews?.[image.bufferView], buffer = buffers[view?.buffer];
        const from = view?.byteOffset ?? 0, length = view?.byteLength;
        const inline = typeof image.uri === "string" ? readBase64(image.uri) : undefined;
        const bytes = inline?.bytes ?? (buffer && Number.isSafeInteger(from) && from >= 0 && Number.isSafeInteger(length) && length > 0 && length <= buffer.length - from
            ? buffer.subarray(from, from + length) : undefined);
        if (!bytes || bytes.byteLength > maximumTextureBytes) throw new Error("mesh-parts.texture-source");
        const dimensions = referenceImageSourceDimensions(bytes);
        const { width, height, mediaType } = dimensions;
        if (!["image/png", "image/jpeg", "image/webp"].includes(mediaType)
            || (image.mimeType !== undefined && image.mimeType !== mediaType)
            || (inline !== undefined && inline.mime !== mediaType)) throw new Error("mesh-parts.texture-format");
        const size = width * height * 4;
        if (size > maximumTextureBytes - retainedBytes) throw new Error("mesh-parts.texture-extent");
        signal.throwIfAborted();
        pixels = await decode(bytes, dimensions, signal);
        signal.throwIfAborted();
        if (pixels.width !== width || pixels.height !== height || pixels.rgba.byteLength !== size) throw new Error("mesh-parts.texture-dimensions");
        retainedBytes += size;
        images.set(index, pixels);
      }
      const { width, height, rgba } = pixels;
      const sampler = document.samplers?.[texture.sampler];
      const horizontal = sampler?.wrapS, vertical = sampler?.wrapT;
      const wrapS = pixelWrap(horizontal), wrapT = pixelWrap(vertical);
      const nearest = sampler?.magFilter === 9728;
      const transform = info.extensions?.KHR_texture_transform;
      const offset = transform?.offset ?? [0, 0], scale = transform?.scale ?? [1, 1];
      const angle = transform?.rotation ?? 0, cos = Math.cos(angle), sin = Math.sin(angle);
      const channel = transform?.texCoord ?? info.texCoord ?? 0;
      if (!Number.isSafeInteger(channel) || channel < 0 || ![...offset, ...scale, angle].every(Number.isFinite)) {
        throw new Error("mesh-parts.texture-coordinates");
      }
      const mask = material?.alphaMode === "MASK", blend = material?.alphaMode === "BLEND";
      const alphaFactor = material?.pbrMetallicRoughness?.baseColorFactor?.[3] ?? 1;
      const cutoff = material?.alphaCutoff ?? 0.5;
      const offsetOf = (x: number, y: number) => (wrapT(y, height) * width + wrapS(x, width)) * 4;
      return {
        channel,
        coordinate(u, v) {
          const mapped: Uv = [
            scale[0] * (cos * u + sin * v) + offset[0],
            scale[1] * (-sin * u + cos * v) + offset[1],
          ];
          if (!Number.isFinite(mapped[0]) || !Number.isFinite(mapped[1])) throw new Error("mesh-parts.texture-coordinates");
          return mapped;
        },
        sample(u, v, output) {
          const x = wrapCoordinate(u, horizontal) * width, y = wrapCoordinate(v, vertical) * height;
          if (nearest) {
            const at = offsetOf(Math.floor(x), Math.floor(y));
            if (mask && rgba[at + 3]! * alphaFactor < 255 * cutoff) return false;
            for (let channel = 0; channel < 3; channel++) output[channel] = srgb[rgba[at + channel]!]!;
            if (blend) output[3] = rgba[at + 3]! / 255;
            return true;
          }
          const left = Math.floor(x - 0.5), top = Math.floor(y - 0.5);
          const s = x - 0.5 - left, t = y - 0.5 - top;
          const a = offsetOf(left, top), b = offsetOf(left + 1, top);
          const c = offsetOf(left, top + 1), d = offsetOf(left + 1, top + 1);
          const wa = (1 - s) * (1 - t), wb = s * (1 - t), wc = (1 - s) * t, wd = s * t;
          if (mask || blend) {
            const alpha = (wa * rgba[a + 3]! + wb * rgba[b + 3]! + wc * rgba[c + 3]! + wd * rgba[d + 3]!) / 255;
            if (mask && alpha * alphaFactor < cutoff) return false;
            if (blend) output[3] = alpha;
          }
          for (let channel = 0; channel < 3; channel++) {
            output[channel] = wa * srgb[rgba[a + channel]!]! + wb * srgb[rgba[b + channel]!]!
              + wc * srgb[rgba[c + channel]!]! + wd * srgb[rgba[d + channel]!]!;
          }
          return true;
        },
      };
    };
  };
}

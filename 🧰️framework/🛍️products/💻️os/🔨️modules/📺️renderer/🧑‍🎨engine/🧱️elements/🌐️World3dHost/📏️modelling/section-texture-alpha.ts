import { ClampToEdgeWrapping, LinearFilter, MirroredRepeatWrapping, NearestFilter, RepeatWrapping, RGBAFormat, UnsignedByteType, type DataTexture, type Texture } from "three";

type Proof = { source: object; image: object; data: Uint8Array; version: number; sourceVersion: number; width: number; height: number; next: number; failed: boolean };
const proofs = new WeakMap<Texture, Proof>();
const supportedWrap = (wrap: number) => wrap === ClampToEdgeWrapping || wrap === RepeatWrapping || wrap === MirroredRepeatWrapping;
const supportedFilter = (filter: number) => filter === NearestFilter || filter === LinearFilter;

function supportedTexture(texture: Texture): boolean {
  return (texture as DataTexture).isDataTexture === true && texture.format === RGBAFormat && texture.type === UnsignedByteType
    && texture.internalFormat === null && texture.source.dataReady && !texture.generateMipmaps && !texture.mipmaps.length
    && supportedWrap(texture.wrapS) && supportedWrap(texture.wrapT)
    && supportedFilter(texture.minFilter) && supportedFilter(texture.magFilter)
    && [1, 2, 4, 8].includes(texture.unpackAlignment);
}

/** ✂️ Incrementally proves that a CPU-backed RGBA8 color map has opaque alpha at every texel. */
export function world3dOpaqueDataTexture(texture: Texture): boolean {
  if (!supportedTexture(texture)) return false;
  const image = texture.source.data as { data?: unknown; width?: number; height?: number } | null;
  if (!image || !(image.data instanceof Uint8Array) || (typeof SharedArrayBuffer !== "undefined" && image.data.buffer instanceof SharedArrayBuffer) || !Number.isSafeInteger(image.width) || !Number.isSafeInteger(image.height)) return false;
  const width = image.width as number;
  const height = image.height as number;
  const pixels = width * height;
  if (width <= 0 || height <= 0 || !Number.isSafeInteger(pixels) || image.data.length !== pixels * 4 || (width * 4) % texture.unpackAlignment !== 0) return false;
  let proof = proofs.get(texture);
  if (!proof || proof.source !== texture.source || proof.image !== image || proof.data !== image.data || proof.version !== texture.version || proof.sourceVersion !== texture.source.version || proof.width !== width || proof.height !== height) {
    proof = { source: texture.source, image, data: image.data, version: texture.version, sourceVersion: texture.source.version, width, height, next: 0, failed: false };
    proofs.set(texture, proof);
  }
  if (proof.failed) return false;
  const end = Math.min(pixels, proof.next + 4096);
  for (; proof.next < end; proof.next++) if (proof.data[proof.next * 4 + 3] !== 255) { proof.failed = true; return false; }
  return proof.next === pixels;
}


/** ✂️ Whether a current texture proof still has texels left to inspect. */
export function world3dSectionTextureProofPending(texture: Texture): boolean {
  const proof = proofs.get(texture);
  if (!proof || proof.failed || !supportedTexture(texture) || (proof.width * 4) % texture.unpackAlignment !== 0) return false;
  const image = texture.source.data as { data?: unknown; width?: number; height?: number } | null;
  return proof.source === texture.source && proof.image === image && proof.version === texture.version && proof.sourceVersion === texture.source.version && proof.data === image?.data && proof.width === image?.width && proof.height === image?.height && proof.data.length === proof.width * proof.height * 4 && proof.next < proof.width * proof.height;
}

/** 📏️ Reads the pixel size an image edit carries from the file header alone. JPEG `APP1` and PNG `eXIf` orientations 5 to 8
 * swap the sides, the rule of the native `encoded_orientation`; WebP is never turned. The original may be larger than one decoded
 * rendition; lossy WebP is admitted and decoded by the platform.
 * @see https://developers.google.com/speed/webp/docs/riff_container */
import { ContentFault, type ContentMediaType } from "../🧬️schema/🟦️.ts";

/** 🖼️ Largest stored original, the pixel ceiling of the PNG and JPEG decoders and of tiled images. */
export const CONTENT_IMAGE_MAXIMUM_PIXELS = 67_108_864;
export const CONTENT_IMAGE_MAXIMUM_SIDE = 16_384;
/** 🪟️ An interlaced PNG cannot be decoded by rows, so it has to fit one decoded buffer. */
export const CONTENT_INTERLACED_MAXIMUM_PIXELS = 16_777_216;
export type ContentImageSize = Readonly<{ mediaType: ContentMediaType; width: number; height: number }>;

const ascii = (bytes: Uint8Array, at: number, text: string) => at + text.length <= bytes.length && [...text].every((char, index) => bytes[at + index] === char.charCodeAt(0));
const big16 = (bytes: Uint8Array, at: number) => (bytes[at]! << 8) | bytes[at + 1]!;
const big32 = (bytes: Uint8Array, at: number) => big16(bytes, at) * 65536 + big16(bytes, at + 2);
const little = (bytes: Uint8Array, at: number, width: number) => {
  let value = 0;
  for (let index = width - 1; index >= 0; index--) value = value * 256 + bytes[at + index]!;
  return value;
};

/** 🧭️ The orientation tag of a TIFF block, or 1. */
function orientation(tiff: Uint8Array): number {
  const order = ascii(tiff, 0, "II") ? "little" : ascii(tiff, 0, "MM") ? "big" : null;
  if (!order || tiff.length < 8) return 1;
  const read = (at: number, width: 2 | 4) => (order === "little" ? little(tiff, at, width) : width === 2 ? big16(tiff, at) : big32(tiff, at));
  const directory = read(4, 4);
  if (directory + 2 > tiff.length) return 1;
  for (let index = 0, count = read(directory, 2); index < count; index++) {
    const entry = directory + 2 + index * 12;
    if (entry + 12 > tiff.length) break;
    if (read(entry, 2) === 0x0112) {
      const value = read(entry + 8, 2);
      return value >= 1 && value <= 8 ? value : 1;
    }
  }
  return 1;
}

function png(bytes: Uint8Array): [number, number] | undefined {
  if (bytes.length < 33 || !ascii(bytes, 12, "IHDR")) return undefined;
  const size: [number, number] = [big32(bytes, 16), big32(bytes, 20)];
  for (let at = 8; at + 8 <= bytes.length; at += 12 + big32(bytes, at)) {
    if (ascii(bytes, at + 4, "eXIf")) return orientation(bytes.subarray(at + 8, at + 8 + big32(bytes, at))) >= 5 ? [size[1], size[0]] : size;
    if (ascii(bytes, at + 4, "IEND")) break;
  }
  return size;
}

function jpeg(bytes: Uint8Array): [number, number] | undefined {
  let turned = false, at = 2;
  while (at + 4 <= bytes.length && bytes[at] === 0xff) {
    const marker = bytes[at + 1]!;
    if (marker === 0xff) at += 1;
    else if (marker === 0x01 || (marker >= 0xd0 && marker <= 0xd8)) at += 2;
    else if (marker === 0xd9 || marker === 0xda) return undefined;
    else {
      const length = big16(bytes, at + 2);
      if (marker === 0xe1 && ascii(bytes, at + 4, "Exif\0\0")) turned = orientation(bytes.subarray(at + 10, at + 2 + length)) >= 5;
      if (marker >= 0xc0 && marker <= 0xcf && marker !== 0xc4 && marker !== 0xc8 && marker !== 0xcc) {
        if (at + 9 > bytes.length) return undefined;
        const height = big16(bytes, at + 5), width = big16(bytes, at + 7);
        return turned ? [height, width] : [width, height];
      }
      at += 2 + length;
    }
  }
  return undefined;
}

function webp(bytes: Uint8Array): [number, number] | undefined {
  for (let at = 12; at + 8 <= bytes.length; at += 8 + little(bytes, at + 4, 4) + (little(bytes, at + 4, 4) & 1)) {
    if (ascii(bytes, at, "ANIM")) throw new ContentFault("content.unsupported");
    if (ascii(bytes, at, "VP8 ")) {
      if (at + 18 > bytes.length || bytes[at + 11] !== 0x9d || bytes[at + 12] !== 0x01 || bytes[at + 13] !== 0x2a) return undefined;
      return [little(bytes, at + 14, 2) & 0x3fff, little(bytes, at + 16, 2) & 0x3fff];
    }
    if (ascii(bytes, at, "VP8L")) {
      if (at + 13 > bytes.length || bytes[at + 8] !== 0x2f) return undefined;
      const packed = little(bytes, at + 9, 4);
      return [(packed & 0x3fff) + 1, ((packed >>> 14) & 0x3fff) + 1];
    }
  }
  return undefined;
}

/** 🖼️ Media type and upright pixel size of an image file; the content decides, never the file name. */
export function probeContentImage(bytes: Uint8Array): ContentImageSize {
  const found: [ContentMediaType, (bytes: Uint8Array) => [number, number] | undefined] | undefined =
    bytes[0] === 0x89 && ascii(bytes, 1, "PNG\r\n\x1a\n") ? ["image/png", png] : bytes[0] === 0xff && bytes[1] === 0xd8 ? ["image/jpeg", jpeg] : ascii(bytes, 0, "RIFF") && ascii(bytes, 8, "WEBP") ? ["image/webp", webp] : undefined;
  if (!found) throw new ContentFault("content.unsupported");
  const size = found[1](bytes);
  if (!size || size[0] < 1 || size[1] < 1) throw new ContentFault("content.damaged");
  const maximum = found[0] === "image/png" && bytes[28] === 1 ? CONTENT_INTERLACED_MAXIMUM_PIXELS : CONTENT_IMAGE_MAXIMUM_PIXELS;
  if (size[0] > CONTENT_IMAGE_MAXIMUM_SIDE || size[1] > CONTENT_IMAGE_MAXIMUM_SIDE || size[0] * size[1] > maximum) throw new ContentFault("content.too-large");
  return { mediaType: found[0], width: size[0], height: size[1] };
}

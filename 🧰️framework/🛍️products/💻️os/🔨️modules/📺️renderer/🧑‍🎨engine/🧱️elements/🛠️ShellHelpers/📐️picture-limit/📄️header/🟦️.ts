import { jpegSegmentsV1, STILL_RECORDS_MAXIMUM_BYTES } from "../../🎞️media-import/🖼️still-preparation/🟦️.ts";

type PictureSize = Readonly<{ width: number; height: number }>;
const FIXED_HEADER_BYTES = 33;
const JPEG_START = 0xffd8;

function positiveSize(width: number, height: number): PictureSize | undefined {
  return width > 0 && height > 0 ? { width, height } : undefined;
}

function webpSize(head: Uint8Array, view: DataView): PictureSize | undefined {
  if (head.length < 30 || view.getUint32(0) !== 0x52494646 || view.getUint32(8) !== 0x57454250) return undefined;
  const end = view.getUint32(4, true) + 8, length = view.getUint32(16, true), paddedEnd = 20 + length + (length & 1);
  if (end < 20 || paddedEnd > end) return undefined;
  const chunk = view.getUint32(12);
  if (chunk === 0x56503858) {
    if (length !== 10 || head[20]! & 0xc1 || head[21] || head[22] || head[23]) return undefined;
    return positiveSize(1 + head[24]! + (head[25]! << 8) + (head[26]! << 16), 1 + head[27]! + (head[28]! << 8) + (head[29]! << 16));
  }
  if (chunk === 0x5650384c) {
    if (length < 5 || head[20] !== 0x2f) return undefined;
    const bits = view.getUint32(21, true);
    if (bits >>> 29) return undefined;
    return positiveSize((bits & 0x3fff) + 1, ((bits >>> 14) & 0x3fff) + 1);
  }
  if (chunk === 0x56503820) {
    if (length < 10 || (head[20]! & 1) !== 0 || head[23] !== 0x9d || head[24] !== 0x01 || head[25] !== 0x2a) return undefined;
    return positiveSize(view.getUint16(26, true) & 0x3fff, view.getUint16(28, true) & 0x3fff);
  }
  return undefined;
}

/** 📏️ Reads dimensions from the encoded PNG, JPEG, GIF, BMP or WebP header. */
export function statedPictureSizeV1(head: Uint8Array): PictureSize | undefined {
  const view = new DataView(head.buffer, head.byteOffset, head.byteLength);
  if (head.length >= 12 && view.getUint32(0) === 0x52494646 && view.getUint32(8) === 0x57454250) return webpSize(head, view);
  if (head.length >= 33 && view.getBigUint64(0) === 0x89504e470d0a1a0an && view.getUint32(8) === 13 && view.getUint32(12) === 0x49484452) {
    return positiveSize(view.getUint32(16), view.getUint32(20));
  }
  if (head.length >= 13 && view.getUint32(0) === 0x47494638 && [0x3761, 0x3961].includes(view.getUint16(4))) {
    return positiveSize(view.getUint16(6, true), view.getUint16(8, true));
  }
  if (head.length >= 26 && view.getUint16(0) === 0x424d) {
    const dibSize = view.getUint32(14, true);
    if (dibSize === 12 && view.getUint16(22, true) === 1) return positiveSize(view.getUint16(18, true), view.getUint16(20, true));
    if (head.length >= 30 && [40, 52, 56, 64, 108, 124].includes(dibSize) && view.getUint16(26, true) === 1) {
      return positiveSize(view.getInt32(18, true), Math.abs(view.getInt32(22, true)));
    }
    return undefined;
  }
  if (head.length < 4 || view.getUint16(0) !== JPEG_START) return undefined;
  for (const { marker, start, end } of jpegSegmentsV1(head)) {
    if (marker === 0xda || marker === 0xd9 || marker === 0xd8 || marker === 0) return undefined;
    if (marker < 0xc0 || marker > 0xcf || [0xc4, 0xc8, 0xcc].includes(marker)) continue;
    const components = head[start + 5];
    if (!components || end - start !== 6 + 3 * components) return undefined;
    return positiveSize(view.getUint16(start + 3), view.getUint16(start + 1));
  }
  return undefined;
}

/** 🔍️ Reads a fixed prefix, extending it once for JPEG. Returns the bytes already read for metadata consumers. */
export async function readStatedPictureHeaderV1(file: Blob, current: () => boolean = () => true): Promise<Readonly<{ bytes: Uint8Array; size: PictureSize }> | undefined> {
  if (!current()) return undefined;
  const prefix = new Uint8Array(await file.slice(0, FIXED_HEADER_BYTES).arrayBuffer());
  if (!current()) return undefined;
  const view = new DataView(prefix.buffer, prefix.byteOffset, prefix.byteLength);
  if (prefix.length >= 12 && view.getUint32(0) === 0x52494646 && view.getUint32(8) === 0x57454250 && view.getUint32(4, true) + 8 > file.size) return undefined;
  let bytes = prefix;
  if (prefix[0] === 0xff && prefix[1] === 0xd8 && file.size > prefix.length) {
    bytes = new Uint8Array(Math.min(file.size, STILL_RECORDS_MAXIMUM_BYTES));
    const remaining = new Uint8Array(await file.slice(prefix.length, bytes.length).arrayBuffer());
    if (!current()) return undefined;
    bytes.set(prefix);
    bytes.set(remaining, prefix.length);
  }
  const size = statedPictureSizeV1(bytes);
  return size === undefined ? undefined : { bytes, size };
}

/** 📐️ Reads only the stated dimensions needed by source capacity checks. */
export async function readStatedPictureSizeV1(file: Blob): Promise<PictureSize | undefined> {
  return (await readStatedPictureHeaderV1(file))?.size;
}

const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a] as const;

export const TEXTURE_SIGNATURE_BYTES = PNG_SIGNATURE.length;

/** 🖼️ Identifies the core mesh texture encodings from their leading bytes. */
export function textureEncodingV1(bytes: Uint8Array): "image/png" | "image/jpeg" | null {
  if (PNG_SIGNATURE.every((byte, index) => bytes[index] === byte)) return "image/png";
  if (bytes.length >= 4 && bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff) return "image/jpeg";
  return null;
}

const PNG_END = [0, 0, 0, 0, 0x49, 0x45, 0x4e, 0x44] as const;

/** 🧱️ Walks the JPEG segments to the first scan: a picture has a frame header before it and every segment inside the file. */
function hasJpegScan(bytes: Uint8Array): boolean {
  let frame = false;
  for (let at = 2; at + 4 <= bytes.length && bytes[at] === 0xff;) {
    const marker = bytes[at + 1]!;
    if (marker === 0xff) { at++; continue; }
    const length = bytes[at + 2]! * 256 + bytes[at + 3]!;
    if (marker < 0xc0 || (marker >= 0xd0 && marker <= 0xd9) || length < 2 || at + length + 4 > bytes.length) return false;
    if (marker === 0xda) return frame;
    frame ||= marker <= 0xcf && marker !== 0xc4 && marker !== 0xc8 && marker !== 0xcc;
    at += length + 2;
  }
  return false;
}

/** 🖼️ Checks signature, framing and termination for a selected companion file that is already in memory. */
export function textureFileEncodingV1(bytes: Uint8Array): "image/png" | "image/jpeg" | null {
  const format = textureEncodingV1(bytes);
  if (format === "image/png") {
    const end = bytes.length - 12;
    return end >= 33 && PNG_END.every((value, index) => bytes[end + index] === value) ? format : null;
  }
  if (format === "image/jpeg") return bytes.length >= 4 && bytes.at(-2) === 0xff && bytes.at(-1) === 0xd9 && hasJpegScan(bytes) ? format : null;
  return null;
}

const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a] as const;

export const TEXTURE_SIGNATURE_BYTES = PNG_SIGNATURE.length;

/** 🖼️ Identifies the core mesh texture encodings from their leading bytes. */
export function textureEncodingV1(bytes: Uint8Array): "image/png" | "image/jpeg" | null {
  if (PNG_SIGNATURE.every((byte, index) => bytes[index] === byte)) return "image/png";
  if (bytes.length >= 4 && bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff) return "image/jpeg";
  return null;
}

const PNG_END = [0, 0, 0, 0, 0x49, 0x45, 0x4e, 0x44] as const;

/** 🖼️ Checks signature and termination for a selected companion file that is already in memory. */
export function textureFileEncodingV1(bytes: Uint8Array): "image/png" | "image/jpeg" | null {
  const format = textureEncodingV1(bytes);
  if (format === "image/png") {
    const end = bytes.length - 12;
    return end >= 33 && PNG_END.every((value, index) => bytes[end + index] === value) ? format : null;
  }
  if (format === "image/jpeg") return bytes.length >= 4 && bytes.at(-2) === 0xff && bytes.at(-1) === 0xd9 ? format : null;
  return null;
}

/** 🧭️ EXIF orientation, the twin of `🦀️.rs`: what a JPEG or PNG declares and where each upright pixel is stored. Broken data declares nothing. */
export type Orientation = 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8;

/** 🔎️ The orientation entry of IFD0 of a TIFF block; `null` for a malformed block or none. */
export function tiffOrientation(block: Uint8Array): Orientation | null {
  const little = block[0] === 0x49 && block[1] === 0x49 && block[2] === 42 && block[3] === 0;
  if (!little && !(block[0] === 0x4d && block[1] === 0x4d && block[2] === 0 && block[3] === 42)) return null;
  const view = new DataView(block.buffer, block.byteOffset, block.byteLength);
  const short = (at: number) => at + 2 <= block.length ? view.getUint16(at, little) : null;
  const long = (at: number) => at + 4 <= block.length ? view.getUint32(at, little) : null;
  const directory = long(4);
  const entries = directory === null ? null : short(directory);
  if (directory === null || entries === null) return null;
  for (let entry = 0; entry < entries; entry++) {
    const at = directory + 2 + entry * 12;
    const tag = short(at);
    if (tag === null) return null;
    const value = short(at + 8);
    if (tag === 0x0112 && short(at + 2) === 3 && long(at + 4) === 1 && value !== null && value >= 1 && value <= 8) return value as Orientation;
  }
  return null;
}

const starts = (bytes: Uint8Array, signature: readonly number[], at = 0) => signature.every((byte, index) => bytes[at + index] === byte);

/** ⏮️ The orientation of the first `Exif` APP1 segment of a JPEG or the `eXIf` chunk of a PNG; 1 otherwise. */
export function encodedOrientation(bytes: Uint8Array): Orientation {
  if (starts(bytes, [0xff, 0xd8])) {
    let at = 2;
    for (;;) {
      while (bytes[at] === 0xff && bytes[at + 1] === 0xff) at++;
      const marker = bytes[at + 1];
      if (bytes[at] !== 0xff || marker === undefined || marker === 0xd9 || marker === 0xda) return 1;
      if (marker === 0x01 || (marker >= 0xd0 && marker <= 0xd8)) { at += 2; continue; }
      if (at + 4 > bytes.length) return 1;
      const length = bytes[at + 2]! * 256 + bytes[at + 3]!;
      if (length < 2 || at + 2 + length > bytes.length) return 1;
      if (marker === 0xe1 && starts(bytes, [0x45, 0x78, 0x69, 0x66, 0, 0], at + 4) && length >= 8) return tiffOrientation(bytes.subarray(at + 10, at + 2 + length)) ?? 1;
      at += 2 + length;
    }
  }
  if (!starts(bytes, [0x89, 0x50, 0x4e, 0x47, 13, 10, 26, 10])) return 1;
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  for (let at = 8; at + 8 <= bytes.length;) {
    const end = at + 8 + view.getUint32(at);
    if (starts(bytes, [0x65, 0x58, 0x49, 0x66], at + 4)) return end <= bytes.length ? tiffOrientation(bytes.subarray(at + 8, end)) ?? 1 : 1;
    if (starts(bytes, [0x49, 0x45, 0x4e, 0x44], at + 4)) return 1;
    at = end + 4;
  }
  return 1;
}

/** 📐️ The upright extent of a stored `width` by `height` picture. */
export function orientedSize(width: number, height: number, orientation: Orientation): [number, number] {
  return orientation >= 5 ? [height, width] : [width, height];
}

/** 🎯️ The stored pixel shown at the upright pixel `(x, y)` of a stored `width` by `height` picture. */
export function orientedSource(width: number, height: number, orientation: Orientation, x: number, y: number): [number, number] {
  switch (orientation) {
    case 1: return [x, y];
    case 2: return [width - 1 - x, y];
    case 3: return [width - 1 - x, height - 1 - y];
    case 4: return [x, height - 1 - y];
    case 5: return [y, x];
    case 6: return [y, height - 1 - x];
    case 7: return [width - 1 - y, height - 1 - x];
    case 8: return [width - 1 - y, x];
  }
}

type ExifSource = Blob | Uint8Array;
const view = async (source: ExifSource, start: number, length: number) => source instanceof Uint8Array
  ? new DataView(source.buffer, source.byteOffset + start, length)
  : new DataView(await source.slice(start, start + length).arrayBuffer());

/** 🧭️ Reads the first TIFF directory without loading image data or unrelated metadata. */
export async function readPictureExifOrientationV1(file: ExifSource, start: number, end: number): Promise<number> {
  if (end - start < 8) return 1;
  let header = await view(file, start, 8);
  if (header.getUint32(0) === 0x45786966 && header.getUint16(4) === 0) {
    start += 6;
    if (end - start < 8) return 1;
    header = await view(file, start, 8);
  }
  const little = header.getUint16(0) === 0x4949;
  if ((!little && header.getUint16(0) !== 0x4d4d) || header.getUint16(2, little) !== 42) return 1;
  const offset = header.getUint32(4, little);
  const directory = start + offset;
  if (offset < 8 || directory + 2 > end) return 1;
  const count = (await view(file, directory, 2)).getUint16(0, little);
  if (directory + 2 + count * 12 > end) return 1;
  for (let first = 0; first < count; first += 256) {
    const entries = await view(file, directory + 2 + first * 12, Math.min(256, count - first) * 12);
    for (let i = 0; i < entries.byteLength; i += 12) {
      if (entries.getUint16(i, little) !== 0x0112) continue;
      if (entries.getUint16(i + 2, little) !== 3 || entries.getUint32(i + 4, little) !== 1) return 1;
      const orientation = entries.getUint16(i + 8, little);
      return orientation >= 1 && orientation <= 8 ? orientation : 1;
    }
  }
  return 1;
}


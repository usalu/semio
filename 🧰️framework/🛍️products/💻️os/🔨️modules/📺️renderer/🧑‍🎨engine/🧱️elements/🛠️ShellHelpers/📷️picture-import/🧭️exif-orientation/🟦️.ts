const view = async (file: Blob, start: number, length: number) => new DataView(await file.slice(start, start + length).arrayBuffer());

type ExifRead = (start: number, length: number) => Promise<DataView | undefined>;

/** 🧭️ Reads Exif orientation through the caller’s bounded reader. */
export async function readPicturePagedExifOrientationV1(read: ExifRead, start: number, end: number, current: () => boolean): Promise<number | undefined> {
  if (!current()) return undefined;
  if (end - start < 8) return 1;
  let header = await read(start, 8);
  if (!header || !current()) return undefined;
  if (header.getUint32(0) === 0x45786966 && header.getUint16(4) === 0) {
    start += 6;
    if (end - start < 8) return 1;
    header = await read(start, 8);
    if (!header || !current()) return undefined;
  }
  const little = header.getUint16(0) === 0x4949;
  if ((!little && header.getUint16(0) !== 0x4d4d) || header.getUint16(2, little) !== 42) return 1;
  const offset = header.getUint32(4, little);
  const directory = start + offset;
  if (offset < 8 || directory + 2 > end) return 1;
  const size = await read(directory, 2);
  if (!size || !current()) return undefined;
  const count = size.getUint16(0, little);
  if (directory + 2 + count * 12 > end) return 1;
  for (let first = 0; first < count; first += 256) {
    const entries = await read(directory + 2 + first * 12, Math.min(256, count - first) * 12);
    if (!entries || !current()) return undefined;
    for (let i = 0; i < entries.byteLength; i += 12) {
      if (entries.getUint16(i, little) !== 0x0112) continue;
      if (entries.getUint16(i + 2, little) !== 3 || entries.getUint32(i + 4, little) !== 1) return 1;
      const orientation = entries.getUint16(i + 8, little);
      return orientation >= 1 && orientation <= 8 ? orientation : 1;
    }
  }
  return 1;
}

/** 🧭️ Reads orientation from a bounded Exif record without reading picture pixels. */
export function readPictureExifOrientationV1(file: Blob, start: number, end: number, current: () => boolean = () => true): Promise<number> {
  if (start < 0 || end > file.size) return Promise.resolve(1);
  return readPicturePagedExifOrientationV1((offset, length) => view(file, offset, length), start, end, current).then(orientation => orientation ?? 1);
}

/** 📎️ Reads orientation from bytes already captured by the picture header reader. */
export function readPictureHeaderExifOrientationV1(bytes: DataView, start: number, end: number, current: () => boolean): Promise<number> {
  if (start < 0 || end > bytes.byteLength) return Promise.resolve(1);
  const read: ExifRead = async (offset, length) => new DataView(bytes.buffer, bytes.byteOffset + offset, length);
  return readPicturePagedExifOrientationV1(read, start, end, current).then(orientation => orientation ?? 1);
}

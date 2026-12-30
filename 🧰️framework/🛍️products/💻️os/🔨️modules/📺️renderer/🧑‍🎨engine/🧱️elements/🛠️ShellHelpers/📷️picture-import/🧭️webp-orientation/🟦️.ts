const view = async (file: Blob, start: number, length: number) => new DataView(await file.slice(start, start + length).arrayBuffer());

/** 🧭️ Reads the first TIFF directory without loading image data or unrelated metadata. */
async function exifOrientation(file: Blob, start: number, end: number): Promise<number> {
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

/** 🖼️ Walks padded RIFF chunks inside the declared WebP extent. */
export async function readWebpOrientationV1(file: Blob): Promise<number> {
  if (file.size < 12) return 1;
  const header = await view(file, 0, 12);
  if (header.getUint32(0) !== 0x52494646 || header.getUint32(8) !== 0x57454250) return 1;
  const end = Math.min(file.size, 8 + header.getUint32(4, true));
  for (let at = 12; at + 8 <= end;) {
    const chunk = await view(file, at, 8);
    const length = chunk.getUint32(4, true);
    at += 8;
    if (at + length > end) return 1;
    if (chunk.getUint32(0) === 0x45584946) return exifOrientation(file, at, at + length);
    at += length + (length & 1);
  }
  return 1;
}

/** 🔄️ Maps the source axes to the upright preview, including reflected orientations. */
export function drawPictureOrientationV1(context: OffscreenCanvasRenderingContext2D, bitmap: ImageBitmap, width: number, height: number, orientation: number): void {
  if (orientation === 1) return context.drawImage(bitmap, 0, 0, width, height);
  context.save();
  try {
    switch (orientation) {
      case 2: context.transform(-1, 0, 0, 1, width, 0); break;
      case 3: context.transform(-1, 0, 0, -1, width, height); break;
      case 4: context.transform(1, 0, 0, -1, 0, height); break;
      case 5: context.transform(0, 1, 1, 0, 0, 0); break;
      case 6: context.transform(0, 1, -1, 0, width, 0); break;
      case 7: context.transform(0, -1, -1, 0, width, height); break;
      case 8: context.transform(0, -1, 1, 0, 0, height); break;
    }
    const transpose = orientation >= 5 && orientation <= 8;
    context.drawImage(bitmap, 0, 0, transpose ? height : width, transpose ? width : height);
  } finally {
    context.restore();
  }
}

import { jpegSegmentsV1, STILL_RECORDS_MAXIMUM_BYTES } from "../🎞️media-import/🖼️still-preparation/🟦️.ts";
import { readPictureExifOrientationV1, readPictureHeaderExifOrientationV1 } from "../📷️picture-import/🧭️exif-orientation/🟦️.ts";

/** 🔁️ Reads the Exif orientation that determines a PNG or JPEG preview’s displayed axes. */
export async function readPendingStillOrientationV1(file: Blob, bytes: Uint8Array, current: () => boolean): Promise<number | undefined> {
  if (!current()) return undefined;
  if (bytes[0] === 0xff && bytes[1] === 0xd8) {
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    for (const { marker, start, end } of jpegSegmentsV1(bytes)) {
      if (marker === 0xe1 && end - start >= 6 && view.getUint32(start) === 0x45786966 && view.getUint16(start + 4) === 0) {
        return readPictureHeaderExifOrientationV1(view, start, end, current);
      }
      if (marker === 0xda) return 1;
    }
    return undefined;
  }
  if (bytes.length >= 8 && new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).getBigUint64(0) === 0x89504e470d0a1a0an) {
    const records = new DataView(await file.slice(0, STILL_RECORDS_MAXIMUM_BYTES).arrayBuffer());
    for (let at = 8; at + 12 <= records.byteLength && current();) {
      const length = records.getUint32(at);
      const kind = records.getUint32(at + 4);
      const end = at + 8 + length;
      if (end + 4 > file.size || kind === 0x49454e44) break;
      if (kind === 0x65584966) {
        return end <= records.byteLength
          ? readPictureHeaderExifOrientationV1(records, at + 8, end, current)
          : readPictureExifOrientationV1(file, at + 8, end, current);
      }
      at = end + 4;
    }
  }
  return undefined;
}

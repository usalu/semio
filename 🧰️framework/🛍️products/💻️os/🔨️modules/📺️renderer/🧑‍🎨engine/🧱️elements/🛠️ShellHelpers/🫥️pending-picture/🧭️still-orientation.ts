import { jpegSegmentsV1 } from "../🎞️media-import/🖼️still-preparation/🟦️.ts";
import { readPictureExifOrientationV1 } from "../📷️picture-import/🧭️exif-orientation/🟦️.ts";

/** 🧭️ Reads JPEG orientation from the already bounded dimensions header. */
export async function readPendingStillOrientationV1(_file: Blob, bytes: Uint8Array, current: () => boolean): Promise<number | undefined> {
  if (!current()) return undefined;
  for (const { marker, start, end } of jpegSegmentsV1(bytes)) {
    if (!current()) return undefined;
    if (marker === 0xda) break;
    if (marker !== 0xe1 || end - start < 6 || bytes[start] !== 0x45 || bytes[start + 1] !== 0x78 || bytes[start + 2] !== 0x69 || bytes[start + 3] !== 0x66 || bytes[start + 4] !== 0 || bytes[start + 5] !== 0) continue;
    const orientation = await readPictureExifOrientationV1(bytes, start, end);
    return current() ? orientation : undefined;
  }
  return undefined;
}

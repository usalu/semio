/** 🖼️ Shrinks picked photographs to the size an app declared before they cross to the app: the browser decodes and scales natively, and the camera's own records travel along.
 *
 * The camera records of a [JPEG](https://www.w3.org/Graphics/JPEG/itu-t81.pdf) are its APP1 segments ([Exif](https://www.cipa.jp/std/documents/download_e.html?DC-008-Translation-2023-E), XMP). The pixels keep the stored orientation, so the orientation record stays true.
 */

/** 📏️ The most camera records one photo carries along, in bytes. */
export const STILL_RECORDS_MAXIMUM_BYTES = 256 * 1024;
/** ⚖️ The stored size a prepared photo aims for: every byte enters the document's history, and a preview carries at most 1 MiB. */
export const STILL_TARGET_BYTES = 900_000;
const STILL_QUALITIES = [0.92, 0.86, 0.78, 0.68, 0.55];
const DATA_PICTURE = /(^|[^a-z])(mask|depth|disparity|confidence)([^a-z]|$)/iu;

/** 🔎️ What a picture's own header says: a photograph may be scaled and stored as JPEG; anything else (16-bit, palette, unknown) is data and stays as it is. `alpha` asks for a look at the pixels: only an opaque picture is a photograph. */
export function photographSizeV1(bytes: Uint8Array, name: string): { readonly width: number; readonly height: number; readonly alpha: boolean } | null {
  if (DATA_PICTURE.test(name)) return null;
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (bytes.length > 33 && view.getUint32(0) === 0x89504e47) return bytes[24] === 8 && (bytes[25] === 2 || bytes[25] === 6) ? { width: view.getUint32(16), height: view.getUint32(20), alpha: bytes[25] === 6 } : null;
  for (const { marker, start, end } of jpegSegmentsV1(bytes)) {
    const frame = marker >= 0xc0 && marker <= 0xcf && marker !== 0xc4 && marker !== 0xc8 && marker !== 0xcc;
    if (frame) return end - start >= 6 && bytes[start] === 8 ? { width: view.getUint16(start + 3), height: view.getUint16(start + 1), alpha: false } : null;
  }
  return null;
}

/** 🧾️ The segments of a JPEG up to its picture data; none for any other file. */
export function* jpegSegmentsV1(bytes: Uint8Array): Generator<{ readonly marker: number; readonly start: number; readonly end: number }> {
  if (bytes[0] !== 0xff || bytes[1] !== 0xd8) return;
  for (let at = 2; at + 4 <= bytes.length && bytes[at] === 0xff; ) {
    const marker = bytes[at + 1]!;
    if (marker === 0xff) { at += 1; continue; }
    const length = (bytes[at + 2]! << 8) | bytes[at + 3]!;
    if (length < 2 || at + 2 + length > bytes.length) return;
    yield { marker, start: at + 4, end: at + 2 + length };
    if (marker === 0xda) return;
    at += 2 + length;
  }
}

/** 🧬️ Puts the camera records of `original` into the re-encoded `scaled` JPEG, right after its start marker. */
export function withCameraRecordsV1(original: Uint8Array, scaled: Uint8Array): Uint8Array<ArrayBuffer> {
  const records: Uint8Array[] = [];
  let carried = 0;
  for (const { marker, start, end } of jpegSegmentsV1(original)) {
    if (marker !== 0xe1 || carried + end - start + 4 > STILL_RECORDS_MAXIMUM_BYTES) continue;
    records.push(original.subarray(start - 4, end));
    carried += end - start + 4;
  }
  const whole = new Uint8Array(scaled.length + carried);
  whole.set(scaled.subarray(0, 2));
  let at = 2;
  for (const record of records) { whole.set(record, at); at += record.length; }
  whole.set(scaled.subarray(2), at);
  return whole;
}

/** 🎚️ Encodes from the best quality downwards until the result fits {@link STILL_TARGET_BYTES}; the last one is kept even when it does not. */
export async function firstFittingV1<Encoded extends { readonly size: number }>(qualities: readonly number[], encode: (quality: number) => Promise<Encoded | null>): Promise<Encoded | null> {
  let encoded: Encoded | null = null;
  for (const quality of qualities) {
    encoded = await encode(quality);
    if (encoded === null || encoded.size <= STILL_TARGET_BYTES) return encoded;
  }
  return encoded;
}

/** 🪟️ Whether every pixel of an RGBA raster is fully opaque. */
export function opaqueV1(rgba: Uint8ClampedArray): boolean {
  for (let at = 3; at < rgba.length; at += 4) if (rgba[at] !== 255) return false;
  return true;
}

/** 🔻️ Answers `file` scaled to `maxLongEdgePx` when it is a larger photograph or weighs more than {@link STILL_TARGET_BYTES}, otherwise `file` itself; a picture the browser cannot decode stays as it is, so the app can refuse it in its own words. */
export async function prepareStillV1(file: File, maxLongEdgePx: number): Promise<File> {
  if (!(maxLongEdgePx > 0) || typeof createImageBitmap !== "function") return file;
  const size = photographSizeV1(new Uint8Array(await file.slice(0, 1024 * 1024).arrayBuffer()), file.name);
  if (size === null || (Math.max(size.width, size.height) <= maxLongEdgePx && file.size <= STILL_TARGET_BYTES)) return file;
  try {
    const scale = Math.min(1, maxLongEdgePx / Math.max(size.width, size.height));
    const width = Math.max(1, Math.round(size.width * scale)), height = Math.max(1, Math.round(size.height * scale));
    const bitmap = await createImageBitmap(file, { imageOrientation: "none", resizeWidth: width, resizeHeight: height, resizeQuality: "high" });
    const canvas = document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;
    const context = canvas.getContext("2d", { willReadFrequently: size.alpha })!;
    context.drawImage(bitmap, 0, 0, width, height);
    bitmap.close();
    if (size.alpha && !opaqueV1(context.getImageData(0, 0, width, height).data)) return file;
    const encode = (from: HTMLCanvasElement) => (quality: number) => new Promise<Blob | null>((settle) => from.toBlob(settle, "image/jpeg", quality));
    let scaled = await firstFittingV1(STILL_QUALITIES, encode(canvas));
    for (let smaller = 0.85; scaled !== null && scaled.size > STILL_TARGET_BYTES && smaller > 0.4; smaller -= 0.15) {
      const reduced = document.createElement("canvas");
      reduced.width = Math.max(1, Math.round(width * smaller));
      reduced.height = Math.max(1, Math.round(height * smaller));
      reduced.getContext("2d")!.drawImage(canvas, 0, 0, reduced.width, reduced.height);
      scaled = await encode(reduced)(STILL_QUALITIES.at(-1)!);
    }
    if (scaled === null || scaled.size >= file.size) return file;
    const whole = withCameraRecordsV1(new Uint8Array(await file.slice(0, 1024 * 1024).arrayBuffer()), new Uint8Array(await scaled.arrayBuffer()));
    return new File([whole], file.name, { type: "image/jpeg", lastModified: file.lastModified });
  } catch {
    return file;
  }
}

/** 🗂️ {@link prepareStillV1} for a whole selection, one picture at a time so that only one is held decoded. */
export async function prepareStillsV1(files: readonly File[], maxLongEdgePx: number, signal?: AbortSignal): Promise<readonly File[]> {
  const prepared: File[] = [];
  for (const file of files) {
    signal?.throwIfAborted();
    prepared.push(await prepareStillV1(file, maxLongEdgePx));
  }
  return prepared;
}

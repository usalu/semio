import { readPicturePagedExifOrientationV1 } from "../🧭️exif-orientation/🟦️.ts";

const WEBP_METADATA_PAGE_BYTES = 4096;

type WebpScan = Readonly<{ current: () => boolean; prefix: Uint8Array; maximumReads: number }>;

type WebpOrientation = Readonly<{ orientation: number; exif?: number; featureFlags?: number }>;

const uprightWebp = { orientation: 1 };

/** 🔎️ Reads EXIF orientation without decoding the image. */
export async function readWebpOrientationV1(file: Blob): Promise<number> {
  return (await scanWebpOrientation(file))?.orientation ?? 1;
}

/** 🪞️ Gives the browser an orientation-neutral WebP and the transform to apply after decoding. */
export function prepareWebpDecodeV1(file: Blob): Promise<Readonly<{ source: Blob; orientation: number }>>;
export function prepareWebpDecodeV1(file: Blob, options: WebpScan): Promise<Readonly<{ source: Blob; orientation: number }> | undefined>;
export async function prepareWebpDecodeV1(file: Blob, options?: WebpScan) {
  const metadata = await scanWebpOrientation(file, options);
  if (!metadata || (options && !options.current())) return undefined;
  const { orientation, exif, featureFlags } = metadata;
  if (orientation === 1 || exif === undefined) {
    return { source: file.type === "image/webp" ? file : new Blob([file], { type: "image/webp" }), orientation };
  }
  const header = featureFlags === undefined ? [file.slice(0, exif)]
    : [file.slice(0, 20), Uint8Array.of(featureFlags & ~8), file.slice(21, exif)];
  const source = new Blob([...header, Uint8Array.of(74, 85, 78, 75), file.slice(exif + 4)], { type: "image/webp" });
  return { source, orientation };
}

/** 🖼️ Walks padded RIFF chunks in bounded reads, using any bytes already held by the caller. */
async function scanWebpOrientation(file: Blob, options?: WebpScan): Promise<WebpOrientation | undefined> {
  const current = options?.current ?? (() => true);
  let page = options?.prefix ?? new Uint8Array();
  let first = 0, end = file.size, reads = 0;
  const cached = (at: number, length: number) => at >= first && at + length <= first + page.byteLength
    ? new DataView(page.buffer, page.byteOffset + at - first, length) : undefined;
  const read = async (at: number, length: number) => {
    if (!current()) return undefined;
    const hit = cached(at, length);
    if (hit) return hit;
    if (at + length > end || reads >= (options?.maximumReads ?? Infinity)) return undefined;
    reads++;
    const bytes = await file.slice(at, Math.min(end, at + Math.max(length, WEBP_METADATA_PAGE_BYTES))).arrayBuffer();
    if (!current()) return undefined;
    first = at;
    page = new Uint8Array(bytes);
    return cached(at, length);
  };
  if (!current()) return undefined;
  if (file.size < 12) return uprightWebp;
  const header = await read(0, 12);
  if (!header || !current()) return undefined;
  if (header.getUint32(0) !== 0x52494646 || header.getUint32(8) !== 0x57454250) return uprightWebp;
  end = Math.min(file.size, 8 + header.getUint32(4, true));
  let featureFlags: number | undefined;
  for (let at = 12; at + 8 <= end;) {
    if (!current()) return undefined;
    const chunk = cached(at, 8) ?? await read(at, 8);
    if (!chunk || !current()) return undefined;
    const length = chunk.getUint32(4, true);
    const type = chunk.getUint32(0);
    const payload = at + 8;
    if (payload + length > end) return uprightWebp;
    if (at === 12 && type === 0x56503858 && length >= 1) {
      const flags = cached(payload, 1) ?? await read(payload, 1);
      if (!flags) return undefined;
      featureFlags = flags.getUint8(0);
    }
    if (type === 0x45584946) {
      const orientation = await readPicturePagedExifOrientationV1(read, payload, payload + length, current);
      return orientation === undefined ? undefined : { orientation, exif: at, featureFlags };
    }
    at = payload;
    at += length + (length & 1);
  }
  return uprightWebp;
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

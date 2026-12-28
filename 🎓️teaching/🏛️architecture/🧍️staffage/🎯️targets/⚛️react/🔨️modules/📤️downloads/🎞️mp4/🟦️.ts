/** 🎞️ The shared first-party MP4 path for browsers without an AVC recorder. */
import type { EncodedClip, EncodeOptions, Text } from "@teaching/staffage";
import { canRasterise } from "../🖼️raster/🟦️.ts";

type FrameSize = { readonly widthPx: number; readonly heightPx: number };
const MAX_SAMPLE_BYTES = 128 * 1024 * 1024;
const MAX_BYTES_PER_MACROBLOCK = 640;

/** 🔎️ Checks the browser's ability to render and read back PNG frames. */
export function canEncodeBrowserMp4(): boolean {
  const canDecode = typeof createImageBitmap === "function" || (typeof Image === "function" && typeof Image.prototype.decode === "function");
  return canDecode && canRasterise();
}

/** 📦️ Bounds the retained AVC samples and protects the subsequent MP4 assembly allocation. */
export function browserMp4Fits({ widthPx, heightPx }: FrameSize, frameCount: number): boolean {
  const blocks = Math.ceil(widthPx / 16) * Math.ceil(heightPx / 16);
  return blocks * frameCount * MAX_BYTES_PER_MACROBLOCK <= MAX_SAMPLE_BYTES;
}

/** 📏️ Explains how to make an oversized first-party encode fit. */
export const BROWSER_MP4_LIMIT: Text = {
  en: "This MP4 is too large for the built-in encoder. Reduce the resolution, frame rate or duration.",
  de: "Diese MP4 ist zu groß für den integrierten Encoder. Verringere die Auflösung, Bildrate oder Dauer.",
};

async function drawPng(png: Uint8Array, context: CanvasRenderingContext2D, width: number, height: number, signal?: AbortSignal): Promise<void> {
  const blob = new Blob([png as BlobPart], { type: "image/png" });
  context.clearRect(0, 0, width, height);
  if (typeof createImageBitmap === "function") {
    const bitmap = await createImageBitmap(blob);
    try { signal?.throwIfAborted(); context.drawImage(bitmap, 0, 0, width, height); }
    finally { bitmap.close(); }
    return;
  }
  const url = URL.createObjectURL(blob);
  try {
    const image = new Image();
    image.src = url;
    await image.decode();
    signal?.throwIfAborted();
    context.drawImage(image, 0, 0, width, height);
  } finally { URL.revokeObjectURL(url); }
}

/** 🎥️ Converts a stream of PNG frames into a constant-rate H.264 MP4. */
export async function encodeBrowserMp4(frames: AsyncIterable<Uint8Array>, size: FrameSize, options: EncodeOptions): Promise<EncodedClip> {
  if (!browserMp4Fits(size, options.frameCount)) throw new RangeError(BROWSER_MP4_LIMIT.en);
  const signal = options.control?.signal;
  signal?.throwIfAborted();
  const { widthPx: width, heightPx: height } = size;
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext("2d");
  if (context === null) throw new Error("Canvas is unavailable for MP4 encoding");
  const images = (async function* () {
    for await (const png of frames) {
      signal?.throwIfAborted();
      await drawPng(png, context, width, height, signal);
      yield context.getImageData(0, 0, width, height);
    }
  })();
  const { encodeClip } = await import("../../../../../🔨️modules/📤️export/🎥️video/🟦️.ts");
  return encodeClip(images, "mp4", options);
}

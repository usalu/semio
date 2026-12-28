/** 📸️ Encodes the active model framebuffer and any transparent overlays as a PNG. */

/** 🖼️ A top-row-first RGBA framebuffer in device pixels. */
export type ViewportPixels = { readonly width: number; readonly height: number; readonly pixels: Uint8ClampedArray<ArrayBuffer> };

/** 📦️ Encodes a captured viewport, compositing overlay canvases in order. */
export async function encodeViewportPng(snapshot: ViewportPixels, layers: readonly HTMLCanvasElement[] = [], signal?: AbortSignal): Promise<Blob> {
  signal?.throwIfAborted();
  const { width, height, pixels } = snapshot;
  if (!Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width <= 0 || height <= 0 || pixels.length !== width * height * 4) throw new RangeError("Invalid viewport pixels");
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext("2d");
  if (context === null) throw new Error("PNG canvas unavailable");
  context.putImageData(new ImageData(pixels, width, height), 0, 0);
  for (const layer of layers) context.drawImage(layer, 0, 0, width, height);
  return new Promise((resolve, reject) => {
    let settled = false;
    const finish = (error?: unknown, blob?: Blob): void => {
      if (settled) return;
      settled = true;
      signal?.removeEventListener("abort", abort);
      if (error !== undefined) reject(error); else resolve(blob!);
    };
    const abort = (): void => finish(signal?.reason ?? new DOMException("Aborted", "AbortError"));
    signal?.addEventListener("abort", abort, { once: true });
    if (signal?.aborted) { abort(); return; }
    try { canvas.toBlob((blob) => blob === null ? finish(new Error("PNG encoding failed")) : finish(undefined, blob), "image/png"); }
    catch (error) { finish(error); }
  });
}

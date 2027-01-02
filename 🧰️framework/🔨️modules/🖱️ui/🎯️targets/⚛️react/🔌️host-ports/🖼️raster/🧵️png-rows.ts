import { crc32 } from "../../../../../🗜️deflate/🎒️zip/🟦️.ts";

const PNG_SIGNATURE = new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10]);
function chunk(type: string, data: Uint8Array): Uint8Array<ArrayBuffer> {
  const result = new Uint8Array(data.length + 12);
  const view = new DataView(result.buffer);
  view.setUint32(0, data.length);
  for (let i = 0; i < 4; i++) result[i + 4] = type.charCodeAt(i);
  result.set(data, 8);
  view.setUint32(data.length + 8, crc32(result.subarray(4, data.length + 8)));
  return result;
}

/** 📏️ Writes a PNG density chunk for the requested dots per inch. */
export function rasterPngDensityChunk(resolution: number): Uint8Array<ArrayBuffer> {
  const ppm = Math.round(resolution / 0.0254);
  if (!Number.isSafeInteger(ppm) || ppm < 1 || ppm > 0xffffffff) throw new RangeError("Invalid PNG resolution");
  const payload = new Uint8Array(9);
  const fields = new DataView(payload.buffer);
  fields.setUint32(0, ppm);
  fields.setUint32(4, ppm);
  payload[8] = 1;
  return chunk("pHYs", payload);
}

/** 🧵 Encodes top-down, straight-alpha RGBA rows without retaining the uncompressed image. Resolution is in dots per inch. */
export function createRasterPngRows(width: number, height: number, resolution: number, signal?: AbortSignal) {
  signal?.throwIfAborted();
  if (!Number.isInteger(width) || !Number.isInteger(height) || width < 1 || height < 1 || width > 0x7fffffff || height > 0x7fffffff || !Number.isSafeInteger(width * 4 + 1)) {
    throw new RangeError("Invalid PNG dimensions");
  }
  const ihdr = new Uint8Array(13);
  const header = new DataView(ihdr.buffer);
  header.setUint32(0, width);
  header.setUint32(4, height);
  ihdr.set([8, 6, 0, 0, 0], 8);
  const parts: BlobPart[] = [PNG_SIGNATURE, chunk("IHDR", ihdr), rasterPngDensityChunk(resolution)];
  const stream = new CompressionStream("deflate");
  const writer = stream.writable.getWriter();
  const reader = stream.readable.getReader();
  let count = 0;
  let state: "open" | "finishing" | "finished" | "cancelled" = "open";
  let busy = false;
  let failure: unknown;
  const abortReason = () => signal?.reason ?? new DOMException("PNG encoding cancelled", "AbortError");
  const detach = () => signal?.removeEventListener("abort", onAbort);
  const drain = (async () => {
    try {
      while (true) {
        const result = await reader.read();
        if (result.done) break;
        parts.push(chunk("IDAT", result.value));
      }
    } catch (error) {
      failure ??= error;
      void writer.abort(error).catch(() => {});
    }
  })();
  let cancellation: Promise<void> | undefined;
  const release = () => {
    reader.releaseLock();
    writer.releaseLock();
  };
  function cancel(reason?: unknown): Promise<void> {
    if (state === "finished") return Promise.resolve();
    if (cancellation) return cancellation;
    state = "cancelled";
    failure ??= reason ?? new DOMException("PNG encoding cancelled", "AbortError");
    detach();
    cancellation = Promise.allSettled([writer.abort(failure), reader.cancel(failure), drain]).then(() => {
      parts.length = 0;
      release();
    });
    return cancellation;
  }
  function onAbort() { void cancel(abortReason()); }
  signal?.addEventListener("abort", onAbort, { once: true });
  function check() {
    if (failure !== undefined) throw failure;
    if (state !== "open") throw new Error("PNG encoder is not open");
    if (busy) throw new Error("PNG encoder is busy");
  }
  return {
    async write(pixels: Uint8ClampedArray, rows: number): Promise<void> {
      check();
      if (!Number.isInteger(rows) || rows < 1 || count + rows > height || pixels.length !== width * rows * 4) throw new RangeError("Invalid PNG row data");
      busy = true;
      try {
        const stride = width * 4;
        const batchRows = Math.max(1, Math.floor(1048576 / (stride + 1)));
        for (let start = 0; start < rows; start += batchRows) {
          if (failure !== undefined) throw failure;
          const batch = Math.min(batchRows, rows - start);
          const raw = new Uint8Array((stride + 1) * batch);
          for (let row = 0; row < batch; row++) raw.set(pixels.subarray((start + row) * stride, (start + row + 1) * stride), row * (stride + 1) + 1);
          await writer.write(raw);
        }
        if (failure !== undefined) throw failure;
        count += rows;
      } catch (error) {
        await cancel(error);
        throw error;
      } finally {
        busy = false;
      }
    },
    async finish(): Promise<Blob> {
      check();
      if (count !== height) {
        const error = new Error("PNG is missing rows");
        await cancel(error);
        throw error;
      }
      state = "finishing";
      try {
        await writer.close();
        await drain;
        if (failure !== undefined) throw failure;
        parts.push(chunk("IEND", new Uint8Array()));
        const blob = new Blob(parts, { type: "image/png" });
        parts.length = 0;
        state = "finished";
        detach();
        release();
        return blob;
      } catch (error) {
        await cancel(error);
        throw error;
      }
    },
    cancel,
  };
}

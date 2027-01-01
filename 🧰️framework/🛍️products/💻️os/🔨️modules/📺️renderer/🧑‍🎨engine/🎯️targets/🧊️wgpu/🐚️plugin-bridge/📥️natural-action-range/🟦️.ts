/** 📖️ Borrows bounded ranges of a picked file until the browser actor settles its natural source. */
import { NATURAL_SOURCE_READ_CHUNK_BYTES, NATURAL_SOURCE_TRANSPORT_MAXIMUM_BYTES, type NaturalSourceFileV1 } from "../../../../🧱️elements/🔌️PluginRuntime/📚️natural-source/🟦️.ts";

export type WgpuPickedNaturalSourceV1 = Readonly<{
  size: number;
  read: (start: number, end: number) => Promise<Uint8Array>;
  release: () => Promise<void>;
}>;

export async function withWgpuPickedNaturalSourceV1<T>(
  range: WgpuPickedNaturalSourceV1,
  cancelled: () => boolean,
  run: (file: NaturalSourceFileV1, signal: AbortSignal) => Promise<T>,
): Promise<T> {
  const controller = new AbortController();
  const refresh = () => { if (cancelled()) controller.abort(); };
  let reading: Promise<ArrayBuffer> | undefined;
  let polling: ReturnType<typeof setInterval> | undefined;
  try {
    if (!Number.isSafeInteger(range.size) || range.size < 1 || range.size > NATURAL_SOURCE_TRANSPORT_MAXIMUM_BYTES) {
      throw new RangeError("wgpu-natural-source.extent");
    }
    refresh();
    controller.signal.throwIfAborted();
    polling = setInterval(refresh, 16);
    return await run({
      size: range.size,
      slice: (start, end) => ({
        arrayBuffer: async () => {
          refresh();
          controller.signal.throwIfAborted();
          if (!Number.isSafeInteger(start) || !Number.isSafeInteger(end) || start < 0 || end <= start ||
              end > range.size || end - start > NATURAL_SOURCE_READ_CHUNK_BYTES || reading) {
            throw new RangeError("wgpu-natural-source.range");
          }
          reading = range.read(start, end).then(bytes => {
            if (!(bytes instanceof Uint8Array) || bytes.byteLength !== end - start) throw new RangeError("wgpu-natural-source.file-changed");
            if (bytes.buffer instanceof ArrayBuffer && bytes.byteOffset === 0 && bytes.byteLength === bytes.buffer.byteLength) return bytes.buffer;
            return Uint8Array.from(bytes).buffer;
          });
          try {
            const bytes = await reading;
            refresh();
            controller.signal.throwIfAborted();
            return bytes;
          } finally {
            reading = undefined;
          }
        },
      }),
    }, controller.signal);
  } finally {
    if (polling !== undefined) clearInterval(polling);
    await reading?.catch(() => undefined);
    await range.release();
  }
}

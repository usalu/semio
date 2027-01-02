import { NATURAL_SOURCE_READ_CHUNK_BYTES, type NaturalSourceFileV1 } from "../../../../🧱️elements/🔌️PluginRuntime/📚️natural-source/🟦️.ts";

export type WgpuPickedNaturalSourceV1 = Readonly<{
  size: number;
  read: (start: number, end: number) => Promise<Uint8Array>;
  release: () => Promise<void>;
}>;

/** 📥️ Holds the picked source until the sender and every host read have retired. */
export async function withWgpuPickedNaturalSourceV1<T>(range: WgpuPickedNaturalSourceV1, cancelled: () => boolean, send: (file: NaturalSourceFileV1, signal: AbortSignal) => Promise<T>): Promise<T> {
  const controller = new AbortController();
  const reads = new Set<Promise<unknown>>();
  let closed = false;
  const check = () => { if (closed || cancelled()) controller.abort(); controller.signal.throwIfAborted(); };
  const poll = setInterval(() => { try { check(); } catch { controller.abort(); } }, 16);
  const file: NaturalSourceFileV1 = {
    size: range.size,
    slice: (start, end) => ({
      arrayBuffer: () => {
        const read = (async () => {
          check();
          if (!Number.isSafeInteger(range.size) || range.size < 0 || !Number.isSafeInteger(start) || !Number.isSafeInteger(end) || start < 0 || end < start || end > range.size || end - start > NATURAL_SOURCE_READ_CHUNK_BYTES) throw new RangeError("natural-source.range");
          const bytes = await range.read(start, end);
          check();
          if (!(bytes instanceof Uint8Array) || bytes.byteLength !== end - start) throw new Error("natural-source.file-changed");
          return bytes.slice().buffer;
        })();
        reads.add(read);
        void read.then(() => reads.delete(read), () => reads.delete(read));
        return read;
      },
    }),
  };
  let failed = false;
  try {
    check();
    const result = await send(file, controller.signal);
    check();
    return result;
  } catch (error) {
    failed = true;
    throw error;
  } finally {
    clearInterval(poll);
    closed = true;
    controller.abort();
    await Promise.allSettled(reads);
    try { await range.release(); } catch (error) { if (!failed) throw error; }
  }
}

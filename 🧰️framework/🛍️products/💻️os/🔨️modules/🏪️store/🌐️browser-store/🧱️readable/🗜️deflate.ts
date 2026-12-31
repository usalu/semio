/** 🗜️ Bounded, transactional raw-DEFLATE validation for a compressed SPR edit payload. */

import { crc32cUpdate, REC_EDIT } from "../../../📡️spr/📜️history/📇️head/🟦️.ts";

const MAX_FRAME_BYTES = 128 * 1024 * 1024;
const CHUNK_BYTES = 64 * 1024;

type EditValidationSink<T> = Readonly<{
  write: (chunk: Uint8Array) => void | Promise<void>;
  finish: () => T | Promise<T>;
}>;

function cancelled(signal?: AbortSignal): void {
  if (signal?.aborted) throw new DOMException("Compressed edit validation cancelled", "AbortError");
}

async function waitFor<T>(operation: T | Promise<T>, signal?: AbortSignal): Promise<T> {
  cancelled(signal);
  if (!signal) return await operation;
  return await new Promise<T>((resolve, reject) => {
    const abort = () => { signal.removeEventListener("abort", abort); reject(new DOMException("Compressed edit validation cancelled", "AbortError")); };
    signal.addEventListener("abort", abort, { once: true });
    Promise.resolve(operation).then(
      value => { signal.removeEventListener("abort", abort); resolve(value); },
      error => { signal.removeEventListener("abort", abort); reject(error); },
    );
    if (signal.aborted) abort();
  });
}

function extent(payload: Uint8Array): readonly [number, number] {
  let value = 0n;
  for (let index = 0; index < 10; index++) {
    const byte = payload[index];
    if (byte === undefined || index === 9 && byte > 1) throw new RangeError("Invalid compressed edit extent");
    value |= BigInt(byte & 0x7f) << BigInt(index * 7);
    if ((byte & 0x80) === 0) {
      if (value > BigInt(MAX_FRAME_BYTES)) throw new RangeError("Compressed edit extent exceeds document frame policy");
      return [Number(value), index + 1];
    }
  }
  throw new RangeError("Invalid compressed edit extent");
}

/** 🧵️ Feeds tentative chunks to a validator; only its final result is published after complete validation.
 * The caller retains the immutable payload and must not publish effects from `write` or `finish`.
 */
export async function validateCompressedEditV1<T>(
  flags: number, payload: Uint8Array, sink: EditValidationSink<T>, signal?: AbortSignal, expectedCrc?: number,
): Promise<T> {
  cancelled(signal);
  if (!Number.isInteger(flags) || flags < 0 || flags > 255 || (flags & 1) === 0 || ((flags >> 2) & 7) !== 1)
    throw new RangeError("Unsupported compressed edit codec");
  if (expectedCrc !== undefined && (!Number.isInteger(expectedCrc) || expectedCrc < 0 || expectedCrc > 0xffffffff)) throw new RangeError("Invalid compressed edit CRC");
  if (payload.byteLength + 2 > MAX_FRAME_BYTES) throw new RangeError("Compressed edit exceeds document frame policy");
  const [expected, start] = extent(payload);
  let position = start, produced = 0;
  let crc = expectedCrc === undefined ? 0 : crc32cUpdate(crc32cUpdate(0xffffffff, Uint8Array.of(REC_EDIT, flags)), payload.subarray(0, start));
  const input = new ReadableStream<BufferSource>({
    pull(controller) {
      if (signal?.aborted) { controller.error(new DOMException("Compressed edit validation cancelled", "AbortError")); return; }
      if (position === payload.length) { controller.close(); return; }
      const end = Math.min(position + CHUNK_BYTES, payload.length);
      const chunk = new Uint8Array(payload.subarray(position, end));
      if (expectedCrc !== undefined) crc = crc32cUpdate(crc, chunk);
      controller.enqueue(chunk);
      position = end;
    },
  });
  const reader = input.pipeThrough(new DecompressionStream("deflate-raw" as ConstructorParameters<typeof DecompressionStream>[0])).getReader();
  const abort = () => { void reader.cancel().catch(() => {}); };
  signal?.addEventListener("abort", abort, { once: true });
  try {
    cancelled(signal);
    for (;;) {
      const next = await reader.read();
      cancelled(signal);
      if (next.done) break;
      if (next.value.byteLength > expected - produced) throw new RangeError("Compressed edit exceeds its declared extent");
      for (let offset = 0; offset < next.value.byteLength; offset += CHUNK_BYTES) {
        cancelled(signal);
        const chunk = next.value.subarray(offset, Math.min(offset + CHUNK_BYTES, next.value.byteLength));
        produced += chunk.byteLength;
        await waitFor(sink.write(chunk), signal);
      }
    }
    cancelled(signal);
    if (produced !== expected) throw new RangeError("Compressed edit extent does not match decoded bytes");
    if (expectedCrc !== undefined && (position !== payload.length || ((crc ^ 0xffffffff) >>> 0) !== expectedCrc)) throw new RangeError("Compressed edit frame CRC mismatch");
    const result = await waitFor(sink.finish(), signal);
    cancelled(signal);
    return result;
  } finally {
    signal?.removeEventListener("abort", abort);
    await reader.cancel().catch(() => {});
    reader.releaseLock();
  }
}

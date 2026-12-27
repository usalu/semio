/** 🚿️ Feeds gzip decoding one bounded slice at a time. The browser and shard loaders embed this function directly. */
export function boundedCoreInputV1(input: ReadableStream<Uint8Array>): ReadableStream<Uint8Array> {
  const maximumChunkBytes = 16 * 1024;
  const reader = input.getReader();
  let remainder: Uint8Array = new Uint8Array();
  let cancelled = false;

  return new ReadableStream<Uint8Array>({
    async pull(controller) {
      if (remainder.byteLength === 0) {
        try {
          const next = await reader.read();
          if (cancelled) return;
          if (next.done) {
            reader.releaseLock();
            controller.close();
            return;
          }
          remainder = next.value;
        } catch (error) {
          if (!cancelled) reader.releaseLock();
          throw error;
        }
      }

      const count = Math.min(maximumChunkBytes, remainder.byteLength);
      controller.enqueue(remainder.subarray(0, count));
      remainder = count < remainder.byteLength ? remainder.subarray(count) : new Uint8Array();
    },
    async cancel(reason) {
      cancelled = true;
      remainder = new Uint8Array();
      try {
        await reader.cancel(reason);
      } finally {
        reader.releaseLock();
      }
    },
  }, { highWaterMark: 0 });
}

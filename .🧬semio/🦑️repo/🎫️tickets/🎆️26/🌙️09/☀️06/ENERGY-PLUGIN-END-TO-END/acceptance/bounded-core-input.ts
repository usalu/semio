/** 🚿️ Experimental 64 KiB gzip input for comparing browser decode and reload behavior. */
export function boundedCoreInputV1(input: ReadableStream<Uint8Array>): ReadableStream<Uint8Array> {
  const reader = input.getReader();
  let chunk: Uint8Array | undefined;
  let offset = 0;
  let ended = false;
  const release = () => {
    ended = true;
    chunk = undefined;
    reader.releaseLock();
  };
  return new ReadableStream<Uint8Array>({
    async pull(controller) {
      try {
        while (chunk === undefined) {
          const item = await reader.read();
          if (ended) return;
          if (item.done) {
            release();
            controller.close();
            return;
          }
          if (item.value.byteLength !== 0) chunk = item.value;
        }
        const end = Math.min(offset + 64 * 1024, chunk.byteLength);
        controller.enqueue(chunk.subarray(offset, end));
        offset = end;
        if (offset === chunk.byteLength) {
          chunk = undefined;
          offset = 0;
        }
      } catch (error) {
        if (!ended) release();
        throw error;
      }
    },
    async cancel(reason) {
      if (ended) return;
      ended = true;
      try { await reader.cancel(reason); }
      finally { release(); }
    },
  });
}

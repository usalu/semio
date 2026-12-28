/** 📏️ Reads a bounded HTTP response and releases the body on failure or cancellation. */
export async function readBoundedBlobBody(response: Response, maximum: number, signal: AbortSignal): Promise<Uint8Array> {
  const header = response.headers.get("content-length");
  const declared = header === null ? maximum : Number(header);
  if (!Number.isSafeInteger(declared) || declared < 0 || declared > maximum || !response.body) {
    void response.body?.cancel().catch(() => undefined);
    throw new Error("Invalid blob response extent");
  }
  const bytes = new Uint8Array(declared);
  const reader = response.body.getReader();
  const cancel = (): void => { void reader.cancel().catch(() => undefined); };
  let length = 0;
  signal.addEventListener("abort", cancel, { once: true });
  try {
    while (true) {
      signal.throwIfAborted();
      const chunk = await reader.read();
      if (chunk.done) break;
      if (chunk.value.length > bytes.length - length) throw new Error("Blob response exceeds its extent");
      bytes.set(chunk.value, length);
      length += chunk.value.length;
    }
  } catch (error) {
    cancel();
    throw error;
  } finally {
    signal.removeEventListener("abort", cancel);
    reader.releaseLock();
  }
  signal.throwIfAborted();
  if (header !== null && length !== declared) throw new Error("Blob response ended early");
  return bytes.subarray(0, length);
}

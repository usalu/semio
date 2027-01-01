/** 📖️ Reads one file slice and lets its owning task stop waiting immediately if cancelled. */
export function readBlobSliceV1(blob: Pick<Blob, "arrayBuffer">, signal: AbortSignal): Promise<ArrayBuffer> {
  if (typeof FileReader === "undefined" || typeof Blob === "undefined" || !(blob instanceof Blob)) {
    return awaitAbortableFileWorkV1(signal, () => blob.arrayBuffer());
  }
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    let settled = false;
    const finish = (result: { readonly ok: true; readonly value: ArrayBuffer } | { readonly ok: false; readonly error: unknown }): void => {
      if (settled) return;
      settled = true;
      signal.removeEventListener("abort", abort);
      reader.onload = null;
      reader.onerror = null;
      reader.onabort = null;
      if (result.ok) resolve(result.value); else reject(result.error);
    };
    const abort = (): void => {
      reader.abort();
      finish({ ok: false, error: signal.reason ?? new DOMException("The operation was aborted", "AbortError") });
    };
    reader.onload = () => reader.result instanceof ArrayBuffer
      ? finish({ ok: true, value: reader.result })
      : finish({ ok: false, error: new Error("natural-file.read-result-invalid") });
    reader.onerror = () => finish({ ok: false, error: reader.error ?? new Error("natural-file.read-failed") });
    reader.onabort = () => finish({ ok: false, error: signal.reason ?? new DOMException("The operation was aborted", "AbortError") });
    signal.addEventListener("abort", abort, { once: true });
    try {
      if (signal.aborted) abort(); else reader.readAsArrayBuffer(blob);
    } catch (error) {
      finish({ ok: false, error });
    }
  });
}

/** 🛑 Stops waiting for a browser file operation while its registered completion can still release resources. */
export async function awaitAbortableFileWorkV1<T>(signal: AbortSignal, start: () => Promise<T>): Promise<T> {
  signal.throwIfAborted();
  const aborted = Promise.withResolvers<never>();
  const onAbort = () => aborted.reject(signal.reason);
  signal.addEventListener("abort", onAbort, { once: true });
  try {
    const work = Promise.resolve().then(() => {
      signal.throwIfAborted();
      return start();
    });
    const result = await Promise.race([work, aborted.promise]);
    signal.throwIfAborted();
    return result;
  } finally {
    signal.removeEventListener("abort", onAbort);
  }
}

/** 🌊 Reads one Blob through bounded slices with exact byte progress and cancellation between every
 * slice. The final contiguous owner is admitted before any slice is read. */
export async function readBlobBytesBoundedV1(blob: Blob, control: Readonly<{
  signal: AbortSignal;
  maximumBytes: number;
  chunkBytes: number;
  progress: (completed: number, total: number) => void;
}>, range?: Readonly<{ offset: number; length: number }>): Promise<Uint8Array<ArrayBuffer>> {
  if (!Number.isSafeInteger(control.maximumBytes) || control.maximumBytes < 0 || !Number.isSafeInteger(control.chunkBytes) || control.chunkBytes < 1)
    throw new Error("natural-file.read-control-invalid");
  const { offset: start, length } = range ?? { offset: 0, length: blob.size };
  if (!Number.isSafeInteger(blob.size) || blob.size < 0 || !Number.isSafeInteger(start) || start < 0 ||
      !Number.isSafeInteger(length) || length < 0 || start > blob.size - length || length > control.maximumBytes)
    throw new Error("natural-file.read-limit");
  const cancelled = (): never => { throw control.signal.reason ?? new DOMException("The operation was aborted", "AbortError"); };
  if (control.signal.aborted) cancelled();
  const bytes = new Uint8Array(length);
  control.progress(0, length);
  for (let offset = 0; offset < length; offset += control.chunkBytes) {
    if (control.signal.aborted) cancelled();
    const end = Math.min(length, offset + control.chunkBytes);
    const slice = blob.slice(start + offset, start + end);
    try {
      const chunk = new Uint8Array(await readBlobSliceV1(slice, control.signal));
      if (chunk.byteLength !== end - offset) throw new Error("natural-file.read-truncated");
      bytes.set(chunk, offset);
    } catch (error) {
      if (control.signal.aborted) cancelled();
      throw new Error("natural-file.read-failed", { cause: error });
    }
    control.progress(end, length);
  }
  if (control.signal.aborted) cancelled();
  return bytes;
}

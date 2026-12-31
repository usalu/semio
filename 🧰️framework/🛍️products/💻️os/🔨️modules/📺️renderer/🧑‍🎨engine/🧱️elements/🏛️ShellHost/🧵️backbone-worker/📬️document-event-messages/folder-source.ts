/** 📥️ Seals the exact held browser archive and checks its owner before each read. */
export async function savedFolderSourceV1(bytes: Uint8Array, document: string, schema: string, signal: AbortSignal, current: () => boolean, subtle: SubtleCrypto) {
  const check = (): void => {
    signal.throwIfAborted();
    if (!current()) throw new DOMException("document.replaced", "AbortError");
  };
  check();
  const sha256 = new Uint8Array(await subtle.digest("SHA-256", bytes));
  check();
  return {
    seal: { bytes: bytes.length, sha256 }, document, schema,
    read: async (offset: number, length: number): Promise<Uint8Array> => {
      check();
      if (!Number.isSafeInteger(offset) || !Number.isSafeInteger(length) || offset < 0 || length < 0 || offset + length > bytes.length) throw new RangeError("folder-archive.source-extent");
      return bytes.slice(offset, offset + length);
    },
    current: async (): Promise<boolean> => !signal.aborted && current(),
  };
}

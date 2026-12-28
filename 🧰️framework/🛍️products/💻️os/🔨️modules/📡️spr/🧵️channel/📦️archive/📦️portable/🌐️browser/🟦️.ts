/** 🌐️ Browser Blob adapter for the canonical AP1 archive; the content closure remains paged. */
import { openPortableArchive, stagePortableArchive } from "../🟦️.ts";
import { createBlobPageAccumulator, PAGED_BLOB_BYTES, type PagedBlobSource } from "../../../../../🏪️store/📦️blob/📄️pages/🟦️.ts";
import type { ContentLink, ContentRead, ContentTree } from "../../../../../🏪️store/📦️blob/🌳️closure/🟦️.ts";

export type PortableArchiveControlV1 = Readonly<{ signal: AbortSignal; progress?: (completed: number, total: number | null) => void }>;

/** 📄️ A Blob remains the original paged source throughout the operation. */
export function portableBlobSourceV1(blob: Blob): PagedBlobSource {
  const size = blob.size;
  return { size, current: () => blob.size === size, async read(offset, length, signal) {
    signal.throwIfAborted();
    if (!Number.isSafeInteger(offset) || !Number.isSafeInteger(length) || offset < 0 || length < 0 || offset > size || length > size - offset) throw new Error("Invalid portable archive read");
    const cancelled = Promise.withResolvers<never>();
    const abort = () => cancelled.reject(signal.reason);
    signal.addEventListener("abort", abort, { once: true });
    let buffer: ArrayBuffer;
    try {
      buffer = await Promise.race([Promise.resolve().then(() => { signal.throwIfAborted(); return blob.slice(offset, offset + length).arrayBuffer(); }), cancelled.promise]);
    } finally { signal.removeEventListener("abort", abort); }
    const bytes = new Uint8Array(buffer);
    signal.throwIfAborted();
    if (blob.size !== size || bytes.length !== length) throw new Error("Portable archive source changed");
    return bytes;
  } };
}

/** 📥️ Opens AP1, reads only the bounded canonical archive, and retains the paged closure for authorization. */
export async function openPortableArchiveBlobV1(blob: Blob, control: PortableArchiveControlV1) {
  control.signal.throwIfAborted();
  const opened = await openPortableArchive(portableBlobSourceV1(blob), control.signal);
  const archive = new Uint8Array(opened.canonical.size);
  control.progress?.(0, archive.length);
  for (let offset = 0; offset < archive.length; offset += PAGED_BLOB_BYTES) {
    const bytes = await opened.canonical.read(offset, Math.min(PAGED_BLOB_BYTES, archive.length - offset), control.signal);
    archive.set(bytes, offset);
    control.progress?.(offset + bytes.length, archive.length);
  }
  control.signal.throwIfAborted();
  return { archive, restore: opened.restoreAuthorizedContent };
}

/** 📤️ Verifies the authorized closure and assembles the AP1 Blob only after every chunk succeeds. */
export async function stagePortableArchiveBlobV1<L extends ContentLink>(archive: Uint8Array, roots: readonly L[], tree: ContentTree<L>, read: ContentRead<L>, control: PortableArchiveControlV1, mediaType = "application/vnd.semio.document-archive"): Promise<Blob> {
  const source: PagedBlobSource = { size: archive.length, current: () => true, read: async (offset, length, signal) => { signal.throwIfAborted(); return archive.subarray(offset, offset + length); } };
  const pages = createBlobPageAccumulator();
  try {
    await stagePortableArchive(source, roots, tree, read, control.signal, async chunk => { pages.write(chunk); }, progress => control.progress?.(progress.bytes, null));
    control.signal.throwIfAborted();
    return pages.finish(mediaType);
  } catch (error) {
    pages.discard();
    throw error;
  }
}

import { openPortableArchive, stagePortableArchive, type PortableContentStore } from "../🟦️.ts";
import { createBlobPageAccumulator, PAGED_BLOB_BYTES, type PagedBlobSource } from "../../../../../🏪️store/📦️blob/📄️pages/🟦️.ts";
import type { ContentLink, ContentProgress, ContentRead, ContentTree } from "../../../../../🏪️store/📦️blob/🌳️closure/🟦️.ts";

type Control = Readonly<{ signal: AbortSignal; progress?: (completed: number, total: number | null) => void }>;
const blobSource = (blob: Blob): PagedBlobSource => ({ size: blob.size, current: () => true, async read(offset, length, signal) { signal.throwIfAborted(); const bytes = new Uint8Array(await blob.slice(offset, offset + length).arrayBuffer()); signal.throwIfAborted(); return bytes; } });

/** 📦️ Stages a portable archive as bounded Blob pages. */
export async function stagePortableArchiveBlobV1<L extends ContentLink>(archive: Uint8Array, roots: readonly L[], tree: ContentTree<L>, read: ContentRead<L>, control: Control): Promise<Blob> {
  const source = blobSource(new Blob([archive as BlobPart])), pages = createBlobPageAccumulator();
  try { await stagePortableArchive(source, roots, tree, read, control.signal, async chunk => pages.write(chunk), progress => control.progress?.(progress.bytes, null)); return pages.finish("application/octet-stream"); }
  catch (error) { pages.discard(); throw error; }
}

/** 📂️ Reads the bounded canonical archive and retains the original Blob for authorized content restore. */
export async function openPortableArchiveBlobV1(blob: Blob, control: Control) {
  const opened = await openPortableArchive(blobSource(blob), control.signal), source = opened.canonical, archive = new Uint8Array(source.size);
  for (let offset = 0; offset < archive.length; offset += PAGED_BLOB_BYTES) { const bytes = await source.read(offset, Math.min(PAGED_BLOB_BYTES, archive.length - offset), control.signal); archive.set(bytes, offset); control.progress?.(offset + bytes.length, archive.length); }
  return { archive, restore: <L extends ContentLink>(roots: readonly L[], tree: ContentTree<L>, store: PortableContentStore, signal: AbortSignal, progress?: (value: ContentProgress) => void) => opened.restoreAuthorizedContent(roots, tree, store, signal, progress) };
}

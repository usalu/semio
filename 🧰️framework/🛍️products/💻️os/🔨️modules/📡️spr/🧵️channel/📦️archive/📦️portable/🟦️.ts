/** 📦️ A portable wrapper around the canonical document archive and its authenticated blob closure. */
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES } from "@semio-tech/framework/wire-contracts";
import { PAGED_BLOB_BYTES, type PagedBlobReference, type PagedBlobSource, type PagedBlobStore } from "../../../../🏪️store/📦️blob/📄️pages/🟦️.ts";
import { blobClosureExtent, readBlobClosure, writeBlobClosure } from "../../../../🏪️store/📦️blob/📄️pages/closure.ts";

const MAGIC = new TextEncoder().encode("SEMIOAP1");
const HEADER_BYTES = 24;
export const PORTABLE_ARCHIVE_MAGIC_BYTES = MAGIC.length;
/** 🧭️ Recognizes the portable archive before the whole canonical archive is decoded. */
export function isPortableArchiveHeader(prefix: Uint8Array): boolean {
  return prefix.length >= MAGIC.length && MAGIC.every((byte, position) => byte === prefix[position]);
}
const validArchiveExtent = (size: number) => Number.isSafeInteger(size) && size > 0 && size <= DOCUMENT_ARCHIVE_MAXIMUM_BYTES;

/** 📍️ Pins a byte subrange to the original archive source without retaining the aggregate bytes. */
function archiveSection(source: PagedBlobSource, start: number, size: number, extent: number): PagedBlobSource {
  const current = () => source.current() && source.size === extent;
  return {
    size, current,
    async read(offset, length, signal) {
      signal.throwIfAborted();
      if (!current() || !Number.isSafeInteger(offset) || !Number.isSafeInteger(length) ||
          offset < 0 || length < 0 || offset > size || length > size - offset) {
        throw new Error("Invalid portable archive read");
      }
      const bytes = await source.read(start + offset, length, signal);
      signal.throwIfAborted();
      if (!current() || bytes.length !== length) throw new Error("Portable archive source changed");
      return bytes;
    },
  };
}

/** 📤️ Streams the canonical archive and its exact referenced blob pages into one staged file. */
export async function stagePortableArchive(canonical: PagedBlobSource, roots: readonly PagedBlobReference[],
  store: PagedBlobStore, signal: AbortSignal, write: (chunk: Uint8Array) => Promise<void>,
  progress?: (completed: number, total: number) => void): Promise<void> {
  const size = canonical.size;
  if (!validArchiveExtent(size)) throw new Error("Invalid portable archive extent");
  const pinned = roots.map(root => ({ ...root }));
  const closureSize = blobClosureExtent(pinned);
  const total = HEADER_BYTES + size + closureSize;
  if (!Number.isSafeInteger(total)) throw new Error("Invalid portable archive extent");
  const source = archiveSection(canonical, 0, size, size);
  let emitted = 0;
  const emit = async (chunk: Uint8Array) => {
    signal.throwIfAborted();
    if (!source.current()) throw new Error("Portable archive source changed");
    await write(chunk);
    signal.throwIfAborted();
    if (!source.current()) throw new Error("Portable archive source changed");
    emitted += chunk.length;
    progress?.(emitted, total);
  };
  const header = new Uint8Array(HEADER_BYTES);
  header.set(MAGIC);
  const view = new DataView(header.buffer);
  view.setBigUint64(8, BigInt(size));
  view.setBigUint64(16, BigInt(closureSize));
  await emit(header);
  for (let offset = 0; offset < size; offset += PAGED_BLOB_BYTES) {
    await emit(await source.read(offset, Math.min(PAGED_BLOB_BYTES, size - offset), signal));
  }
  await writeBlobClosure(pinned, store, signal, emit);
}

export interface PortableArchiveSink {
  write(chunk: Uint8Array): Promise<void>;
  close(): Promise<void>;
  abort(reason: unknown): Promise<void>;
}

/** 📤️ Publishes the staged file only after its complete closure has been verified. */
export async function publishPortableArchive(canonical: PagedBlobSource, roots: readonly PagedBlobReference[],
  store: PagedBlobStore, signal: AbortSignal, sink: PortableArchiveSink,
  progress?: (completed: number, total: number) => void): Promise<void> {
  const size = canonical.size;
  try {
    await stagePortableArchive(canonical, roots, store, signal, chunk => sink.write(chunk), progress);
    signal.throwIfAborted();
    if (!canonical.current() || canonical.size !== size) throw new Error("Portable archive source changed");
    await sink.close();
  } catch (error) {
    await sink.abort(error);
    throw error;
  }
}

export interface ReceivedPortableArchive extends PagedBlobSource {
  readonly blobRoots: readonly PagedBlobReference[];
}

export interface OpenPortableArchive {
  readonly canonical: PagedBlobSource;
  restoreAuthorizedClosure(roots: readonly PagedBlobReference[], store: PagedBlobStore, signal: AbortSignal,
    progress?: (completed: number, total: number) => void): Promise<ReceivedPortableArchive>;
}

/** 🪟️ Opens the canonical candidate for preflight while keeping its closure behind typed authorization. */
export async function openPortableArchive(source: PagedBlobSource, signal: AbortSignal): Promise<OpenPortableArchive> {
  const extent = source.size;
  if (!Number.isSafeInteger(extent) || extent < HEADER_BYTES) throw new Error("Invalid portable archive extent");
  const header = await archiveSection(source, 0, HEADER_BYTES, extent).read(0, HEADER_BYTES, signal);
  if (!isPortableArchiveHeader(header)) throw new Error("Invalid portable archive header");
  const view = new DataView(header.buffer, header.byteOffset, header.byteLength);
  const archiveSize = Number(view.getBigUint64(8));
  const closureSize = Number(view.getBigUint64(16));
  if (!validArchiveExtent(archiveSize) || !Number.isSafeInteger(closureSize) || closureSize !== extent - HEADER_BYTES - archiveSize) {
    throw new Error("Invalid portable archive extent");
  }
  const archive = archiveSection(source, HEADER_BYTES, archiveSize, extent);
  const closure = archiveSection(source, HEADER_BYTES + archiveSize, closureSize, extent);
  return Object.freeze({
    canonical: Object.freeze(archive),
    async restoreAuthorizedClosure(roots: readonly PagedBlobReference[], store: PagedBlobStore, signal: AbortSignal,
      progress?: (completed: number, total: number) => void) {
      signal.throwIfAborted();
      if (!archive.current()) throw new Error("Portable archive source changed");
      const total = roots.reduce((bytes, root) => bytes + root.size, 0);
      progress?.(0, total);
      const restored = await readBlobClosure(closure, store, signal, progress && (completed => progress(completed, total)), roots);
      signal.throwIfAborted();
      if (!archive.current()) throw new Error("Portable archive source changed");
      return Object.freeze({ ...archive, blobRoots: Object.freeze(restored.map(root => Object.freeze(root))) });
    },
  });
}

/** 📥️ Restores only blob roots authorized by the exact canonical archive before exposing its bytes. */
export async function receivePortableArchive(source: PagedBlobSource, store: PagedBlobStore, signal: AbortSignal,
  authorize: (archive: PagedBlobSource, signal: AbortSignal) => Promise<readonly PagedBlobReference[]>): Promise<ReceivedPortableArchive> {
  const opened = await openPortableArchive(source, signal);
  const roots = await authorize(opened.canonical, signal);
  return opened.restoreAuthorizedClosure(roots, store, signal);
}

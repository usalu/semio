/** 📦️ A portable wrapper around the canonical document archive and the content blobs it references. The document limit
 * bounds the canonical archive only; content follows it and is streamed blob by blob. */
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES } from "@semio-tech/framework/wire-contracts";
import { walkContentClosure, type ContentLink, type ContentProgress, type ContentRead, type ContentTree } from "../../../../🏪️store/📦️blob/🌳️closure/🟦️.ts";
import { PORTABLE_ARCHIVE_MAGIC_V1 } from "./🏷️magic/🟦️.ts";
import { PAGED_BLOB_BYTES, type PagedBlobSource } from "../../../../🏪️store/📦️blob/📄️pages/🟦️.ts";

const MAGIC = PORTABLE_ARCHIVE_MAGIC_V1;
const HEADER_BYTES = 16;
const LENGTH_BYTES = 4;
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

/** 📤️ Streams the canonical archive and every blob reachable from `roots` into one staged file. */
export async function stagePortableArchive<L extends ContentLink>(canonical: PagedBlobSource, roots: readonly L[],
  tree: ContentTree<L>, read: ContentRead<L>, signal: AbortSignal, write: (chunk: Uint8Array) => Promise<void>,
  progress?: (content: ContentProgress) => void): Promise<void> {
  const size = canonical.size;
  if (!validArchiveExtent(size)) throw new Error("Invalid portable archive extent");
  const source = archiveSection(canonical, 0, size, size);
  const emit = async (chunk: Uint8Array) => {
    signal.throwIfAborted();
    if (!source.current()) throw new Error("Portable archive source changed");
    await write(chunk);
    signal.throwIfAborted();
    if (!source.current()) throw new Error("Portable archive source changed");
  };
  const header = new Uint8Array(HEADER_BYTES);
  header.set(MAGIC);
  new DataView(header.buffer).setBigUint64(MAGIC.length, BigInt(size));
  await emit(header);
  for (let offset = 0; offset < size; offset += PAGED_BLOB_BYTES) {
    await emit(await source.read(offset, Math.min(PAGED_BLOB_BYTES, size - offset), signal));
  }
  await walkContentClosure(roots, tree, read, {
    signal,
    onProgress: progress,
    async onBlob(_, bytes) {
      const length = new Uint8Array(LENGTH_BYTES);
      new DataView(length.buffer).setUint32(0, bytes.length);
      await emit(length);
      await emit(bytes);
    },
  });
}

export interface PortableArchiveSink {
  write(chunk: Uint8Array): Promise<void>;
  close(): Promise<void>;
  abort(reason: unknown): Promise<void>;
}

/** 📤️ Publishes the staged file only after every referenced blob has been verified. */
export async function publishPortableArchive<L extends ContentLink>(canonical: PagedBlobSource, roots: readonly L[],
  tree: ContentTree<L>, read: ContentRead<L>, signal: AbortSignal, sink: PortableArchiveSink,
  progress?: (content: ContentProgress) => void): Promise<void> {
  const size = canonical.size;
  try {
    await stagePortableArchive(canonical, roots, tree, read, signal, chunk => sink.write(chunk), progress);
    signal.throwIfAborted();
    if (!canonical.current() || canonical.size !== size) throw new Error("Portable archive source changed");
    await sink.close();
  } catch (error) {
    await sink.abort(error);
    throw error;
  }
}

export interface PortableContentStore {
  put(hash: string, bytes: Uint8Array, signal: AbortSignal): Promise<void>;
  get(hash: string, signal: AbortSignal): Promise<Uint8Array | undefined>;
}

export interface ReceivedPortableArchive extends PagedBlobSource {
  readonly contentHashes: ReadonlySet<string>;
}

export interface OpenPortableArchive {
  readonly canonical: PagedBlobSource;
  restoreAuthorizedContent<L extends ContentLink>(roots: readonly L[], tree: ContentTree<L>, store: PortableContentStore,
    signal: AbortSignal, progress?: (content: ContentProgress) => void): Promise<ReceivedPortableArchive>;
}

/** 🪟️ Opens the canonical candidate for preflight; its content is restored only for the roots the candidate authorizes. */
export async function openPortableArchive(source: PagedBlobSource, signal: AbortSignal): Promise<OpenPortableArchive> {
  const extent = source.size;
  if (!Number.isSafeInteger(extent) || extent < HEADER_BYTES) throw new Error("Invalid portable archive extent");
  const header = await archiveSection(source, 0, HEADER_BYTES, extent).read(0, HEADER_BYTES, signal);
  if (!isPortableArchiveHeader(header)) throw new Error("Invalid portable archive header");
  const archiveSize = Number(new DataView(header.buffer, header.byteOffset, header.byteLength).getBigUint64(MAGIC.length));
  if (!validArchiveExtent(archiveSize) || archiveSize > extent - HEADER_BYTES) throw new Error("Invalid portable archive extent");
  const archive = archiveSection(source, HEADER_BYTES, archiveSize, extent);
  const content = archiveSection(source, HEADER_BYTES + archiveSize, extent - HEADER_BYTES - archiveSize, extent);
  return Object.freeze({
    canonical: Object.freeze(archive),
    async restoreAuthorizedContent<L extends ContentLink>(roots: readonly L[], tree: ContentTree<L>, store: PortableContentStore,
      signal: AbortSignal, progress?: (content: ContentProgress) => void) {
      const received = new Set<string>();
      let offset = 0;
      const take = async (length: number) => {
        if (length > content.size - offset) throw new Error("Truncated portable archive");
        const bytes = await content.read(offset, length, signal);
        offset += length;
        return bytes;
      };
      const contentHashes = await walkContentClosure(roots, tree, async link => {
        if (received.has(link.hash)) return store.get(link.hash, signal);
        const prefix = await take(LENGTH_BYTES);
        const length = new DataView(prefix.buffer, prefix.byteOffset, prefix.byteLength).getUint32(0);
        if (length === 0 || length > PAGED_BLOB_BYTES) throw new Error("Invalid portable archive content length");
        return take(length);
      }, {
        signal,
        onProgress: progress,
        async onBlob(link, bytes) {
          await store.put(link.hash, bytes, signal);
          received.add(link.hash);
        },
      });
      if (offset !== content.size) throw new Error("Unreferenced portable archive content");
      signal.throwIfAborted();
      if (!archive.current()) throw new Error("Portable archive source changed");
      return Object.freeze({ ...archive, contentHashes });
    },
  });
}

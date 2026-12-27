import { BYTE_FILE_URL_SCHEME, byteFileUrl, byteLink, parseByteFileUrl, visitByteFileBlobs, writeByteFile, type ByteReference } from "../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { PORTABLE_DOCUMENT_ARCHIVE_MAXIMUM_BYTES, PORTABLE_DOCUMENT_FILE_MAXIMUM_BYTES, PORTABLE_DOCUMENT_MAXIMUM_FILES, type PortableDocumentFile } from "../../../../../../../../../🔨️modules/🗃️portable-document-archive/🟦️.ts";
import { browserBlobStore, type BrowserBlobStore } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";

type ArchiveByteFileControl = Readonly<{ signal: AbortSignal; progress: (completed: number, total: number) => void }>;

let archiveBlobStore: BrowserBlobStore | undefined;

/** 🗄️ Uses the same local blob database as the model picker and viewport. */
export function archiveByteFileStoreV1(): BrowserBlobStore {
  return archiveBlobStore ??= browserBlobStore({ factory: globalThis.indexedDB });
}

/** 🧾️ Decodes the bounded byte-reference receipt returned by the owning document query. */
export function decodeArchiveByteFileReferencesV1(value: unknown): ByteReference[] {
  const invalid = () => new Error("archive-byte-files.invalid-receipt");
  if (!value || typeof value !== "object" || Object.keys(value).length !== 2 || !("version" in value) || value.version !== 1 || !("references" in value) || !Array.isArray(value.references) || value.references.length > PORTABLE_DOCUMENT_MAXIMUM_FILES) throw invalid();
  const roots = new Set<string>();
  return value.references.map((reference: unknown) => {
    const file = typeof reference === "string" ? parseByteFileUrl(BYTE_FILE_URL_SCHEME + reference) : null;
    if (file === null || roots.has(file.root)) throw invalid();
    roots.add(file.root);
    return file;
  });
}

function archiveByteFileRoster(references: readonly ByteReference[]): Map<string, ByteReference> {
  const roster = new Map<string, ByteReference>();
  const roots = new Map<string, number>();
  let bytes = 0;
  for (const file of references) {
    const url = byteFileUrl(file);
    if (url === null || (roots.has(file.root) && roots.get(file.root) !== file.byteSize)) throw new Error("archive-byte-files.reference-invalid");
    if (roster.has(url)) continue;
    roots.set(file.root, file.byteSize);
    roster.set(url, file);
    bytes += file.byteSize;
    if (roster.size > PORTABLE_DOCUMENT_MAXIMUM_FILES || file.byteSize > PORTABLE_DOCUMENT_FILE_MAXIMUM_BYTES || bytes > PORTABLE_DOCUMENT_ARCHIVE_MAXIMUM_BYTES) throw new Error("archive-byte-files.extent");
  }
  return roster;
}

/** 🧳️ Reads only referenced byte trees and retains verified leaf chunks as blob parts for the download. */
export async function collectPortableArchiveFilesV1(
  references: readonly ByteReference[],
  load: (hash: string) => Promise<Uint8Array | undefined>,
  control: ArchiveByteFileControl,
): Promise<PortableDocumentFile[]> {
  const roster = archiveByteFileRoster(references);
  const total = [...roster.values()].reduce((sum, file) => sum + file.byteSize, 0);
  let completed = 0;
  const files: PortableDocumentFile[] = [];
  for (const [reference, file] of roster) {
    const parts: BlobPart[] = [];
    await visitByteFileBlobs(file, load, (link, bytes) => {
      if (link.kind !== "chunk") return;
      parts.push(new Blob([bytes as BlobPart]));
      control.progress(completed += bytes.byteLength, total);
    }, control.signal);
    files.push({ reference, bytes: new Blob(parts) });
  }
  control.signal.throwIfAborted();
  return files;
}

/** 🫧️ Stages exact archive attachments before publication. The caller releases this holder if publication fails. */
export async function stagePortableArchiveFilesV1(
  references: readonly ByteReference[],
  files: readonly PortableDocumentFile[],
  store: Pick<BrowserBlobStore, "pin" | "acknowledge">,
  holder: string,
  control: ArchiveByteFileControl,
): Promise<() => Promise<void>> {
  control.signal.throwIfAborted();
  const roster = archiveByteFileRoster(references);
  const attachments = new Map(files.map(file => [file.reference, file.bytes]));
  if (attachments.size !== roster.size || attachments.size !== files.length || [...roster].some(([reference, file]) => attachments.get(reference)?.size !== file.byteSize)) throw new Error("archive-byte-files.roster-mismatch");
  if (files.length === 0) return async () => {};
  const total = [...roster.values()].reduce((sum, file) => sum + file.byteSize, 0);
  let completed = 0;
  const release = async () => { await store.acknowledge(holder); };
  try {
    for (const [reference, expected] of roster) {
      const attachment = attachments.get(reference)!;
      const actual = await writeByteFile(
        expected.byteSize,
        async (from, to) => new Uint8Array(await attachment.slice(from, to).arrayBuffer()),
        async (blobs) => store.pin(holder, blobs.map(blob => ({ ...blob, mediaType: "application/octet-stream" })), { signal: control.signal }),
        { signal: control.signal, progress: (written) => control.progress(completed + written, total) },
      );
      if (actual.root !== expected.root) throw new Error("archive-byte-files.digest-mismatch");
      completed += expected.byteSize;
    }
    control.signal.throwIfAborted();
    return release;
  } catch (error) {
    await release();
    throw error;
  }
}


/** 🌳️ Converts validated references to content-tree roots. */
export function archiveByteFileRootsV1(references: readonly ByteReference[]) {
  return [...archiveByteFileRoster(references).values()].map(reference => { const link = byteLink(reference); if (!link) throw new Error("archive-byte-files.reference-invalid"); return link; });
}

/** 🫧️ Retains verified restored blobs until document publication takes ownership. */
export async function restoreArchiveByteFilesV1<T>(store: Pick<BrowserBlobStore, "pin" | "acknowledge" | "get">, holder: string, restore: (store: { put(hash: string, bytes: Uint8Array, signal: AbortSignal): Promise<void>; get(hash: string, signal: AbortSignal): Promise<Uint8Array | undefined> }) => Promise<T>): Promise<{ value: T; release: () => Promise<void> }> {
  const release = async () => { await store.acknowledge(holder); };
  try {
    const value = await restore({ put: async (hash, bytes, signal) => { signal.throwIfAborted(); await store.pin(holder, [{ hash, bytes, mediaType: "application/octet-stream" }], { signal }); }, get: async (hash, signal) => { signal.throwIfAborted(); const found = await store.get(hash); signal.throwIfAborted(); return found?.bytes; } });
    return { value, release };
  } catch (error) { await release(); throw error; }
}

/** 🗃️ Portable external document carrier; the nested signed archive remains unchanged.
 * Schema: `🧬️schema/🔣️.json`. */
import { parseByteFileUrl } from "../📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES } from "../🪢️wire-contracts/🟦️.ts";

export const PORTABLE_DOCUMENT_ARCHIVE_MAXIMUM_BYTES = 256 * 1024 * 1024;
export const PORTABLE_DOCUMENT_FILE_MAXIMUM_BYTES = 128 * 1024 * 1024;
export const PORTABLE_DOCUMENT_MAXIMUM_FILES = 1024;
export type PortableDocumentFile = Readonly<{ reference: string; bytes: Blob }>;
export type PortableDocumentArchive = Readonly<{ archive: Uint8Array; files: readonly PortableDocumentFile[] }>;
export type PortableDocumentArchiveReadOptions = Readonly<{ signal?: AbortSignal; progress?: (completed: number, total: number) => void }>;

const MAGIC = new TextEncoder().encode("SEMIOARC");
const text = new TextEncoder();
const invalid: () => never = () => { throw new Error("invalid portable document archive"); };
const numberBytes = (value: number): Uint8Array<ArrayBuffer> => {
  const bytes = new Uint8Array(4);
  new DataView(bytes.buffer).setUint32(0, value, true);
  return bytes;
};
const validateFile = (reference: string, size: number, roots: Set<string>): void => {
  const parsed = parseByteFileUrl(reference);
  if (!parsed || parsed.byteSize !== size || size > PORTABLE_DOCUMENT_FILE_MAXIMUM_BYTES || roots.has(parsed.root)) invalid();
  roots.add(parsed.root);
};

/** 🏷️ Whether bytes begin as a portable document archive does. */
export const isPortableDocumentArchiveV1 = (bytes: Uint8Array): boolean => MAGIC.every((byte, index) => bytes[index] === byte);

/** 📦️ Frames a nested archive and file Blobs without copying their payloads. */
export function encodePortableDocumentArchiveParts(archive: Uint8Array, files: readonly PortableDocumentFile[]): { parts: BlobPart[]; byteLength: number } {
  if (!archive.length || archive.length > DOCUMENT_ARCHIVE_MAXIMUM_BYTES || files.length > PORTABLE_DOCUMENT_MAXIMUM_FILES) invalid();
  const ownedArchive = archive.buffer instanceof ArrayBuffer ? archive as Uint8Array<ArrayBuffer> : Uint8Array.from(archive);
  const parts: BlobPart[] = [MAGIC, new Uint8Array([1]), numberBytes(archive.length), ownedArchive, numberBytes(files.length)];
  let byteLength = 17 + archive.length;
  const roots = new Set<string>();
  for (const file of files) {
    validateFile(file.reference, file.bytes.size, roots);
    const reference = text.encode(file.reference);
    byteLength += 8 + reference.length + file.bytes.size;
    if (byteLength > PORTABLE_DOCUMENT_ARCHIVE_MAXIMUM_BYTES) invalid();
    parts.push(numberBytes(reference.length), reference, numberBytes(file.bytes.size), file.bytes);
  }
  if (byteLength > PORTABLE_DOCUMENT_ARCHIVE_MAXIMUM_BYTES) invalid();
  return { parts, byteLength };
}

/** 📖️ Reads bounded framing and nested archive bytes; file payloads remain Blob slices. */
export async function decodePortableDocumentArchive(blob: Blob, options: PortableDocumentArchiveReadOptions = {}): Promise<PortableDocumentArchive> {
  if (blob.size > PORTABLE_DOCUMENT_ARCHIVE_MAXIMUM_BYTES) invalid();
  let at = 0;
  const read = async (length: number): Promise<Uint8Array> => {
    options.signal?.throwIfAborted();
    if (!Number.isSafeInteger(length) || length < 0 || length > blob.size - at) invalid();
    const result = new Uint8Array(await blob.slice(at, at + length).arrayBuffer());
    options.signal?.throwIfAborted();
    at += length;
    options.progress?.(at, blob.size);
    return result;
  };
  const number = async (): Promise<number> => { const bytes = await read(4); return new DataView(bytes.buffer, bytes.byteOffset, 4).getUint32(0, true); };
  const header = await read(9);
  if (header[8] !== 1 || !MAGIC.every((byte, index) => header[index] === byte)) invalid();
  const archiveLength = await number();
  if (!archiveLength || archiveLength > DOCUMENT_ARCHIVE_MAXIMUM_BYTES) invalid();
  if (archiveLength > blob.size - at) invalid();
  const archive = new Uint8Array(archiveLength);
  for (let offset = 0; offset < archiveLength; offset += 1024 * 1024) {
    archive.set(await read(Math.min(1024 * 1024, archiveLength - offset)), offset);
  }
  const count = await number();
  if (count > PORTABLE_DOCUMENT_MAXIMUM_FILES) invalid();
  const files: PortableDocumentFile[] = [], roots = new Set<string>();
  const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
  for (let i = 0; i < count; i++) {
    const referenceLength = await number();
    if (referenceLength > 128) invalid();
    const reference = decoder.decode(await read(referenceLength));
    const length = await number();
    validateFile(reference, length, roots);
    if (length > blob.size - at) invalid();
    files.push({ reference, bytes: blob.slice(at, at + length, "application/octet-stream") });
    at += length;
    options.progress?.(at, blob.size);
  }
  options.signal?.throwIfAborted();
  if (at !== blob.size) invalid();
  return { archive, files };
}

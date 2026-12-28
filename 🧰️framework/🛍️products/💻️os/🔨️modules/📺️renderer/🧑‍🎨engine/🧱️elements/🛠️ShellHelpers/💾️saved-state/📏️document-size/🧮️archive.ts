import { DOCUMENT_ARCHIVE_COMMAND_CEILING_BYTES } from "@semio-tech/framework-trace/memory";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES, DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES, decodeDocumentArchiveBytes, documentArchiveEncodedLength, encodeDocumentArchiveBytes, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";

const COMMAND_HEADER_BYTES = 32;
/** 📐️ The largest archive a document is saved with: a larger one could not be opened again, because opening hands it to the program in one archive-load command, whose own page ceiling applies. */
export const SAVED_DOCUMENT_MAXIMUM_BYTES_V1 = Math.min(DOCUMENT_ARCHIVE_MAXIMUM_BYTES, DOCUMENT_ARCHIVE_COMMAND_CEILING_BYTES - COMMAND_HEADER_BYTES);

/** 🚫️ Why an archive would not open again: the whole `document` or one `member` of it is above its limit. */
export type ArchiveExcessV1 = Readonly<{ part: "document" | "member"; bytes: number; maximumBytes: number }>;

function documentExcessV1(bytes: number, maximumBytes: number): ArchiveExcessV1 | null {
  return bytes > maximumBytes ? { part: "document", bytes, maximumBytes } : null;
}

function memberExcessV1(bytes: number): ArchiveExcessV1 | null {
  return bytes > DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES ? { part: "member", bytes, maximumBytes: DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES } : null;
}

function archiveContentExcessV1(archive: DocumentArchivePack, maximumBytes: number): ArchiveExcessV1 | null {
  let total = archive.parent_pack.length + archive.parent_spr.length;
  let largest = 0;
  for (const { envelope_pack } of archive.members) {
    total += envelope_pack.length;
    largest = Math.max(largest, envelope_pack.length);
  }
  return documentExcessV1(total, maximumBytes) ?? memberExcessV1(largest);
}

/** ⚖️ The one check of every way a document is kept or handed out; `null` when it opens again. */
export function archiveExcessV1(archive: DocumentArchivePack, maximumBytes = SAVED_DOCUMENT_MAXIMUM_BYTES_V1): ArchiveExcessV1 | null {
  return archiveContentExcessV1(archive, maximumBytes) ?? documentExcessV1(documentArchiveEncodedLength(archive), maximumBytes);
}

/** ⚖️ {@link archiveExcessV1} of encoded bytes; bytes that are no archive are only measured. */
export function encodedArchiveExcessV1(bytes: Uint8Array, maximumBytes = SAVED_DOCUMENT_MAXIMUM_BYTES_V1): ArchiveExcessV1 | null {
  const excess = documentExcessV1(bytes.length, maximumBytes);
  if (excess) return excess;
  let archive: DocumentArchivePack;
  try {
    archive = decodeDocumentArchiveBytes(bytes);
  } catch {
    return null;
  }
  return archiveContentExcessV1(archive, maximumBytes);
}

/** 🗃️ The bytes to save, or `null` when the document would not open again. */
export function encodeSavableArchiveV1(archive: DocumentArchivePack, maximumBytes = SAVED_DOCUMENT_MAXIMUM_BYTES_V1): Uint8Array | null {
  return archiveExcessV1(archive, maximumBytes) ? null : encodeDocumentArchiveBytes(archive);
}

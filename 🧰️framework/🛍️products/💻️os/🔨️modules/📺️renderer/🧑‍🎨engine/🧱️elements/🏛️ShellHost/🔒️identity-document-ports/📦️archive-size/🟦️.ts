import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES, documentArchiveEncodedLength, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";

/** 📏️ Admits a document only when its encoded archive fits its fixed byte authority. */
export function validateArchiveSizeV1(archive: DocumentArchivePack): void {
  if (documentArchiveEncodedLength(archive) > DOCUMENT_ARCHIVE_MAXIMUM_BYTES) throw new Error("document-backbone.archive-capacity");
}

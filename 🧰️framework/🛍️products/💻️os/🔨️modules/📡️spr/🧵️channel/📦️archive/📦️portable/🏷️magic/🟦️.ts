/** 🏷️ How a portable document archive begins, apart from its codec so that a view can tell one without loading it. */
export const PORTABLE_ARCHIVE_MAGIC_V1 = new TextEncoder().encode("SEMIOAP1");

/** 🔎️ Whether bytes begin as a portable document archive does. */
export const isPortableArchiveV1 = (bytes: Uint8Array): boolean => PORTABLE_ARCHIVE_MAGIC_V1.every((byte, index) => bytes[index] === byte);

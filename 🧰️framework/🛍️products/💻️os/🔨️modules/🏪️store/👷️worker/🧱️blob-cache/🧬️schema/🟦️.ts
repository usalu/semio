/** 🧱️ Schema of the browser blob store (`🔣️.json`): stored records, progress and typed refusals. */
export type BlobEncodingV1 = "raw" | "deflate";
export type BlobInputV1 = Readonly<{ hash: string; mediaType: string; encoding?: BlobEncodingV1; bytes: Uint8Array }>;
export type BlobV1 = Readonly<{ hash: string; mediaType: string; encoding: BlobEncodingV1; bytes: Uint8Array; pinned: boolean }>;
export type BlobRecordV1 = { hash: string; mediaType: string; encoding: BlobEncodingV1; size: number; bytes: ArrayBuffer };
export type PinnedBlobRecordV1 = BlobRecordV1 & { holders: string[]; unreferencedAt?: number };
export type BlobCollectionOptionsV1 = Readonly<{ collectable(holder: string): boolean; graceMs: number; signal?: AbortSignal }>;
export type BlobCollectionV1 = Readonly<{ marked: number; deleted: string[]; deletedBytes: number }>;
export type CachedBlobRecordV1 = BlobRecordV1 & { lastAccessedAt: number };
export type BlobProgressV1 = Readonly<{ phase: "verify" | "write"; completed: number; total: number; completedBytes: number; totalBytes: number }>;
export type BlobOptionsV1 = Readonly<{ signal?: AbortSignal; onProgress?: (progress: BlobProgressV1) => void }>;
export type BlobPersistenceV1 = "persisted" | "best-effort" | "unavailable";

export const BLOB_FAULT_TEXTS = {
  "storage.full": { en: "Not enough storage for this change. Free space and try again.", de: "Nicht genug Speicherplatz für diese Änderung. Speicherplatz freigeben und erneut versuchen." },
  "storage.failed": { en: "Local storage is not available.", de: "Der lokale Speicher ist nicht verfügbar." },
  "blob.hash-mismatch": { en: "This data is damaged and was refused.", de: "Diese Daten sind beschädigt und wurden abgelehnt." },
} as const;
export type BlobFaultCodeV1 = keyof typeof BLOB_FAULT_TEXTS;

/** ⛔️ Why the blob store refused; `text` is the notice in every supported language. */
export class BlobStoreFault extends Error {
  readonly code: BlobFaultCodeV1;
  readonly hash: string | undefined;
  readonly text: Readonly<{ en: string; de: string }>;
  constructor(code: BlobFaultCodeV1, hash?: string, cause?: unknown) {
    super(hash === undefined ? code : `${code} ${hash}`, { cause });
    this.name = "BlobStoreFault";
    this.code = code;
    this.hash = hash;
    this.text = BLOB_FAULT_TEXTS[code];
  }
}

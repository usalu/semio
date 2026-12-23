/** 🧾️ Content references, their limits and typed refusals (`🔣️.json`). */
export const CONTENT_CHUNK_BYTES = 262_144;
export const CONTENT_PARALLEL_CHUNKS = 4;
export const CONTENT_RETRY_FIRST_MS = 500;
export const CONTENT_RETRY_CEILING_MS = 30_000;
export const CONTENT_UNREFERENCED_GRACE_MS = 24 * 60 * 60 * 1000;
export const CONTENT_MEDIA_LIMITS = {
  "image/png": 67_108_864,
  "image/jpeg": 67_108_864,
  "image/webp": 67_108_864,
  "font/ttf": 33_554_432,
  "font/otf": 33_554_432,
} as const;

export type ContentMediaType = keyof typeof CONTENT_MEDIA_LIMITS;
export type ContentReference = Readonly<{ digest: string; byteSize: number; mediaType: ContentMediaType }>;
export type ContentChunk = Readonly<{ bytes: Uint8Array; digest: string }>;
export type ContentProgress = Readonly<{ completed: number; total: number; completedBytes: number; totalBytes: number }>;

export const CONTENT_FAULT_TEXTS = {
  "content.reference-invalid": { en: "This file reference is not valid.", de: "Dieser Dateiverweis ist ungültig." },
  "content.unsupported": { en: "This file type is not supported.", de: "Dieser Dateityp wird nicht unterstützt." },
  "content.too-large": { en: "This file is too large.", de: "Diese Datei ist zu groß." },
  "content.damaged": { en: "This data is damaged and was refused.", de: "Diese Daten sind beschädigt und wurden abgelehnt." },
} as const;
export type ContentFaultCode = keyof typeof CONTENT_FAULT_TEXTS;

/** ⛔️ Why content was refused; `text` is the notice in every supported language. */
export class ContentFault extends Error {
  readonly code: ContentFaultCode;
  readonly text: Readonly<{ en: string; de: string }>;
  constructor(code: ContentFaultCode) {
    super(code);
    this.name = "ContentFault";
    this.code = code;
    this.text = CONTENT_FAULT_TEXTS[code];
  }
}

/** 🛂️ Admits exactly the three fields of a reference within the limit of its media type. */
export function parseContentReference(value: unknown): ContentReference {
  const row = value as Record<string, unknown> | null;
  if (typeof row !== "object" || row === null || Object.keys(row).sort().join() !== "byteSize,digest,mediaType") throw new ContentFault("content.reference-invalid");
  const { digest, byteSize, mediaType } = row;
  if (typeof digest !== "string" || !/^[0-9a-f]{64}$/.test(digest) || !Number.isSafeInteger(byteSize) || (byteSize as number) < 1) throw new ContentFault("content.reference-invalid");
  if (typeof mediaType !== "string" || !Object.hasOwn(CONTENT_MEDIA_LIMITS, mediaType)) throw new ContentFault("content.unsupported");
  if ((byteSize as number) > CONTENT_MEDIA_LIMITS[mediaType as ContentMediaType]) throw new ContentFault("content.too-large");
  return { digest, byteSize: byteSize as number, mediaType: mediaType as ContentMediaType };
}

/** 🔢️ Chunks a file of `byteSize` bytes travels in. */
export const contentChunkCount = (byteSize: number): number => Math.ceil(byteSize / CONTENT_CHUNK_BYTES);

/** 📏️ Exact length of chunk `ordinal`; refuses an ordinal outside the file. */
export function contentChunkLength(byteSize: number, ordinal: number): number {
  if (!Number.isInteger(ordinal) || ordinal < 0 || ordinal >= contentChunkCount(byteSize)) throw new ContentFault("content.reference-invalid");
  return Math.min(CONTENT_CHUNK_BYTES, byteSize - ordinal * CONTENT_CHUNK_BYTES);
}

/** ⏳️ Pause before asking again for content nobody has yet. */
export const contentRetryDelayMs = (attempt: number): number => Math.min(CONTENT_RETRY_CEILING_MS, CONTENT_RETRY_FIRST_MS * 2 ** Math.min(attempt, 16));

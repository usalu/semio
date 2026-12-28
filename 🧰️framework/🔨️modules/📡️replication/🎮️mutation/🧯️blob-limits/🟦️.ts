/** 🧯️ The configured limits of stored content, the TypeScript twin of `🦀️.rs`, checked before an edit is made. What a
 * reference is and how a line names it is `🧱️byte-reference`.
 * @see ./🦀️.rs @see ./🧬️schema/🔣️.json */
import { storedReferenceLine, type StoredReference } from "../🧱️byte-reference/🟦️.ts";

/** 🔢️ The decoded pixels of an image tree, zero for a file. */
export const referencePixels = (reference: StoredReference): number => ("byteSize" in reference ? 0 : reference.width * reference.height);

/** ⚖️ A reference with the bytes it takes as stored and sent. */
export type BlobCharge = StoredReference & Readonly<{ bytes: number }>;

const entry = (reference: StoredReference): string => storedReferenceLine([reference])!;

/** ⚙️ The limits of stored content; a host configures them. */
export type BlobLimits = Readonly<{ blobBytes: number; documentBytes: number; unconfirmedBytes: number; transfers: number; picturePixels: number }>;

export const BLOB_LIMITS_DEFAULT: BlobLimits = { blobBytes: 64 * 1024 * 1024, documentBytes: 1024 * 1024 * 1024, unconfirmedBytes: 256 * 1024 * 1024, transfers: 8, picturePixels: 100_000_000 };

export const BLOB_LIMIT_TEXTS = {
  "sync.blob-too-large": { en: "This picture or file is too large to add.", de: "Dieses Bild oder diese Datei ist zu gross zum Hinzufügen." },
  "sync.picture-too-large": { en: "This picture has too many pixels to add.", de: "Dieses Bild hat zu viele Pixel zum Hinzufügen." },
  "sync.document-full": { en: "This document has no room for more pictures and files.", de: "Dieses Dokument hat keinen Platz für weitere Bilder und Dateien." },
  "sync.uploads-full": { en: "Wait until earlier uploads have finished, then try again.", de: "Warten Sie, bis frühere Uploads abgeschlossen sind, und versuchen Sie es erneut." },
  "sync.blob-busy": { en: "Too many transfers are running. Try again shortly.", de: "Zu viele Übertragungen laufen gleichzeitig. Bitte gleich erneut versuchen." },
} as const;
export type BlobLimitCode = keyof typeof BLOB_LIMIT_TEXTS;

/** 🚦️ Whether `added` may join a document that holds `held`, while the author has `unconfirmedBytes` of earlier additions on
 * their way. A producer asks before it makes the edit. */
export function blobLimitRefusal(limits: BlobLimits, held: readonly BlobCharge[], unconfirmedBytes: number, added: readonly BlobCharge[]): BlobLimitCode | null {
  const seen = new Set<string>();
  let total = 0, fresh = 0;
  for (const charge of held) {
    if (seen.has(entry(charge))) continue;
    seen.add(entry(charge));
    total += charge.bytes;
  }
  for (const charge of added) {
    if (referencePixels(charge) > limits.picturePixels) return "sync.picture-too-large";
    if (charge.bytes > limits.blobBytes) return "sync.blob-too-large";
    if (seen.has(entry(charge))) continue;
    seen.add(entry(charge));
    fresh += charge.bytes;
  }
  if (fresh > 0 && total + fresh > limits.documentBytes) return "sync.document-full";
  return fresh > 0 && unconfirmedBytes + fresh > limits.unconfirmedBytes ? "sync.uploads-full" : null;
}

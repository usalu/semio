/** 🧾️ Reads the bounded first-seen roster returned with one canonical document archive. */
import { validPagedBlobReference, type PagedBlobReference } from "../../../../../🏪️store/📦️blob/📄️pages/🟦️.ts";
import { ARCHIVE_BLOB_PLAN_MAXIMUM_ROOTS } from "../🗺️blob-plan/🟦️.ts";

const MAGIC = new TextEncoder().encode("SBR1");
const HEADER_BYTES = 6;
const ROOT_BYTES = 38;
const DIGEST_BYTES = 32;

function admitRoot(reference: PagedBlobReference, seen: Set<string>): void {
  if (!validPagedBlobReference(reference)) throw new Error("archive.blob-roster.reference");
  if (seen.has(reference.root)) throw new Error("archive.blob-roster.duplicate");
  seen.add(reference.root);
}

/** 📤️ Encodes first-seen roots in the bounded archive sidecar representation. */
export function encodeArchiveExportRoster(roots: readonly PagedBlobReference[]): Uint8Array {
  if (roots.length > ARCHIVE_BLOB_PLAN_MAXIMUM_ROOTS) throw new Error("archive.blob-roster.extent");
  const bytes = new Uint8Array(HEADER_BYTES + roots.length * ROOT_BYTES);
  const view = new DataView(bytes.buffer);
  bytes.set(MAGIC);
  view.setUint16(4, roots.length);
  const seen = new Set<string>();
  roots.forEach((root, index) => {
    admitRoot(root, seen);
    const offset = HEADER_BYTES + index * ROOT_BYTES;
    for (let pair = 0; pair < DIGEST_BYTES; pair++) {
      bytes[offset + pair] = Number.parseInt(root.root.slice(pair * 2, pair * 2 + 2), 16);
    }
    view.setUint32(offset + DIGEST_BYTES, root.size);
    view.setUint16(offset + DIGEST_BYTES + 4, root.pages);
  });
  return bytes;
}

/** 📥️ Refuses malformed or duplicate roots without opening a page store. */
export function decodeArchiveExportRoster(bytes: Uint8Array): readonly PagedBlobReference[] {
  if (bytes.length < HEADER_BYTES || !MAGIC.every((value, index) => bytes[index] === value)) {
    throw new Error("archive.blob-roster.header");
  }
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const count = view.getUint16(4);
  if (count > ARCHIVE_BLOB_PLAN_MAXIMUM_ROOTS || bytes.length !== HEADER_BYTES + count * ROOT_BYTES) {
    throw new Error("archive.blob-roster.extent");
  }
  const seen = new Set<string>();
  const roots: PagedBlobReference[] = [];
  for (let index = 0; index < count; index++) {
    const offset = HEADER_BYTES + index * ROOT_BYTES;
    let digest = "";
    for (const byte of bytes.subarray(offset, offset + DIGEST_BYTES)) {
      digest += byte.toString(16).padStart(2, "0");
    }
    const root = { version: 1 as const, root: digest, size: view.getUint32(offset + DIGEST_BYTES), pages: view.getUint16(offset + DIGEST_BYTES + 4) };
    admitRoot(root, seen);
    roots.push(Object.freeze(root));
  }
  return Object.freeze(roots);
}

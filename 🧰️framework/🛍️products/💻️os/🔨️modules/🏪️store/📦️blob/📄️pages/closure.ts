/** 📦️ Portable closure transport for existing SEMIOBP1 blob page roots. */
import { authenticateBlobPage, isBlobPageExtent, PAGED_BLOB_HEADER, validPagedBlobReference,
  type PagedBlobReference, type PagedBlobSource, type PagedBlobStore } from "./🟦️.ts";

const MAGIC = new TextEncoder().encode("SEMIOBP1");
const ROOTS_MAXIMUM = 1024;
const ROOT_HEADER_BYTES = 76;
const decoder = new TextDecoder("utf-8", { fatal: true });

function u32(number: number): Uint8Array {
  const bytes = new Uint8Array(4);
  new DataView(bytes.buffer).setUint32(0, number);
  return bytes;
}

/** 📏️ Computes the exact encoded closure extent without reading its content pages. */
export function blobClosureExtent(roots: readonly PagedBlobReference[]): number {
  if (roots.length > ROOTS_MAXIMUM || !roots.every(validPagedBlobReference)) throw new Error("Invalid blob closure roots");
  if (new Set(roots.map(root => root.root)).size !== roots.length) throw new Error("Duplicate blob closure root");
  return MAGIC.length + 4 + roots.reduce((total, root) => total + ROOT_HEADER_BYTES + root.size + root.pages * (PAGED_BLOB_HEADER + 4), 0);
}

/** ✍️ Writes authenticated roots and their pages into caller-owned archive staging. */
export async function writeBlobClosure(roots: readonly PagedBlobReference[], store: PagedBlobStore, signal: AbortSignal,
  write: (chunk: Uint8Array) => Promise<void>, progress?: (bytes: number) => void): Promise<void> {
  const pinned = roots.map(root => ({ ...root }));
  blobClosureExtent(pinned);
  const emit = async (chunk: Uint8Array) => {
    signal.throwIfAborted();
    await write(chunk);
    signal.throwIfAborted();
  };
  await emit(MAGIC.slice());
  await emit(u32(pinned.length));
  let completed = 0;
  for (const { size, pages, root } of pinned) {
    const header = new Uint8Array(ROOT_HEADER_BYTES);
    const view = new DataView(header.buffer);
    view.setBigUint64(0, BigInt(size));
    view.setUint32(8, pages);
    header.set(new TextEncoder().encode(root), 12);
    await emit(header);
    let hash = root;
    for (let index = 0; index < pages; index++) {
      signal.throwIfAborted();
      const offered = await store.get(hash, signal);
      signal.throwIfAborted();
      if (!offered || !isBlobPageExtent(offered.length)) throw new Error("Missing blob page in closure");
      const page = offered.slice();
      const next = authenticateBlobPage(page, hash, size, pages, index);
      await emit(u32(page.length));
      await emit(page);
      hash = next;
      completed += page.length - PAGED_BLOB_HEADER;
      progress?.(completed);
    }
  }
  signal.throwIfAborted();
}

/** 📥️ Restores an archive closure into the CAS, returning roots only once the entire input verifies. */
export async function readBlobClosure(source: PagedBlobSource, store: PagedBlobStore, signal: AbortSignal,
  progress?: (bytes: number) => void, authorizedRoots?: readonly PagedBlobReference[]): Promise<readonly PagedBlobReference[]> {
  const expected = authorizedRoots?.map(root => ({ ...root }));
  if (expected && new Set(expected.map(root => root.root)).size !== expected.length) throw new Error("Duplicate authorized blob closure root");
  const extent = source.size;
  if (!Number.isSafeInteger(extent) || extent < 12) throw new Error("Truncated blob closure");
  let offset = 0;
  const checkSource = () => {
    signal.throwIfAborted();
    if (!source.current() || source.size !== extent) throw new Error("Blob closure source changed");
  };
  const read = async (length: number) => {
    checkSource();
    if (length > extent - offset) throw new Error("Truncated blob closure");
    const bytes = await source.read(offset, length, signal);
    checkSource();
    if (bytes.length !== length) throw new Error("Truncated blob closure");
    offset += length;
    return bytes.slice();
  };
  const readU32 = async () => {
    const bytes = await read(4);
    return new DataView(bytes.buffer, bytes.byteOffset, 4).getUint32(0);
  };
  const magic = await read(MAGIC.length);
  if (!MAGIC.every((byte, position) => byte === magic[position])) throw new Error("Invalid blob closure header");
  const count = await readU32();
  if (count > ROOTS_MAXIMUM) throw new Error("Invalid blob closure root count");
  if (expected && count !== expected.length) throw new Error("Unexpected blob closure root count");
  const roots: PagedBlobReference[] = [];
  const seen = new Set<string>();
  let completed = 0;
  for (let item = 0; item < count; item++) {
    const header = await read(ROOT_HEADER_BYTES);
    const view = new DataView(header.buffer, header.byteOffset, header.byteLength);
    const root: PagedBlobReference = { version: 1, size: Number(view.getBigUint64(0)), pages: view.getUint32(8), root: decoder.decode(header.subarray(12)) };
    if (!validPagedBlobReference(root)) throw new Error("Invalid blob closure root");
    if (seen.has(root.root)) throw new Error("Duplicate blob closure root");
    seen.add(root.root);
    if (expected) {
      const authorized = expected[item];
      if (!authorized || authorized.root !== root.root || authorized.version !== root.version || authorized.size !== root.size || authorized.pages !== root.pages) {
        throw new Error("Unexpected blob closure root");
      }
    }
    let hash = root.root;
    for (let index = 0; index < root.pages; index++) {
      const length = await readU32();
      if (!isBlobPageExtent(length)) throw new Error("Invalid blob closure page extent");
      const page = await read(length);
      const next = authenticateBlobPage(page, hash, root.size, root.pages, index);
      await store.put(hash, page, signal);
      checkSource();
      hash = next;
      completed += length - PAGED_BLOB_HEADER;
      progress?.(completed);
    }
    roots.push(root);
  }
  checkSource();
  if (offset !== extent) throw new Error("Blob closure has trailing bytes");
  return roots;
}

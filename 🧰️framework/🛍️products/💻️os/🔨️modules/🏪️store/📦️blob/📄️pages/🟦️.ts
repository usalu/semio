/** 📄️ Bounded, independently authenticated immutable blob pages. */
import { blake3Hex } from "@semio-tech/framework-hash";

export const PAGED_BLOB_BYTES = 65536;
export const PAGED_BLOB_HEADER = 56;
export const PAGED_BLOB_PAYLOAD = PAGED_BLOB_BYTES - PAGED_BLOB_HEADER;
export const PAGED_BLOB_MAXIMUM = 268435456;
export const PAGED_BLOB_MEDIA_TYPE = "application/vnd.semio.blob-page";

/** 🧺 Maximum loose bytes before immutable Blob pages are sealed. */
export const BLOB_ACCUMULATOR_PAGE_BYTES = 4 * 1024 * 1024;

/** 📦️ Gathers an ordered Blob from copied chunks, sealing bounded immutable pages. */
export function createBlobPageAccumulator() {
  let pages: Blob[] | undefined = [], chunks: Uint8Array<ArrayBuffer>[] = [], size = 0;
  const seal = () => {
    if (size) pages!.push(new Blob(chunks));
    chunks = [];
    size = 0;
  };
  return {
    write(bytes: Uint8Array) {
      if (!pages) throw new Error("blob-page-accumulator-retired");
      for (let offset = 0; offset < bytes.length;) {
        const end = Math.min(bytes.length, offset + BLOB_ACCUMULATOR_PAGE_BYTES - size);
        chunks.push(bytes.slice(offset, end));
        size += end - offset;
        offset = end;
        if (size === BLOB_ACCUMULATOR_PAGE_BYTES) seal();
      }
    },
    finish(type: string) {
      if (!pages) throw new Error("blob-page-accumulator-retired");
      seal();
      const blob = new Blob(pages, { type });
      pages = undefined;
      return blob;
    },
    discard() {
      pages = undefined;
      chunks = [];
      size = 0;
    },
  };
}

const MAGIC = new Uint8Array([83, 80, 66, 49]);

export type PagedBlobReference = Readonly<{ version: 1; size: number; pages: number; root: string }>;
export interface PagedBlobStore {
  put(hash: string, page: Uint8Array, signal: AbortSignal): Promise<void>;
  get(hash: string, signal: AbortSignal): Promise<Uint8Array | undefined>;
}
export interface PagedBlobSource {
  readonly size: number;
  current(): boolean;
  read(offset: number, length: number, signal: AbortSignal): Promise<Uint8Array>;
}

const hex = (bytes: Uint8Array) => Array.from(bytes, byte => byte.toString(16).padStart(2, "0")).join("");
const unhex = (value: string) => Uint8Array.from(value.match(/../g)!, part => parseInt(part, 16));
const pageCount = (size: number) => Math.max(1, Math.ceil(size / PAGED_BLOB_PAYLOAD));
const validSize = (size: number) => Number.isSafeInteger(size) && size >= 0 && size <= PAGED_BLOB_MAXIMUM;

export const isBlobPageDigest = (hash: string) => /^[0-9a-f]{64}$/.test(hash);
export const isBlobPageExtent = (length: number) => length >= PAGED_BLOB_HEADER && length <= PAGED_BLOB_BYTES;
export const validPagedBlobReference = ({ version, size, pages, root }: PagedBlobReference) =>
  version === 1 && validSize(size) && pages === pageCount(size) && isBlobPageDigest(root);

/** 📤️ Persists pages before returning the compact reference for document publication. */
export async function writePagedBlob(source: PagedBlobSource, store: PagedBlobStore, signal: AbortSignal): Promise<PagedBlobReference> {
  const size = source.size;
  if (!validSize(size)) throw new Error("Invalid blob size");
  const checkSource = () => {
    signal.throwIfAborted();
    if (!source.current() || source.size !== size) throw new Error("Blob source changed during page publication");
  };
  const pages = pageCount(size);
  let hash = "";
  let next = new Uint8Array(32);
  for (let index = pages - 1; index >= 0; index--) {
    checkSource();
    const offset = index * PAGED_BLOB_PAYLOAD;
    const length = Math.min(PAGED_BLOB_PAYLOAD, size - offset);
    const body = await source.read(offset, length, signal);
    checkSource();
    if (body.length !== length) throw new Error("Blob source extent changed");
    const page = new Uint8Array(PAGED_BLOB_HEADER + length);
    const view = new DataView(page.buffer);
    page.set(MAGIC);
    view.setUint32(4, index);
    view.setUint32(8, pages);
    view.setBigUint64(12, BigInt(size));
    view.setUint32(20, length);
    page.set(next, 24);
    page.set(body, PAGED_BLOB_HEADER);
    hash = blake3Hex(page);
    await store.put(hash, page, signal);
    checkSource();
    next = unhex(hash);
  }
  return { version: 1, size, pages, root: hash };
}

function pageFraming(page: Uint8Array, size: number, pages: number, index: number): string {
  const offset = index * PAGED_BLOB_PAYLOAD;
  const length = Math.min(PAGED_BLOB_PAYLOAD, size - offset);
  const view = new DataView(page.buffer, page.byteOffset, page.byteLength);
  if (!MAGIC.every((byte, position) => byte === page[position]) || view.getUint32(4) !== index ||
      view.getUint32(8) !== pages || view.getBigUint64(12) !== BigInt(size) ||
      view.getUint32(20) !== length || page.length !== PAGED_BLOB_HEADER + length) {
    throw new Error("Unexpected blob page framing");
  }
  const next = page.subarray(24, PAGED_BLOB_HEADER);
  if ((index === pages - 1) !== next.every(byte => byte === 0)) throw new Error("Invalid blob page chain");
  return hex(next);
}

/** 🔍️ Checks the complete framed page and returns the digest expected for its successor. */
export function authenticateBlobPage(page: Uint8Array, hash: string, size: number, pages: number, index: number): string {
  if (!isBlobPageExtent(page.length) || blake3Hex(page) !== hash) throw new Error("Missing or corrupt blob page");
  return pageFraming(page, size, pages, index);
}

/** 🪪️ Authorizes one owner to publish the reference after every descending page is durable. */
export function beginBlobPagePublication(size: number, store: PagedBlobStore, signal: AbortSignal, current: () => boolean) {
  if (!validSize(size)) throw new Error("Invalid blob size");
  const pages = pageCount(size);
  let index = pages - 1;
  let previousDigest = "";
  let active = false;
  const requireOwner = () => {
    signal.throwIfAborted();
    if (!current()) throw new Error("Blob page publication lost its owner");
  };
  return {
    async accept(hash: string, offered: Uint8Array, requestSignal = signal): Promise<Readonly<{ index: number; hash: string }>> {
      requireOwner();
      requestSignal.throwIfAborted();
      if (active) throw new Error("Blob page publication is busy");
      if (!isBlobPageDigest(hash) || !isBlobPageExtent(offered.length)) throw new Error("Invalid blob page for publication");
      const page = offered.slice();
      if (blake3Hex(page) !== hash) throw new Error("Blob page publication authentication failed");
      if (hash === previousDigest) return { index: index + 1, hash };
      if (index < 0) throw new Error("Blob page publication is complete");
      const next = pageFraming(page, size, pages, index);
      if (next !== (previousDigest || "00".repeat(32))) throw new Error("Unexpected blob page link");
      active = true;
      try {
        await store.put(hash, page, requestSignal === signal ? signal : AbortSignal.any([signal, requestSignal]));
        requireOwner();
        requestSignal.throwIfAborted();
        previousDigest = hash;
        return { index: index--, hash };
      } finally {
        active = false;
      }
    },
    reference(): PagedBlobReference | undefined {
      if (index < 0 && !active && !signal.aborted && current()) return { version: 1, size, pages, root: previousDigest };
    },
  };
}

/** 📥️ Verifies each page before delivering its bounded payload in order. */
export async function readPagedBlob(reference: PagedBlobReference, store: PagedBlobStore, signal: AbortSignal, receive: (offset: number, bytes: Uint8Array) => Promise<void>): Promise<void> {
  const pinned = { ...reference };
  if (!validPagedBlobReference(pinned)) throw new Error("Invalid paged blob reference");
  const { size, pages, root } = pinned;
  let hash = root;
  for (let index = 0; index < pages; index++) {
    signal.throwIfAborted();
    const received = await store.get(hash, signal);
    signal.throwIfAborted();
    if (!received || !isBlobPageExtent(received.length)) throw new Error("Missing or corrupt blob page");
    const page = received.slice();
    const next = authenticateBlobPage(page, hash, size, pages, index);
    await receive(index * PAGED_BLOB_PAYLOAD, page.subarray(PAGED_BLOB_HEADER));
    signal.throwIfAborted();
    hash = next;
  }
}


/** 📥️ Opens one ordered, authenticated content read for a pinned document operation. */
export function beginBlobPageRead(roots: readonly PagedBlobReference[], store: PagedBlobStore,
  signal: AbortSignal, current: () => boolean) {
  if (roots.length > 1024 || !roots.every(validPagedBlobReference) ||
      new Set(roots.map(root => root.root)).size !== roots.length) throw new Error("Invalid authorized blob page roots");
  const references = roots.map(root => ({ ...root }));
  let position = 0;
  let index = 0;
  let next: string | undefined = references[0]?.root;
  let prior: { hash: string; index: number; reference: PagedBlobReference } | undefined;
  let active = false;
  const requireOwner = () => {
    signal.throwIfAborted();
    if (!current()) throw new Error("Blob page read lost its owner");
  };
  return {
    complete: () => current() && !signal.aborted && position === references.length,
    async read(hash: string, requestSignal = signal): Promise<Uint8Array> {
      requireOwner();
      requestSignal.throwIfAborted();
      if (active) throw new Error("Blob page read is busy");
      const advancing = next === hash;
      const reference = advancing ? references[position] : prior?.hash === hash ? prior.reference : undefined;
      if (!reference || !isBlobPageDigest(hash)) throw new Error("Unexpected blob page read");
      const ordinal = advancing ? index : prior!.index;
      active = true;
      try {
        const joined = requestSignal === signal ? signal : AbortSignal.any([signal, requestSignal]);
        const data = await store.get(hash, joined);
        requireOwner();
        requestSignal.throwIfAborted();
        if (!data || !isBlobPageExtent(data.length)) throw new Error("Missing or corrupt blob page");
        const page = data.slice();
        const successor = authenticateBlobPage(page, hash, reference.size, reference.pages, ordinal);
        if (advancing) {
          prior = { hash, index, reference };
          if (++index === reference.pages) {
            index = 0;
            next = references[++position]?.root;
          } else {
            next = successor;
          }
        }
        return page;
      } finally {
        active = false;
      }
    },
  };
}

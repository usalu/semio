/** 🧱️ Byte files outside the edit, the TypeScript twin of `🦀️.rs`: a tree of content-addressed blobs of at most 65 536 bytes,
 * named by root, size and media type. Schema: `🧬️schema/🔣️.json`.
 * @see https://github.com/BLAKE3-team/BLAKE3-specs */
import { blake3Hex } from "../../../🔏️hash/🟦️.ts";
import type { ImageReference } from "../🖼️image-reference/🟦️.ts";

/** 🧱️ Bytes of one chunk, the last one shorter. */
export const BYTE_CHUNK_BYTES = 65_536;
/** 🌳️ Most children of one node. */
export const BYTE_NODE_CHILDREN = 2_048;
/** 📏️ Largest byte file. */
export const BYTE_FILE_MAXIMUM_BYTES = 2 ** 30;
/** 🧾️ Longest reference line of one envelope. */
export const ENVELOPE_REFERENCES_MAXIMUM_BYTES = 8_192;

/** 🔗️ One stored byte file: the address of its tree's root, as 64 hex digits, and its length. */
export type ByteReference = Readonly<{ root: string; byteSize: number }>;
/** 🗂️ One stored thing an operation names. */
export type StoredReference = ImageReference | ByteReference;
/** 📎️ What a plugin document says about a file it does not hold. */
export type BlobReference = Readonly<{ root: string; byteSize: number; mediaType: string }>;
/** 🗺️ What one blob of a byte tree has to be. */
export type ByteTreeKind = Readonly<{ kind: "chunk"; bytes: number }> | Readonly<{ kind: "node"; level: number; byteSize: number }>;
/** 🔗️ One named blob and what it has to be. */
export type ByteTreeLink = Readonly<{ hash: string } & ByteTreeKind>;

const ADDRESS = /^[0-9a-f]{64}$/;
const isByteSize = (size: number): boolean => Number.isSafeInteger(size) && size >= 1 && size <= BYTE_FILE_MAXIMUM_BYTES;
export const isByteReference = (reference: StoredReference): reference is ByteReference => "byteSize" in reference;

/** 🔎️ Whether `value` is a reference a document may hold. */
export function isBlobReference(value: unknown): value is BlobReference {
  const row = value as Record<string, unknown> | null;
  return typeof row === "object" && row !== null && Object.keys(row).sort().join() === "byteSize,mediaType,root" && typeof row.root === "string" && ADDRESS.test(row.root) && typeof row.byteSize === "number" && isByteSize(row.byteSize) && typeof row.mediaType === "string";
}

const order = (left: StoredReference, right: StoredReference): number => {
  if (left.root !== right.root) return left.root < right.root ? -1 : 1;
  if (isByteReference(left)) return isByteReference(right) ? left.byteSize - right.byteSize : 1;
  return isByteReference(right) ? -1 : left.width !== right.width ? left.width - right.width : left.height - right.height;
};

/** ✍️ The canonical line of `references`, ordered by root, images first, then numbers, without repeats; `null` for none. */
export function storedReferenceLine(references: readonly StoredReference[]): string | null {
  const sorted = [...references].sort(order).filter((reference, at, all) => at === 0 || order(all[at - 1]!, reference) !== 0);
  return sorted.length === 0 ? null : sorted.map((reference) => (isByteReference(reference) ? `${reference.root}:${reference.byteSize}b` : `${reference.root}:${reference.width}x${reference.height}`)).join(",");
}

const ONE = /^([0-9a-f]{64}):(?:([1-9][0-9]{0,9})b|([1-9][0-9]{0,9})x([1-9][0-9]{0,9}))$/;

/** 👁️ The references of a canonical line; `null` when the line is not canonical or too long. */
export function parseStoredReferenceLine(line: string): readonly StoredReference[] | null {
  if (line.length > ENVELOPE_REFERENCES_MAXIMUM_BYTES) return null;
  const references: StoredReference[] = [];
  for (const text of line.split(",")) {
    const match = ONE.exec(text);
    if (match === null) return null;
    const [, root, size, width, height] = match;
    if (size !== undefined) {
      if (!isByteSize(Number(size))) return null;
      references.push({ root: root!, byteSize: Number(size) });
    } else {
      if (Number(width) > 0xffff_ffff || Number(height) > 0xffff_ffff) return null;
      references.push({ root: root!, width: Number(width), height: Number(height) });
    }
  }
  return storedReferenceLine(references) === line ? references : null;
}

/** 🪧️ The scheme under which a scene names a byte file in place of a web address. */
export const BYTE_FILE_URL_SCHEME = "semio-blob:";

/** 🔖️ The URL naming `file`, `semio-blob:` and its reference line; `null` for an inadmissible file. */
export function byteFileUrl(file: ByteReference): string | null {
  const line = byteLink(file) === null ? null : storedReferenceLine([{ root: file.root, byteSize: file.byteSize }]);
  return line === null ? null : BYTE_FILE_URL_SCHEME + line;
}

/** 👓️ The file a `byteFileUrl` names; `null` for every other URL. */
export function parseByteFileUrl(url: string): ByteReference | null {
  if (!url.startsWith(BYTE_FILE_URL_SCHEME)) return null;
  const references = parseStoredReferenceLine(url.slice(BYTE_FILE_URL_SCHEME.length));
  const [first] = references ?? [];
  return references?.length === 1 && isByteReference(first!) ? first : null;
}

const span = (level: number): number => BYTE_CHUNK_BYTES * BYTE_NODE_CHILDREN ** level;
const linkOf = (hash: string, level: number, byteSize: number): ByteTreeLink => (level === 0 ? { hash, kind: "chunk", bytes: byteSize } : { hash, kind: "node", level, byteSize });

/** 🌲️ The link to the root of `file`; `null` for an inadmissible length. */
export function byteLink(file: ByteReference): ByteTreeLink | null {
  if (!ADDRESS.test(file.root) || !isByteSize(file.byteSize)) return null;
  let level = 0;
  while (span(level) < file.byteSize) level += 1;
  return linkOf(file.root, level, file.byteSize);
}

const hex = (bytes: Uint8Array): string => Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");

function checksByteLink(link: ByteTreeLink, bytes: Uint8Array): boolean {
  if (link.kind === "node" && (!Number.isSafeInteger(link.level) || link.level < 1 || !isByteSize(link.byteSize) || link.byteSize > span(link.level))) return false;
  const expected = link.kind === "chunk" ? link.bytes : Math.ceil(link.byteSize / span(link.level - 1)) * 32;
  return bytes.length === expected && blake3Hex(bytes) === link.hash;
}

function nodeChildLink(link: Extract<ByteTreeLink, { kind: "node" }>, bytes: Uint8Array, below: number, at: number): ByteTreeLink {
  const hash = hex(bytes.subarray(at * 32, at * 32 + 32));
  return linkOf(hash, link.level - 1, Math.min(below, link.byteSize - at * below));
}

/** 🚶️ The blobs `bytes` name if they are the blob `link` asks for, in file order; `null` otherwise. */
export function byteLinks(link: ByteTreeLink, bytes: Uint8Array): readonly ByteTreeLink[] | null {
  if (!checksByteLink(link, bytes)) return null;
  if (link.kind === "chunk") return [];
  const below = span(link.level - 1);
  return Array.from({ length: bytes.length / 32 }, (_, at) => nodeChildLink(link, bytes, below, at));
}

/** 🚰️ Chunks asked for at once while a file is read. */
export const BYTE_READ_WINDOW = 8;

const refusal = (code: "blob.reference-invalid" | "blob.missing" | "blob.hash-mismatch", hash: string): Error => Object.assign(new Error(`${code}: ${hash}`), { code });

type ByteBlobVisitor = (link: ByteTreeLink, bytes: Uint8Array) => void | Promise<void>;

async function visitByteTreeBlobs(
  root: ByteTreeLink,
  load: (hash: string) => Promise<Uint8Array | undefined>,
  visit: ByteBlobVisitor,
  signal: AbortSignal | undefined,
): Promise<void> {
  const verified = async (link: ByteTreeLink) => {
    signal?.throwIfAborted();
    const bytes = await load(link.hash);
    if (bytes === undefined) throw refusal("blob.missing", link.hash);
    const children = byteLinks(link, bytes);
    if (children === null) throw refusal("blob.hash-mismatch", link.hash);
    return { link, bytes, children };
  };
  const walk = async (links: readonly ByteTreeLink[]): Promise<void> => {
    for (let from = 0; from < links.length; from += BYTE_READ_WINDOW) {
      const window = links.slice(from, from + BYTE_READ_WINDOW);
      for (const blob of await Promise.all(window.map(verified))) {
        signal?.throwIfAborted();
        await visit(blob.link, blob.bytes);
        if (blob.children.length > 0) await walk(blob.children);
      }
    }
  };
  await walk([root]);
  signal?.throwIfAborted();
}

/** 🌳️ Visits each verified node and chunk in file order without assembling the file. The visitor may apply backpressure. */
export async function visitByteFileBlobs(
  file: ByteReference,
  load: (hash: string) => Promise<Uint8Array | undefined>,
  visit: ByteBlobVisitor,
  signal?: AbortSignal,
): Promise<void> {
  const root = byteLink(file);
  if (root === null) throw refusal("blob.reference-invalid", file.root);
  await visitByteTreeBlobs(root, load, visit, signal);
}

/** 📖️ The verified bytes in the half-open interval [from, to), loading only intersecting tree blobs. */
export async function readByteFileRange(
  file: ByteReference,
  from: number,
  to: number,
  load: (hash: string) => Promise<Uint8Array | undefined>,
  options: ByteFileReadControl = {},
): Promise<Uint8Array> {
  return readByteFileRangeV1(file, from, to, load, options);
}

type ByteFileReadControl = Readonly<{ signal?: AbortSignal; progress?: (read: number, total: number) => void }>;

/** 🌿️ Creates a reader with up to four verified branch blobs for repeated windows of one transfer. */
export function createByteFileRangeReaderV1(load: (hash: string) => Promise<Uint8Array | undefined>) {
  const branches = new Map<string, Uint8Array>();
  return (file: ByteReference, from: number, to: number, options: ByteFileReadControl = {}) =>
    readByteFileRangeV1(file, from, to, load, options, branches);
}

async function readByteFileRangeV1(
  file: ByteReference,
  from: number,
  to: number,
  load: (hash: string) => Promise<Uint8Array | undefined>,
  options: ByteFileReadControl,
  branches?: Map<string, Uint8Array>,
): Promise<Uint8Array> {
  const root = byteLink(file);
  if (root === null || !Number.isSafeInteger(from) || !Number.isSafeInteger(to) || from < 0 || from > to || to > file.byteSize) throw refusal("blob.reference-invalid", file.root);
  options.signal?.throwIfAborted();
  const result = new Uint8Array(to - from);
  let read = 0;
  const walk = async (links: readonly Readonly<{ link: ByteTreeLink; offset: number }>[]): Promise<void> => {
    for (let at = 0; at < links.length; at += BYTE_READ_WINDOW) {
      const window = links.slice(at, at + BYTE_READ_WINDOW);
      const blobs = await Promise.all(window.map(async ({ link, offset }) => {
        options.signal?.throwIfAborted();
        const cached = link.kind === "node" ? branches?.get(link.hash) : undefined;
        const bytes = cached ?? await load(link.hash);
        options.signal?.throwIfAborted();
        if (bytes === undefined) throw refusal("blob.missing", link.hash);
        if (!checksByteLink(link, bytes)) throw refusal("blob.hash-mismatch", link.hash);
        if (branches && link.kind === "node" && cached === undefined) {
          const owned = new Uint8Array(bytes);
          if (branches.size >= 4) branches.delete(branches.keys().next().value!);
          branches.set(link.hash, owned);
          return { link, offset, bytes: owned };
        }
        return { link, offset, bytes };
      }));
      for (const { link, offset, bytes } of blobs) {
        options.signal?.throwIfAborted();
        if (link.kind === "chunk") {
          const part = bytes.subarray(Math.max(0, from - offset), Math.min(bytes.length, to - offset));
          result.set(part, read);
          read += part.length;
          options.progress?.(read, to - from);
        } else {
          const below = span(link.level - 1);
          const first = Math.floor(Math.max(0, from - offset) / below);
          const end = Math.min(Math.ceil((to - offset) / below), bytes.length / 32);
          await walk(Array.from({ length: end - first }, (_, index) => {
            const at = first + index;
            return { link: nodeChildLink(link, bytes, below, at), offset: offset + at * below };
          }));
        }
      }
    }
  };
  if (from < to) await walk([{ link: root, offset: 0 }]);
  options.signal?.throwIfAborted();
  return result;
}

/** 📚️ The bytes of the file, every blob loaded and verified, with progress and cancellation. */
export async function readByteFile(
  file: ByteReference,
  load: (hash: string) => Promise<Uint8Array | undefined>,
  options: Readonly<{ signal?: AbortSignal; progress?: (read: number, total: number) => void }> = {},
): Promise<Uint8Array> {
  return readByteFileRange(file, 0, file.byteSize, load, options);
}

/** 🚿️ Chunks handed to the store at once while a file is written. */
export const BYTE_WRITE_WINDOW = 64;

/** 📝️ Writes the `byteSize` bytes `read` yields slice by slice as a byte file, one window of blobs in memory at a time, and
 * answers its reference. `progress` receives the byte count stored so far; `signal` stops between windows. */
export async function writeByteFile(
  byteSize: number,
  read: (from: number, to: number) => Promise<Uint8Array>,
  store: (blobs: readonly Readonly<{ hash: string; bytes: Uint8Array }>[]) => Promise<void>,
  options: Readonly<{ signal?: AbortSignal; progress?: (written: number, total: number) => void }> = {},
): Promise<ByteReference> {
  if (!isByteSize(byteSize)) throw refusal("blob.reference-invalid", String(byteSize));
  const blob = (bytes: Uint8Array) => ({ hash: blake3Hex(bytes), bytes });
  let layer: string[] = [];
  for (let from = 0; from < byteSize; from += BYTE_WRITE_WINDOW * BYTE_CHUNK_BYTES) {
    options.signal?.throwIfAborted();
    const to = Math.min(byteSize, from + BYTE_WRITE_WINDOW * BYTE_CHUNK_BYTES), window = await read(from, to);
    options.signal?.throwIfAborted();
    if (window.length !== to - from) throw refusal("blob.missing", String(from));
    const chunks = Array.from({ length: Math.ceil(window.length / BYTE_CHUNK_BYTES) }, (_, at) => blob(window.subarray(at * BYTE_CHUNK_BYTES, (at + 1) * BYTE_CHUNK_BYTES)));
    await store(chunks);
    options.signal?.throwIfAborted();
    layer.push(...chunks.map((chunk) => chunk.hash));
    options.progress?.(to, byteSize);
  }
  while (layer.length > 1) {
    options.signal?.throwIfAborted();
    const nodes = Array.from({ length: Math.ceil(layer.length / BYTE_NODE_CHILDREN) }, (_, at) =>
      blob(Uint8Array.from(layer.slice(at * BYTE_NODE_CHILDREN, (at + 1) * BYTE_NODE_CHILDREN).join("").match(/../g)!, (pair) => Number.parseInt(pair, 16))),
    );
    await store(nodes);
    layer = nodes.map((node) => node.hash);
  }
  options.signal?.throwIfAborted();
  return { root: layer[0]!, byteSize };
}

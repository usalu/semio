/** 🗃️ A stored byte file (a font, an original picture) as an operation names it, the TypeScript twin of `🦀️.rs`: the root blob
 * lists the addresses of the file's chunks, so a peer or a hub walks it like an image tree.
 * @see ./🦀️.rs */
import { blake3Hex } from "../../../🔏️hash/🟦️.ts";

export const BYTE_CHUNK_BYTES = 65_536;
const HEADER = [0x53, 0x4d, 0x42, 0x46, 1];
const HEADER_BYTES = 13;
export const BYTE_FILE_MAXIMUM_BYTES = Math.floor((BYTE_CHUNK_BYTES - HEADER_BYTES) / 32) * BYTE_CHUNK_BYTES;

/** 🗃️ One stored byte file: the BLAKE3 of its root blob, as 64 hex digits, and the length of the file. */
export type ByteReference = Readonly<{ root: string; byteSize: number }>;
/** 🔗️ One chunk a root names, and the length it has to have. */
export type ByteChunk = Readonly<{ hash: string; bytes: number }>;
export type ByteTreeRefusal = "size" | "corrupt" | "malformed";

/** 🚫️ Why a byte file cannot be built or read. */
export class ByteTreeError extends Error {
  readonly refusal: ByteTreeRefusal;
  constructor(refusal: ByteTreeRefusal) {
    super(`byte tree: ${refusal}`);
    this.refusal = refusal;
  }
}

const chunkLength = (byteSize: number, index: number): number => Math.min(BYTE_CHUNK_BYTES, byteSize - index * BYTE_CHUNK_BYTES);

function chunkCount(byteSize: number): number {
  if (!Number.isInteger(byteSize) || byteSize < 1 || byteSize > BYTE_FILE_MAXIMUM_BYTES) throw new ByteTreeError("size");
  return Math.ceil(byteSize / BYTE_CHUNK_BYTES);
}

/** 🚶️ Checks that `root` is the root blob of `reference` and names its chunks in file order. */
export function byteChunks(reference: ByteReference, root: Uint8Array): readonly ByteChunk[] {
  const count = chunkCount(reference.byteSize);
  if (blake3Hex(root) !== reference.root) throw new ByteTreeError("corrupt");
  if (root.length !== HEADER_BYTES + count * 32 || HEADER.some((byte, at) => root[at] !== byte) || new DataView(root.buffer, root.byteOffset, root.byteLength).getBigUint64(5, true) !== BigInt(reference.byteSize)) throw new ByteTreeError("malformed");
  return Array.from({ length: count }, (_, index) => ({
    hash: Array.from(root.subarray(HEADER_BYTES + index * 32, HEADER_BYTES + (index + 1) * 32), (byte) => byte.toString(16).padStart(2, "0")).join(""),
    bytes: chunkLength(reference.byteSize, index),
  }));
}

/** 📦️ Builds the root of a file fed one chunk at a time, so the caller shows progress and cancels by dropping it. */
export class ByteTreeJob {
  private readonly chunks: string[] = [];
  private readonly count: number;
  private readonly byteSize: number;
  constructor(byteSize: number) {
    this.byteSize = byteSize;
    this.count = chunkCount(byteSize);
  }
  /** 📏️ Length of the chunk to push next; `undefined` when every chunk is in. */
  get nextLength(): number | undefined {
    return this.chunks.length < this.count ? chunkLength(this.byteSize, this.chunks.length) : undefined;
  }
  /** ➕️ Takes the next chunk and answers its address, under which the caller stores it. */
  push(chunk: Uint8Array): string {
    if (chunk.length !== this.nextLength) throw new ByteTreeError("size");
    const address = blake3Hex(chunk);
    this.chunks.push(address);
    return address;
  }
  /** 🏁️ The reference and the root blob, stored under `root` after the chunks. */
  finish(): Readonly<{ reference: ByteReference; root: Uint8Array }> {
    if (this.nextLength !== undefined) throw new ByteTreeError("size");
    const root = new Uint8Array(HEADER_BYTES + this.count * 32);
    root.set(HEADER);
    new DataView(root.buffer).setBigUint64(5, BigInt(this.byteSize), true);
    this.chunks.forEach((chunk, index) => {
      for (let at = 0; at < 32; at++) root[HEADER_BYTES + index * 32 + at] = Number.parseInt(chunk.slice(at * 2, at * 2 + 2), 16);
    });
    return { reference: { root: blake3Hex(root), byteSize: this.byteSize }, root };
  }
}

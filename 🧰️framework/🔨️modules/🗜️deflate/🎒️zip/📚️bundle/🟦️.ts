/** 📚️ Several named files as one stored ZIP, written in bounded steps: the size is known before the first byte, names are unique and the same files always give the same bytes. Twin of the Rust module. */
import { StoredZipStream } from "../🧵️stream/🟦️.ts";

export const BUNDLE_ENTRY_CAPACITY = 1024;
export const BUNDLE_NAME_BYTES = 256;
const END_BYTES = 22;
const encoder = new TextEncoder();

export type BundleRefusal = "name" | "count" | "size";
export type BundleFile = { readonly name: string; readonly bytes: Uint8Array };

/** 🧮️ Bytes one entry adds: local header, data, data descriptor and central directory record. */
export const bundleEntryBytes = (nameBytes: number, dataBytes: number): number => dataBytes + 2 * nameBytes + 30 + 16 + 46;

/** 💰️ The archive size of the files admitted so far; a refused file changes nothing. */
export class BundleBudget {
  private entries = 0;
  private body = 0;
  archiveBytes(): number {
    return this.body + END_BYTES;
  }
  admit(nameBytes: number, dataBytes: number, maximum: number): BundleRefusal | null {
    if (!Number.isSafeInteger(nameBytes) || nameBytes < 1 || nameBytes > BUNDLE_NAME_BYTES) return "name";
    if (this.entries === BUNDLE_ENTRY_CAPACITY) return "count";
    if (!Number.isSafeInteger(dataBytes) || dataBytes < 0 || !Number.isSafeInteger(maximum)) return "size";
    const body = this.body + bundleEntryBytes(nameBytes, dataBytes);
    if (body + END_BYTES > maximum) return "size";
    this.body = body;
    this.entries++;
    return null;
  }
}

/** 🏷️ `name`, or `name-2`, `name-3`, … ahead of the extension when it is taken; `null` when no name fits. */
export function uniqueName(name: string, taken: (candidate: string) => boolean): string | null {
  const dot = name.lastIndexOf(".");
  const [stem, extension] = dot > 0 ? [name.slice(0, dot), name.slice(dot)] : [name, ""];
  for (let count = 1; count <= BUNDLE_ENTRY_CAPACITY; count++) {
    const candidate = count === 1 ? name : `${stem}-${count}${extension}`;
    if (!taken(candidate)) return candidate && encoder.encode(candidate).length <= BUNDLE_NAME_BYTES ? candidate : null;
  }
  return null;
}

export type BundleTurn = { readonly chunks: readonly Uint8Array[]; readonly done: boolean };

/** 📤️ Resumable writer fed one file at a time, so a caller can free each file once it is in the archive; it keeps names and checksums, never file bytes. */
export class BundleWriter {
  private readonly stream = new StoredZipStream();
  private offset = 0;
  private open = false;
  private done = false;
  /** ▶️ About `maximum` further bytes of one entry; `done` once it is closed. The same file is passed until then. */
  entry(file: BundleFile, maximum: number): BundleTurn {
    const chunks: Uint8Array[] = [];
    for (let written = 0; written < Math.max(1, maximum); ) {
      const closing = this.open && this.offset >= file.bytes.length;
      let chunk: Uint8Array;
      if (!this.open) {
        this.open = true;
        chunk = this.stream.beginEntry(file.name);
      } else if (!closing) {
        const end = Math.min(file.bytes.length, this.offset + StoredZipStream.maximumChunkBytes);
        chunk = this.stream.writeChunk(file.bytes.subarray(this.offset, end));
        this.offset = end;
      } else {
        this.open = false;
        this.offset = 0;
        chunk = this.stream.endEntry();
      }
      chunks.push(chunk);
      written += chunk.length;
      if (closing) return { chunks, done: true };
    }
    return { chunks, done: false };
  }
  /** 🏁️ The central directory in steps of about `maximum` bytes; `done` once the archive is whole. */
  finish(maximum: number): BundleTurn {
    const chunks: Uint8Array[] = [];
    for (let written = 0; !this.done && written < Math.max(1, maximum); ) {
      const chunk = this.stream.finishOne();
      if (!chunk) this.done = true;
      else {
        chunks.push(chunk);
        written += chunk.length;
      }
    }
    return { chunks, done: this.done };
  }
}

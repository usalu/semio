/** 🧵️ Incremental stored ZIP32 writer with UTF-8 names and data descriptors.
 * @see https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT
 */
import { crc32, zipEnding, zipRecordFromMetadata } from "../🟦️.ts";

const encoder = new TextEncoder();
const LIMIT = 0xfffffffe;
type Entry = { name: string; offset: number; crc: number; size: number };

/** 📤️ Emits bounded records without retaining file contents. */
export class StoredZipStream {
  static readonly maximumChunkBytes = 4096;
  private readonly entries: Entry[] = [];
  private current: Entry | null = null;
  private offset = 0;
  private directoryOffset = 0;
  private directoryIndex = 0;
  private phase: "entries" | "directory" | "done" = "entries";

  constructor(private readonly dosDate?: number) {}

  private advance(length: number): void {
    if (this.offset + length > LIMIT) throw new RangeError("ZIP32 archive exceeds its size limit");
    this.offset += length;
  }

  /** 🏷️ Starts one stored member and emits its local header. */
  beginEntry(name: string): Uint8Array {
    const length = encoder.encode(name).length;
    if (this.phase !== "entries" || this.current) throw new Error("Cannot begin a ZIP entry now");
    if (!length || length > 0xffff || this.entries.length >= 0xfffe) throw new RangeError("ZIP32 entry limit exceeded");
    const entry: Entry = { name, offset: this.offset, crc: 0, size: 0 };
    const { local } = zipRecordFromMetadata({ name, method: 0, crc: 0, payloadSize: 0, originalSize: 0 }, entry.offset, this.dosDate);
    new DataView(local.buffer).setUint16(6, 0x0808, true);
    this.advance(local.length);
    this.current = entry;
    return local;
  }

  /** 📥️ Emits a piece of the current member and updates its checksum. */
  writeChunk(bytes: Uint8Array): Uint8Array {
    const entry = this.current;
    if (!entry || this.phase !== "entries") throw new Error("No open ZIP entry");
    if (bytes.length > StoredZipStream.maximumChunkBytes || entry.size + bytes.length > LIMIT) throw new RangeError("ZIP32 chunk or entry limit exceeded");
    this.advance(bytes.length);
    entry.crc = crc32(bytes, entry.crc);
    entry.size += bytes.length;
    return bytes;
  }

  /** ✅️ Closes the current member with its checksum and lengths. */
  endEntry(): Uint8Array {
    const entry = this.current;
    if (!entry || this.phase !== "entries") throw new Error("No open ZIP entry");
    const descriptor = new Uint8Array(16);
    const view = new DataView(descriptor.buffer);
    view.setUint32(0, 0x08074b50, true);
    view.setUint32(4, entry.crc, true);
    view.setUint32(8, entry.size, true);
    view.setUint32(12, entry.size, true);
    this.advance(descriptor.length);
    this.entries.push(entry);
    this.current = null;
    return descriptor;
  }

  /** 🏁️ Emits one central record, the ending, or null after completion. */
  finishOne(): Uint8Array | null {
    if (this.current) throw new Error("Cannot finish with an open ZIP entry");
    if (this.phase === "done") return null;
    if (this.phase === "entries") {
      this.directoryOffset = this.offset;
      this.phase = "directory";
    }
    const entry = this.entries[this.directoryIndex];
    if (entry) {
      const { directory } = zipRecordFromMetadata({ name: entry.name, method: 0, crc: entry.crc, payloadSize: entry.size, originalSize: entry.size }, entry.offset, this.dosDate);
      new DataView(directory.buffer).setUint16(8, 0x0808, true);
      this.advance(directory.length);
      this.directoryIndex++;
      return directory;
    }
    const ending = zipEnding(this.entries.length, this.offset - this.directoryOffset, this.directoryOffset, "");
    this.advance(ending.length);
    this.phase = "done";
    return ending;
  }
}

/** 📦️ Writes one stored member with the native streaming ZIP32 record layout. */
export function openSingleStoredZipMemberV1(name: string, expectedBytes?: number, maximumBytes = LIMIT) {
  const nameLength = encoder.encode(name).length;
  if (!nameLength || nameLength > 256 || /[\\:\p{Cc}]/u.test(name) || name.split("/").some(part => !part || part === "." || part === "..")) {
    throw new Error("Unsafe ZIP32 entry name");
  }
  const headerBytes = 30 + nameLength;
  const footerBytes = 16 + 46 + nameLength + 22;
  const limit = Math.min(maximumBytes, LIMIT - headerBytes - footerBytes);
  if (!Number.isSafeInteger(maximumBytes) || maximumBytes <= 0 ||
      expectedBytes !== undefined && (!Number.isSafeInteger(expectedBytes) || expectedBytes <= 0 || expectedBytes > limit)) {
    throw new RangeError("ZIP32 member exceeds its size limit");
  }
  const zip = new StoredZipStream(0x21);
  const header = zip.beginEntry(name);
  let length = 0;
  let finished = false;
  return {
    header,
    append(page: Uint8Array): Uint8Array {
      if (finished) throw new Error("ZIP32 member is closed");
      if (!page.byteLength || page.byteLength > 65536 || length + page.byteLength > (expectedBytes ?? limit)) {
        throw new RangeError("Invalid ZIP32 member page");
      }
      const size = StoredZipStream.maximumChunkBytes;
      for (let offset = 0; offset < page.byteLength; offset += size) zip.writeChunk(page.subarray(offset, offset + size));
      length += page.byteLength;
      return page;
    },
    finish(): readonly Uint8Array[] {
      if (finished) throw new Error("ZIP32 member is closed");
      if (!length || expectedBytes !== undefined && length !== expectedBytes) throw new RangeError("Incomplete ZIP32 member");
      const records = [zip.endEntry()];
      for (let record = zip.finishOne(); record !== null; record = zip.finishOne()) records.push(record);
      finished = true;
      return records;
    },
  };
}

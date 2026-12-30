/** 🎒️ Browser-side ZIP records with UTF-8 names, deterministic timestamps and no Node import. Rust twin: `./🦀️.rs`.
 *
 * @see https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT — ZIP file format
 */

const TABLE = Uint32Array.from({ length: 256 }, (_, n) => {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});

/** 🔢️ The CRC-32 (IEEE 802.3) of bytes, continuing from `seed`. */
export function crc32(bytes: Uint8Array, seed = 0): number {
  let c = ~seed >>> 0;
  for (let i = 0; i < bytes.length; i++) c = TABLE[(c ^ bytes[i]!) & 0xff]! ^ (c >>> 8);
  return ~c >>> 0;
}

const encoder = new TextEncoder();
const DOS_DATE = ((2026 - 1980) << 9) | (1 << 5) | 1;

/** 📦️ One file of an archive. */
export type ZipEntry = { readonly name: string; readonly bytes: Uint8Array };

/** 🧾️ ZIP32 metadata for a member whose payload is owned by the caller. */
export type ZipEntryMetadata = {
  readonly name: string;
  readonly method: 0 | 8;
  readonly crc: number;
  readonly payloadSize: number;
  readonly originalSize: number;
};

/** 🧱️ Build the local and central entry records around a known member payload. */
export const zipRecordFromMetadata = (entry: ZipEntryMetadata, offset: number): { readonly local: Uint8Array; readonly directory: Uint8Array } => {
  const name = encoder.encode(entry.name);
  const local = new Uint8Array(30 + name.length);
  const l = new DataView(local.buffer);
  l.setUint32(0, 0x04034b50, true);
  l.setUint16(4, 20, true);
  l.setUint16(6, 0x0800, true);
  l.setUint16(8, entry.method, true);
  l.setUint16(12, DOS_DATE, true);
  l.setUint32(14, entry.crc, true);
  l.setUint32(18, entry.payloadSize, true);
  l.setUint32(22, entry.originalSize, true);
  l.setUint16(26, name.length, true);
  local.set(name, 30);
  const directory = new Uint8Array(46 + name.length);
  const d = new DataView(directory.buffer);
  d.setUint32(0, 0x02014b50, true);
  d.setUint16(4, 20, true);
  d.setUint16(6, 20, true);
  d.setUint16(8, 0x0800, true);
  d.setUint16(10, entry.method, true);
  d.setUint16(14, DOS_DATE, true);
  d.setUint32(16, entry.crc, true);
  d.setUint32(20, entry.payloadSize, true);
  d.setUint32(24, entry.originalSize, true);
  d.setUint16(28, name.length, true);
  d.setUint32(42, offset, true);
  directory.set(name, 46);
  return { local, directory };
};

/** 🗃️ Wrap a stored member without modifying its bytes. */
export const zipRecord = (entry: ZipEntry, offset: number) => zipRecordFromMetadata({
  name: entry.name, method: 0, crc: crc32(entry.bytes), payloadSize: entry.bytes.length, originalSize: entry.bytes.length,
}, offset);

/** 🏁️ The end-of-directory record. */
export const zipEnding = (count: number, size: number, offset: number, comment: string): Uint8Array => {
  const text = encoder.encode(comment);
  const end = new Uint8Array(22 + text.length);
  const view = new DataView(end.buffer);
  view.setUint32(0, 0x06054b50, true);
  view.setUint16(8, count, true);
  view.setUint16(10, count, true);
  view.setUint32(12, size, true);
  view.setUint32(16, offset, true);
  view.setUint16(20, text.length, true);
  end.set(text, 22);
  return end;
};

/** 🗜️ Packs entries into a ZIP archive with stored (uncompressed) members. */
export function writeZip(entries: readonly ZipEntry[], comment = ""): Uint8Array {
  const parts: Uint8Array[] = [];
  const central: Uint8Array[] = [];
  let offset = 0;
  for (const entry of entries) {
    const { local, directory } = zipRecord(entry, offset);
    parts.push(local, entry.bytes);
    central.push(directory);
    offset += local.length + entry.bytes.length;
  }
  const size = central.reduce((sum, part) => sum + part.length, 0);
  const all = [...parts, ...central, zipEnding(entries.length, size, offset, comment)];
  const out = new Uint8Array(all.reduce((sum, part) => sum + part.length, 0));
  let at = 0;
  for (const part of all) {
    out.set(part, at);
    at += part.length;
  }
  return out;
}

const zipText = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

/** 📂️ Reads contiguous ZIP32 stored members as views after validating both headers, extents and CRC. */
export function readStoredZip(bytes: Uint8Array, maximumEntries: number): ZipEntry[] {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const u16 = (at: number) => view.getUint16(at, true);
  const u32 = (at: number) => view.getUint32(at, true);
  const invalid = () => new Error("stored-zip.invalid");
  const lastEnd = bytes.length - 22;
  let end = lastEnd;
  const firstEnd = Math.max(0, lastEnd - 65_535);
  while (end >= firstEnd && (u32(end) !== 0x06054b50 || u16(end + 20) !== lastEnd - end)) end--;
  if (end < firstEnd || u16(end + 4) !== 0 || u16(end + 6) !== 0) throw invalid();
  const count = u16(end + 10);
  let directory = u32(end + 16);
  const boundary = directory;
  if (count > maximumEntries || u16(end + 8) !== count || directory + u32(end + 12) !== end) throw invalid();
  let local = 0;
  const entries: ZipEntry[] = [];
  const names = new Set<string>();
  for (let index = 0; index < count; index++) {
    if (directory + 46 > end || local + 30 > boundary ||
        u32(directory) !== 0x02014b50 || u32(local) !== 0x04034b50) throw invalid();
    const flags = u16(directory + 8);
    const crc = u32(directory + 16);
    const size = u32(directory + 20);
    const nameSize = u16(directory + 28);
    const nextDirectory = directory + 46 + nameSize + u16(directory + 30) + u16(directory + 32);
    if ((flags & ~0x808) !== 0 || nameSize === 0 || nextDirectory > end ||
        u16(directory + 10) !== 0 || size !== u32(directory + 24) ||
        u16(directory + 34) !== 0 || u32(directory + 42) !== local ||
        u16(local + 6) !== flags || u16(local + 8) !== 0 || u16(local + 26) !== nameSize) throw invalid();
    const start = local + 30 + nameSize + u16(local + 28);
    const finish = start + size;
    if (finish > boundary) throw invalid();
    const name = zipText.decode(bytes.subarray(directory + 46, directory + 46 + nameSize));
    if (names.has(name) || name !== zipText.decode(bytes.subarray(local + 30, local + 30 + nameSize))) throw invalid();
    const headerMatches = u32(local + 14) === crc && u32(local + 18) === size && u32(local + 22) === size;
    const descriptor = (at: number) => at + 12 <= boundary && u32(at) === crc && u32(at + 4) === size && u32(at + 8) === size;
    let nextLocal = finish;
    if ((flags & 8) !== 0) {
      if (!headerMatches && (u32(local + 14) !== 0 || u32(local + 18) !== 0 || u32(local + 22) !== 0)) throw invalid();
      if (finish + 16 <= boundary && u32(finish) === 0x08074b50 && descriptor(finish + 4)) nextLocal += 16;
      else if (descriptor(finish)) nextLocal += 12;
      else throw invalid();
    } else if (!headerMatches) throw invalid();
    const payload = bytes.subarray(start, finish);
    if (crc32(payload) !== crc) throw invalid();
    names.add(name);
    entries.push({ name, bytes: payload });
    local = nextLocal;
    directory = nextDirectory;
  }
  if (local !== boundary || directory !== end) throw invalid();
  return entries;
}

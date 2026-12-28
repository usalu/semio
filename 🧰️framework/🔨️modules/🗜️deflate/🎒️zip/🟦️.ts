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

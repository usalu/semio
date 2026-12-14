/** 🗜️ A first-party ZIP writer (stored entries, deterministic timestamps, in memory or streamed to a file) and PNG text-chunk embedding; both need the CRC-32 below.
 *
 * @see https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT — ZIP file format
 * @see https://www.w3.org/TR/png/#11tEXt — PNG textual information
 */

import { createHash } from "node:crypto";
import { open } from "node:fs/promises";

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

const record = (entry: ZipEntry, offset: number): { readonly local: Uint8Array; readonly directory: Uint8Array } => {
  const name = encoder.encode(entry.name);
  const crc = crc32(entry.bytes);
  const local = new Uint8Array(30 + name.length);
  const l = new DataView(local.buffer);
  l.setUint32(0, 0x04034b50, true);
  l.setUint16(4, 20, true);
  l.setUint16(6, 0x0800, true);
  l.setUint16(12, DOS_DATE, true);
  l.setUint32(14, crc, true);
  l.setUint32(18, entry.bytes.length, true);
  l.setUint32(22, entry.bytes.length, true);
  l.setUint16(26, name.length, true);
  local.set(name, 30);
  const directory = new Uint8Array(46 + name.length);
  const d = new DataView(directory.buffer);
  d.setUint32(0, 0x02014b50, true);
  d.setUint16(4, 20, true);
  d.setUint16(6, 20, true);
  d.setUint16(8, 0x0800, true);
  d.setUint16(14, DOS_DATE, true);
  d.setUint32(16, crc, true);
  d.setUint32(20, entry.bytes.length, true);
  d.setUint32(24, entry.bytes.length, true);
  d.setUint16(28, name.length, true);
  d.setUint32(42, offset, true);
  directory.set(name, 46);
  return { local, directory };
};

const ending = (count: number, size: number, offset: number, comment: string): Uint8Array => {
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

/** 🗜️ Packs entries into a ZIP archive with stored (uncompressed) members; PNG frames are already compressed. */
export function writeZip(entries: readonly ZipEntry[], comment = ""): Uint8Array {
  const parts: Uint8Array[] = [];
  const central: Uint8Array[] = [];
  let offset = 0;
  for (const entry of entries) {
    const { local, directory } = record(entry, offset);
    parts.push(local, entry.bytes);
    central.push(directory);
    offset += local.length + entry.bytes.length;
  }
  const size = central.reduce((sum, part) => sum + part.length, 0);
  const all = [...parts, ...central, ending(entries.length, size, offset, comment)];
  const out = new Uint8Array(all.reduce((sum, part) => sum + part.length, 0));
  let at = 0;
  for (const part of all) {
    out.set(part, at);
    at += part.length;
  }
  return out;
}

/** 🌊️ Streams the same archive as {@link writeZip} to `path`, one member in memory at a time, and returns its length and sha-256; `entries` may produce each member (and drop its source) when it is asked for. */
export async function writeZipFile(path: string, entries: AsyncIterable<ZipEntry>, comment = ""): Promise<{ readonly bytes: number; readonly sha256: string }> {
  const handle = await open(path, "w");
  const hash = createHash("sha256");
  const central: Uint8Array[] = [];
  let offset = 0;
  let count = 0;
  const put = async (part: Uint8Array): Promise<void> => {
    await handle.write(part);
    hash.update(part);
    offset += part.length;
  };
  try {
    for await (const entry of entries) {
      const { local, directory } = record(entry, offset);
      await put(local);
      await put(entry.bytes);
      central.push(directory);
      count += 1;
    }
    const start = offset;
    for (const part of central) await put(part);
    await put(ending(count, offset - start, start, comment));
  } finally {
    await handle.close();
  }
  return { bytes: offset, sha256: hash.digest("hex") };
}

const latin1 = (text: string): Uint8Array => Uint8Array.from(text, (c) => c.charCodeAt(0) & 0xff);

/** 🏷️ Inserts `tEXt` chunks (Latin-1 keyword and text, non-Latin characters degrade to `?`) after the IHDR chunk of a PNG. */
export function withPngText(png: Uint8Array, entries: Readonly<Record<string, string>>): Uint8Array {
  const chunks = Object.entries(entries).map(([keyword, text]) => {
    const body = new Uint8Array([...latin1(keyword), 0, ...latin1(text.replace(/[^\x20-\xff]/gu, "?"))]);
    const chunk = new Uint8Array(12 + body.length);
    const view = new DataView(chunk.buffer);
    view.setUint32(0, body.length);
    chunk.set(latin1("tEXt"), 4);
    chunk.set(body, 8);
    view.setUint32(8 + body.length, crc32(chunk.subarray(4, 8 + body.length)));
    return chunk;
  });
  const afterIhdr = 8 + 12 + new DataView(png.buffer, png.byteOffset).getUint32(8);
  const out = new Uint8Array(png.length + chunks.reduce((sum, chunk) => sum + chunk.length, 0));
  out.set(png.subarray(0, afterIhdr), 0);
  let at = afterIhdr;
  for (const chunk of chunks) {
    out.set(chunk, at);
    at += chunk.length;
  }
  out.set(png.subarray(afterIhdr), at);
  return out;
}

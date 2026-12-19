import { brotliCompressSync } from "node:zlib";

type Tables = ReadonlyMap<string, Uint8Array>;

const view = (bytes: Uint8Array): DataView => new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
const tagOf = (value: number): string => String.fromCharCode(value >>> 24, (value >>> 16) & 255, (value >>> 8) & 255, value & 255);

/** 🧱️ The tables of a TrueType font file by tag. */
export function readTables(font: Uint8Array): Tables {
  const data = view(font);
  const tables = new Map<string, Uint8Array>();
  for (let index = 0, count = data.getUint16(4); index < count; index++) {
    const at = 12 + index * 16;
    tables.set(tagOf(data.getUint32(at)), font.subarray(data.getUint32(at + 8), data.getUint32(at + 8) + data.getUint32(at + 12)));
  }
  return tables;
}

/** 🗺️ Code point to glyph index of the Unicode cmap of a font (format 12 preferred, else format 4). */
export function readCmap(cmap: Uint8Array): Map<number, number> {
  const data = view(cmap);
  const found = new Map<number, number>();
  const records = Array.from({ length: data.getUint16(2) }, (_, index) => ({ platform: data.getUint16(4 + index * 8), encoding: data.getUint16(6 + index * 8), offset: data.getUint32(8 + index * 8) }));
  const record = records.find((entry) => entry.platform === 3 && entry.encoding === 10) ?? records.find((entry) => entry.platform === 3 && entry.encoding === 1) ?? records.find((entry) => entry.platform === 0);
  if (record === undefined) throw new Error("The font has no Unicode cmap");
  const format = data.getUint16(record.offset);
  if (format === 12) {
    for (let group = 0, count = data.getUint32(record.offset + 12); group < count; group++) {
      const at = record.offset + 16 + group * 12;
      const start = data.getUint32(at), end = data.getUint32(at + 4), glyph = data.getUint32(at + 8);
      for (let code = start; code <= end; code++) found.set(code, glyph + code - start);
    }
  } else if (format === 4) {
    const segments = data.getUint16(record.offset + 6) / 2;
    const ends = record.offset + 14, starts = ends + segments * 2 + 2, deltas = starts + segments * 2, offsets = deltas + segments * 2;
    for (let segment = 0; segment < segments; segment++) {
      const end = data.getUint16(ends + segment * 2), start = data.getUint16(starts + segment * 2), delta = data.getInt16(deltas + segment * 2), range = data.getUint16(offsets + segment * 2);
      for (let code = start; code <= end && code < 0xffff; code++) {
        const glyph = range === 0 ? (code + delta) & 0xffff : data.getUint16(offsets + segment * 2 + range + (code - start) * 2);
        if (glyph !== 0) found.set(code, range === 0 ? glyph : (glyph + delta) & 0xffff);
      }
    }
  } else throw new Error(`Unsupported cmap format ${format}`);
  return found;
}

const align4 = (length: number): number => (length + 3) & ~3;

function checksum(bytes: Uint8Array): number {
  const padded = new Uint8Array(align4(bytes.length));
  padded.set(bytes);
  const data = view(padded);
  let sum = 0;
  for (let at = 0; at < padded.length; at += 4) sum = (sum + data.getUint32(at)) >>> 0;
  return sum;
}

function assemble(tables: Tables): Uint8Array {
  const tags = [...tables.keys()].sort();
  const header = 12 + tags.length * 16;
  const total = tags.reduce((sum, tag) => sum + align4(tables.get(tag)!.length), header);
  const out = new Uint8Array(total);
  const data = view(out);
  const power = 2 ** Math.floor(Math.log2(tags.length));
  data.setUint32(0, 0x00010000);
  data.setUint16(4, tags.length);
  data.setUint16(6, power * 16);
  data.setUint16(8, Math.log2(power));
  data.setUint16(10, tags.length * 16 - power * 16);
  let offset = header;
  tags.forEach((tag, index) => {
    const table = tables.get(tag)!;
    const at = 12 + index * 16;
    for (let char = 0; char < 4; char++) out[at + char] = tag.charCodeAt(char);
    data.setUint32(at + 4, checksum(table));
    data.setUint32(at + 8, offset);
    data.setUint32(at + 12, table.length);
    out.set(table, offset);
    offset += align4(table.length);
  });
  const adjustment = (0xb1b0afba - checksum(out)) >>> 0;
  const head = tables.get("head");
  if (head !== undefined) data.setUint32(readOffset(out, "head") + 8, adjustment);
  return out;
}

function readOffset(font: Uint8Array, tag: string): number {
  const data = view(font);
  for (let index = 0, count = data.getUint16(4); index < count; index++) if (tagOf(data.getUint32(12 + index * 16)) === tag) return data.getUint32(12 + index * 16 + 8);
  throw new Error(`No ${tag} table`);
}

function cmapTables(mapping: ReadonlyMap<number, number>): Uint8Array {
  const entries = [...mapping].sort((a, b) => a[0] - b[0]);
  const groups: [number, number, number][] = [];
  for (const [code, glyph] of entries) {
    const last = groups.at(-1);
    if (last !== undefined && code === last[1] + 1 && glyph === last[2] + (code - last[0])) last[1] = code;
    else groups.push([code, code, glyph]);
  }
  const bmp = groups.flatMap(([start, end, glyph]): [number, number, number][] => (start > 0xfffe ? [] : [[start, Math.min(end, 0xfffe), glyph]]));
  const segments = bmp.length + 1;
  const format4 = new Uint8Array(16 + segments * 8);
  const f4 = view(format4);
  const power = 2 ** Math.floor(Math.log2(segments));
  f4.setUint16(0, 4); f4.setUint16(2, format4.length); f4.setUint16(6, segments * 2); f4.setUint16(8, power * 2); f4.setUint16(10, Math.log2(power)); f4.setUint16(12, segments * 2 - power * 2);
  const ends = 14, starts = ends + segments * 2 + 2, deltas = starts + segments * 2;
  [...bmp, [0xffff, 0xffff, 0] as [number, number, number]].forEach(([start, end, glyph], index) => {
    f4.setUint16(ends + index * 2, end); f4.setUint16(starts + index * 2, start); f4.setInt16(deltas + index * 2, (glyph - start) << 16 >> 16);
  });
  const format12 = new Uint8Array(16 + groups.length * 12);
  const f12 = view(format12);
  f12.setUint16(0, 12); f12.setUint32(4, format12.length); f12.setUint32(12, groups.length);
  groups.forEach(([start, end, glyph], index) => { f12.setUint32(16 + index * 12, start); f12.setUint32(20 + index * 12, end); f12.setUint32(24 + index * 12, glyph); });
  const out = new Uint8Array(4 + 16 + format4.length + format12.length);
  const data = view(out);
  data.setUint16(2, 2);
  data.setUint16(4, 3); data.setUint16(6, 1); data.setUint32(8, 20);
  data.setUint16(12, 3); data.setUint16(14, 10); data.setUint32(16, 20 + format4.length);
  out.set(format4, 20);
  out.set(format12, 20 + format4.length);
  return out;
}

/** ✂️ `font` (TrueType outlines) reduced to the glyphs of `codePoints`: the outlines, the metrics and a new Unicode cmap stay; layout tables (GSUB, GPOS, GDEF), hinting programs and glyph names go, so a sequence (a ZWJ or flag pair) renders as its single glyphs. */
export function subsetFont(font: Uint8Array, codePoints: ReadonlySet<number>): Uint8Array {
  const tables = readTables(font);
  const need = (tag: string): Uint8Array => tables.get(tag) ?? (() => { throw new Error(`No ${tag} table`); })();
  const head = view(need("head")), maxp = need("maxp"), hhea = need("hhea"), hmtx = view(need("hmtx")), glyf = need("glyf");
  const long = head.getInt16(50) === 1;
  const loca = view(need("loca"));
  const glyphs = view(maxp).getUint16(4);
  const offsetOf = (glyph: number): number => (long ? loca.getUint32(glyph * 4) : loca.getUint16(glyph * 2) * 2);
  const source = readCmap(need("cmap"));
  const mapping = new Map<number, number>();
  const keep = new Set<number>([0]);
  const outline = (glyph: number): Uint8Array => glyf.subarray(offsetOf(glyph), offsetOf(glyph + 1));
  const visit = (glyph: number): void => {
    if (keep.has(glyph) && glyph !== 0) return;
    keep.add(glyph);
    const bytes = outline(glyph);
    if (bytes.length < 10) return;
    const data = view(bytes);
    if (data.getInt16(0) >= 0) return;
    for (let at = 10, more = true; more;) {
      const flags = data.getUint16(at);
      const component = data.getUint16(at + 2);
      if (!keep.has(component)) visit(component);
      more = (flags & 0x20) !== 0;
      at += 4 + (flags & 1 ? 4 : 2) + (flags & 0x8 ? 2 : flags & 0x40 ? 4 : flags & 0x80 ? 8 : 0);
    }
  };
  for (const code of codePoints) {
    const glyph = source.get(code);
    if (glyph !== undefined && glyph < glyphs) { mapping.set(code, glyph); visit(glyph); }
  }
  const order = [...keep].sort((a, b) => a - b);
  const renumber = new Map(order.map((glyph, index) => [glyph, index]));
  const bodies = order.map((glyph) => {
    const copy = Uint8Array.from(outline(glyph));
    if (copy.length >= 10 && view(copy).getInt16(0) < 0) {
      const data = view(copy);
      for (let at = 10, more = true; more;) {
        const flags = data.getUint16(at);
        data.setUint16(at + 2, renumber.get(data.getUint16(at + 2))!);
        more = (flags & 0x20) !== 0;
        at += 4 + (flags & 1 ? 4 : 2) + (flags & 0x8 ? 2 : flags & 0x40 ? 4 : flags & 0x80 ? 8 : 0);
      }
    }
    return copy;
  });
  const newGlyf = new Uint8Array(bodies.reduce((sum, body) => sum + align4(body.length), 0));
  const newLoca = new Uint8Array((order.length + 1) * 4);
  const locaView = view(newLoca);
  let at = 0;
  bodies.forEach((body, index) => { locaView.setUint32(index * 4, at); newGlyf.set(body, at); at += align4(body.length); });
  locaView.setUint32(order.length * 4, at);
  const metrics = view(hhea).getUint16(34);
  const newHmtx = new Uint8Array(order.length * 4);
  const hm = view(newHmtx);
  order.forEach((glyph, index) => {
    hm.setUint16(index * 4, hmtx.getUint16(Math.min(glyph, metrics - 1) * 4));
    hm.setInt16(index * 4 + 2, glyph < metrics ? hmtx.getInt16(glyph * 4 + 2) : hmtx.getInt16(metrics * 4 + (glyph - metrics) * 2));
  });
  const newHead = Uint8Array.from(need("head"));
  view(newHead).setInt16(50, 1);
  view(newHead).setUint32(8, 0);
  const newHhea = Uint8Array.from(need("hhea"));
  view(newHhea).setUint16(34, order.length);
  const newMaxp = Uint8Array.from(maxp);
  view(newMaxp).setUint16(4, order.length);
  const post = Uint8Array.from(need("post").subarray(0, 32));
  view(post).setUint32(0, 0x00030000);
  const out = new Map<string, Uint8Array>([["head", newHead], ["hhea", newHhea], ["maxp", newMaxp], ["hmtx", newHmtx], ["glyf", newGlyf], ["loca", newLoca], ["post", post], ["cmap", cmapTables(new Map([...mapping].map(([code, glyph]) => [code, renumber.get(glyph)!])))]]);
  for (const tag of ["OS/2", "name"]) if (tables.has(tag)) out.set(tag, tables.get(tag)!);
  return assemble(out);
}

const KNOWN = ["cmap", "head", "hhea", "hmtx", "maxp", "name", "OS/2", "post", "cvt ", "fpgm", "glyf", "loca", "prep"];

function base128(value: number): number[] {
  const bytes = [value & 127];
  for (let rest = value >>> 7; rest > 0; rest >>>= 7) bytes.unshift((rest & 127) | 128);
  return bytes;
}

/** 🗜️ `font` as a WOFF2 file: the tables brotli-compressed as one stream, `glyf` and `loca` stored untransformed (transform version 3, which the format admits), so no other tool is needed to read or write it. */
export function woff2Of(font: Uint8Array): Uint8Array {
  const tables = readTables(font);
  const tags = ["cmap", "glyf", "loca", "head", "hhea", "hmtx", "maxp", "name", "OS/2", "post"].filter((tag) => tables.has(tag));
  const directory = tags.flatMap((tag) => [(KNOWN.indexOf(tag) | ((tag === "glyf" || tag === "loca") ? 0xc0 : 0)), ...base128(tables.get(tag)!.length)]);
  const body = new Uint8Array(tags.reduce((sum, tag) => sum + tables.get(tag)!.length, 0));
  let at = 0;
  for (const tag of tags) { body.set(tables.get(tag)!, at); at += tables.get(tag)!.length; }
  const compressed = brotliCompressSync(body);
  const size = align4(48 + directory.length + compressed.length);
  const out = new Uint8Array(size);
  const data = view(out);
  out.set([0x77, 0x4f, 0x46, 0x32]);
  data.setUint32(4, 0x00010000);
  data.setUint32(8, size);
  data.setUint16(12, tags.length);
  data.setUint32(16, align4(12 + tags.length * 16 + tags.reduce((sum, tag) => sum + align4(tables.get(tag)!.length), 0)));
  data.setUint32(20, compressed.length);
  out.set(directory, 48);
  out.set(compressed, 48 + directory.length);
  return out;
}

/** 📐️ `codePoints` as a CSS `unicode-range` value: runs of consecutive code points merged, e.g. `U+20-7E, U+A0`. */
export function unicodeRange(codePoints: Iterable<number>): string {
  const sorted = [...new Set(codePoints)].sort((a, b) => a - b);
  const runs: [number, number][] = [];
  for (const code of sorted) {
    const last = runs.at(-1);
    if (last !== undefined && code === last[1] + 1) last[1] = code;
    else runs.push([code, code]);
  }
  return runs.map(([from, to]) => (from === to ? `U+${from.toString(16).toUpperCase()}` : `U+${from.toString(16).toUpperCase()}-${to.toString(16).toUpperCase()}`)).join(", ");
}

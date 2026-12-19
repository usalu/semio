import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { brotliDecompressSync } from "node:zlib";
import opentype from "opentype.js";
import { describe, expect, it } from "vitest";
import { fallbackCodePoints, withFontRanges } from "../../🏗️builder/🌐️vite/✂️emoji-subset/🟦️.ts";
import { readCmap, readTables, subsetFont, unicodeRange, woff2Of } from "../../🏗️builder/🌐️vite/✂️emoji-subset/🔤️sfnt/🟦️.ts";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../🧰️framework/🔨️modules/🖼️assets/🔤️fonts/😀️noto-emoji/🌐️complete/📖️regular");
const source = new Uint8Array(readFileSync(resolve(root, "🔤️outline.ttf")));
const wanted = new Set([0x26a1, 0x1f916, 0x1f321, 0x1f393, 0x1f1e9, 0x2764, 0x41]);
const parse = (bytes: Uint8Array): opentype.Font => opentype.parse(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer);

describe("the emoji font of the course bundle", () => {
  const subset = subsetFont(source, wanted);
  const original = parse(source);
  const reduced = parse(subset);

  it("keeps the outline and the advance of every wanted glyph that the font covers, as the third-party parser reads them", () => {
    const covered = [...wanted].filter((code) => original.charToGlyph(String.fromCodePoint(code)).index !== 0);
    expect(covered.length).toBeGreaterThanOrEqual(5);
    for (const code of covered) {
      const char = String.fromCodePoint(code);
      const before = original.charToGlyph(char);
      const after = reduced.charToGlyph(char);
      expect(after.index, char).not.toBe(0);
      expect(after.advanceWidth, char).toBe(before.advanceWidth);
      expect(after.getPath(0, 0, 100).commands, char).toEqual(before.getPath(0, 0, 100).commands);
    }
  });

  it("drops every glyph nobody asked for and is a fraction of the source", () => {
    expect(reduced.numGlyphs).toBeLessThan(20);
    expect(subset.length).toBeLessThan(source.length / 20);
    expect(reduced.charToGlyph("\u{1F680}").index).toBe(0);
    expect(readCmap(readTables(subset).get("cmap")!).size).toBeLessThanOrEqual(wanted.size);
    expect(reduced.unitsPerEm).toBe(original.unitsPerEm);
  });

  it("wraps the subset as WOFF2 whose brotli stream holds the very tables of the font", () => {
    const wrapped = woff2Of(subset);
    const data = new DataView(wrapped.buffer, wrapped.byteOffset, wrapped.byteLength);
    expect(String.fromCharCode(...wrapped.subarray(0, 4))).toBe("wOF2");
    expect(data.getUint32(8)).toBe(wrapped.length);
    const count = data.getUint16(12);
    const known = ["cmap", "head", "hhea", "hmtx", "maxp", "name", "OS/2", "post", "cvt ", "fpgm", "glyf", "loca", "prep"];
    let at = 48;
    const entries: { tag: string; length: number }[] = [];
    for (let index = 0; index < count; index++) {
      const flags = wrapped[at++]!;
      let length = 0;
      for (;;) { const byte = wrapped[at++]!; length = length * 128 + (byte & 127); if ((byte & 128) === 0) break; }
      entries.push({ tag: known[flags & 63]!, length });
      expect(flags & 63).toBeLessThan(63);
      expect(flags >> 6, entries.at(-1)!.tag).toBe(["glyf", "loca"].includes(entries.at(-1)!.tag) ? 3 : 0);
    }
    const stream = brotliDecompressSync(wrapped.subarray(at, at + data.getUint32(20)));
    const tables = readTables(subset);
    let cursor = 0;
    for (const { tag, length } of entries) {
      expect(Buffer.from(stream.subarray(cursor, cursor + length)).equals(Buffer.from(tables.get(tag)!)), tag).toBe(true);
      cursor += length;
    }
    expect(cursor).toBe(stream.length);
    expect(wrapped.length).toBeLessThan(40_000);
  });
});

describe("the unicode ranges of the shared font faces", () => {
  const fonts = resolve(root, "../../../");
  const expand = (range: string): Set<number> => new Set(range.split(", ").flatMap((part) => { const [from, to = from] = part.slice(2).split("-").map((hex) => Number.parseInt(hex, 16)); return Array.from({ length: to! - from! + 1 }, (_, index) => from! + index); }));

  it("merges consecutive code points into runs", () => {
    expect(unicodeRange([0x41, 0x42, 0x43, 0x5a, 0x41, 0x1f916])).toBe("U+41-43, U+5A, U+1F916");
  });

  it("gives a face exactly the code points its font maps, as the third-party parser reads them", () => {
    const face = '@font-face{font-family:Anta;src:url(/🖼️assets/🔤️fonts/🚀️anta/🏛️latin/📖️regular/🗜️compressed.woff2)format("woff2");font-display:swap}';
    const ranged = withFontRanges(face, fonts);
    const range = /unicode-range:([^;}]+)/u.exec(ranged)![1]!;
    const font = parse(new Uint8Array(readFileSync(resolve(fonts, "🚀️anta/🏛️latin/📖️regular/🔤️outline.ttf"))));
    const mapped = Object.keys((font.tables as unknown as { cmap: { glyphIndexMap: Record<string, number> } }).cmap.glyphIndexMap).map(Number);
    expect(expand(range)).toEqual(new Set(mapped));
    expect(withFontRanges(ranged, fonts)).toBe(ranged);
    expect(withFontRanges(face, fonts, (family) => family === "Anta")).toBe(face);
  });

  it("names the code points beyond ASCII of a text, and nothing else", () => {
    expect([...fallbackCodePoints(["Energie ⚡ 12 → 🤖", "🇩🇪 a1"])].sort((a, b) => a - b)).toEqual([0x2192, 0x26a1, 0x1f1e9, 0x1f1ea, 0x1f916]);
  });
});

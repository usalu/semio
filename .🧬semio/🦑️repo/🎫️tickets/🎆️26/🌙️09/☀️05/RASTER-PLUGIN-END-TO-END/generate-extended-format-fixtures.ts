/** 🏭️ Writes the BMP, TIFF and WebP fixtures of the decode crates; every expected pixel comes from sharp (TIFF, WebP) or ImageIO through `sips` (BMP). */
import sharp from "sharp";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { execFileSync } from "node:child_process";

let root = import.meta.dir;
while (!existsSync(join(root, "node_modules"))) root = dirname(root);
const pixels = join(root, "🧰️framework/🔨️modules/🔲️pixels");
const editor = join(root, "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor");
const scratch = mkdtempSync(join(tmpdir(), "raster-format-fixtures-"));

let seed = 7;
const random = () => (seed = (seed * 1103515245 + 12345) >>> 0) >>> 24;
const paint = (width: number, height: number, channels: number, pixel: (x: number, y: number) => number[]) =>
  Buffer.from(Array.from({ length: width * height }, (_, i) => pixel(i % width, Math.floor(i / width)).slice(0, channels)).flat());
const scene = (x: number, y: number) => [(x * 9 + y) & 255, (y * 11) & 255, ((x > 11 ? 200 : 30) + (random() >> 3)) & 255, x + y > 20 ? 255 : (x * 12) & 255];
const image = (width: number, height: number, channels: 1 | 2 | 3 | 4, pixel = scene) => sharp(paint(width, height, channels, pixel), { raw: { width, height, channels } });
const decoded = async (file: Buffer, upright = false) => {
  const input = upright ? sharp(file, { ignoreIcc: true }).rotate() : sharp(file, { ignoreIcc: true });
  const { data, info } = await input.toColourspace("srgb").ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  return { width: info.width, height: info.height, rgba: data };
};
type Case = { name: string; colorType: number; base64: string; width: number; height: number; rgba: string };
const row = async (name: string, colorType: number, file: Buffer): Promise<Case> => {
  const { width, height, rgba } = await decoded(file);
  return { name, colorType, base64: file.toString("base64"), width, height, rgba: rgba.toString("base64") };
};
const refusal = (name: string, file: Buffer, en: string, de: string) => ({ name, base64: file.toString("base64"), message: `${en} | ${de}` });
const write = (path: string, value: unknown) => {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, JSON.stringify(value) + "\n");
};

const u16 = (v: number) => Buffer.from([v & 255, (v >> 8) & 255]);
const u32 = (v: number) => {
  const b = Buffer.alloc(4);
  b.writeUInt32LE(v >>> 0);
  return b;
};
type Bmp = { width: number; height: number; bits: number; compression?: number; header?: 12 | 40 | 108; topDown?: boolean; masks?: number[]; palette?: number[][]; data: Buffer };
const bmp = ({ width, height, bits, compression = 0, header = 40, topDown = false, masks = [], palette = [], data }: Bmp) => {
  const dib =
    header === 12
      ? Buffer.concat([u32(12), u16(width), u16(height), u16(1), u16(bits)])
      : Buffer.concat([u32(header), u32(width), u32(topDown ? -height : height), u16(1), u16(bits), u32(compression), u32(data.length), u32(2835), u32(2835), u32(palette.length), u32(0)]);
  const extra = header === 108 ? Buffer.concat([...[0, 1, 2, 3].map((i) => u32(masks[i] ?? 0)), u32(0x73524742), Buffer.alloc(48)]) : Buffer.concat(masks.map(u32));
  const table = Buffer.from(palette.flatMap(([r, g, b]) => (header === 12 ? [b!, g!, r!] : [b!, g!, r!, 0])));
  const offset = 14 + dib.length + extra.length + table.length;
  return Buffer.concat([Buffer.from("BM"), u32(offset + data.length), u32(0), u32(offset), dib, extra, table, data]);
};
const rows = (width: number, height: number, bits: number, value: (x: number, y: number) => number, topDown = false) => {
  const stride = Math.floor((width * bits + 31) / 32) * 4;
  const out = Buffer.alloc(stride * height);
  for (let stored = 0; stored < height; stored++) {
    const y = topDown ? stored : height - 1 - stored;
    for (let x = 0; x < width; x++) {
      const v = value(x, y) >>> 0;
      if (bits < 8) out[stored * stride + Math.floor((x * bits) / 8)]! |= v << (8 - bits - ((x * bits) % 8));
      else for (let k = 0; k < bits / 8; k++) out[stored * stride + (x * bits) / 8 + k] = (v >>> (8 * k)) & 255;
    }
  }
  return out;
};
const colors = (count: number) => Array.from({ length: count }, (_, i) => [(i * 37) & 255, (i * 91 + 40) & 255, (255 - i * 13) & 255]);
const bgr = (x: number, y: number) => (((x * 30) & 255) << 16) | (((y * 40) & 255) << 8) | ((x * y * 7) & 255);
const rle8 = Buffer.from([4, 1, 0, 3, 2, 3, 4, 0, 0, 0, 0, 7, 1, 2, 3, 4, 5, 6, 7, 0, 0, 0, 3, 5, 4, 6, 0, 1]);
const rle4 = Buffer.from([7, 0x12, 0, 0, 0, 5, 0x34, 0x56, 0x70, 0, 2, 0x89, 0, 0, 6, 0xab, 1, 0xc0, 0, 1]);
const bmpFiles: [string, number, Buffer][] = [
  ["rgb24-bottom-up", 2, bmp({ width: 7, height: 5, bits: 24, data: rows(7, 5, 24, bgr) })],
  ["rgb24-top-down", 2, bmp({ width: 7, height: 5, bits: 24, topDown: true, data: rows(7, 5, 24, bgr, true) })],
  ["rgb32", 2, bmp({ width: 5, height: 4, bits: 32, data: rows(5, 4, 32, bgr) })],
  ["rgba32-bitfields-v4", 6, bmp({ width: 5, height: 4, bits: 32, compression: 3, header: 108, masks: [0xff0000, 0xff00, 0xff, 0xff000000], data: rows(5, 4, 32, (x, y) => (bgr(x, y) | ((60 + x * 40 + y) << 24)) >>> 0) })],
  ["rgb16-555", 2, bmp({ width: 6, height: 3, bits: 16, data: rows(6, 3, 16, (x, y) => ((x * 5) << 10) | ((y * 9) << 5) | (x + y * 3)) })],
  ["rgb16-565-bitfields", 2, bmp({ width: 6, height: 3, bits: 16, compression: 3, masks: [0xf800, 0x7e0, 0x1f], data: rows(6, 3, 16, (x, y) => ((x * 5) << 11) | ((y * 21) << 5) | (x + y * 3)) })],
  ["palette8", 2, bmp({ width: 9, height: 4, bits: 8, palette: colors(200), data: rows(9, 4, 8, (x, y) => (x * 17 + y * 31) % 200) })],
  ["palette4", 2, bmp({ width: 9, height: 4, bits: 4, palette: colors(16), data: rows(9, 4, 4, (x, y) => (x + y * 5) % 16) })],
  ["palette1", 2, bmp({ width: 19, height: 3, bits: 1, palette: colors(2), data: rows(19, 3, 1, (x, y) => (x + y) % 3 === 0 ? 1 : 0) })],
  ["os2-core-header", 2, bmp({ width: 5, height: 3, bits: 8, header: 12, palette: colors(256), data: rows(5, 3, 8, (x, y) => x * 40 + y) })],
  ["rle8", 6, bmp({ width: 7, height: 3, bits: 8, compression: 1, palette: colors(8), data: rle8 })],
  ["rle4", 6, bmp({ width: 7, height: 3, bits: 4, compression: 2, palette: colors(16), data: rle4 })],
];
const bmpCases: Case[] = [];
for (const [name, colorType, file] of bmpFiles) {
  const source = join(scratch, `${name}.bmp`);
  const target = join(scratch, `${name}.png`);
  writeFileSync(source, file);
  execFileSync("sips", ["-s", "format", "png", source, "--out", target], { stdio: "ignore" });
  const { width, height, rgba } = await decoded(readFileSync(target));
  if (name === "rgb16-555") {
    for (let at = 0; at < rgba.length; at++) {
      if (at % 4 === 3) continue;
      const full = Math.round(((rgba[at]! >> 3) * 255) / 31);
      if (full - rgba[at]! > 7) throw new Error("ImageIO and the specification disagree beyond 5-bit truncation");
      rgba[at] = full;
    }
  }
  bmpCases.push({ name, colorType, base64: file.toString("base64"), width, height, rgba: rgba.toString("base64") });
}
write(join(pixels, "🧇️bmp/📥️decode/🧪️tests/🧫️fixtures/🔣️.json"), {
  cases: bmpCases,
  refused: [
    refusal("embedded-jpeg", bmp({ width: 2, height: 2, bits: 24, compression: 4, data: Buffer.alloc(4) }), "BMP with embedded JPEG or PNG data or Huffman compression is not supported.", "BMP mit eingebetteten JPEG- oder PNG-Daten oder Huffman-Kompression wird nicht unterstützt."),
    refusal("two-bit", bmp({ width: 2, height: 2, bits: 2, data: Buffer.alloc(8) }), "Only BMP with 1, 4, 8, 16, 24 or 32 bits per pixel is supported.", "Nur BMP mit 1, 4, 8, 16, 24 oder 32 Bit je Pixel wird unterstützt."),
    refusal("truncated", bmp({ width: 7, height: 5, bits: 24, data: Buffer.alloc(20) }), "The BMP file ends too early.", "Die BMP-Datei endet vorzeitig."),
  ],
});

const tiffOf = async (width: number, height: number, channels: 3 | 4, options: Parameters<ReturnType<typeof sharp>["tiff"]>[0]) => image(width, height, channels).tiff(options).toBuffer();
type Entry = [tag: number, type: 3 | 4, values: number[]];
const tiff = (little: boolean, entries: Entry[], data: Buffer, second?: Entry[]) => {
  const b16 = (v: number) => (little ? u16(v) : u16(v).reverse());
  const b32 = (v: number) => (little ? u32(v) : u32(v).reverse());
  const parts: Buffer[] = [data];
  let at = 8 + data.length;
  const directory = (list: Entry[], next: (end: number) => number) => {
    const offset = at;
    let tail = offset + 2 + list.length * 12 + 4;
    const extra: Buffer[] = [];
    const head = list.map(([tag, type, values]) => {
      const encoded = Buffer.concat(values.map((v) => (type === 3 ? b16(v) : b32(v))));
      let field = Buffer.concat([encoded, Buffer.alloc(Math.max(0, 4 - encoded.length))]);
      if (encoded.length > 4) {
        field = b32(tail);
        extra.push(encoded);
        tail += encoded.length;
      }
      return Buffer.concat([b16(tag), b16(type), b32(values.length), field]);
    });
    parts.push(b16(list.length), ...head, b32(next(tail)), ...extra);
    at = tail;
    return offset;
  };
  const first = at;
  directory(entries, (end) => (second ? end : 0));
  if (second) directory(second, () => 0);
  return Buffer.concat([Buffer.from(little ? "II" : "MM"), b16(42), b32(first), ...parts]);
};
const plain = (width: number, height: number, samples: number, photometric: number, data: Buffer, extra: Entry[] = []): Entry[] =>
  (
    [
      [256, 3, [width]],
      [257, 3, [height]],
      [258, 3, Array(samples).fill(8)],
      [259, 3, [1]],
      [262, 3, [photometric]],
      [273, 4, [8]],
      [277, 3, [samples]],
      [278, 3, [height]],
      [279, 4, [data.length]],
      ...extra,
    ] as Entry[]
  ).sort((a, b) => a[0] - b[0]);
const rgbBytes = paint(5, 3, 3, scene);
const greyBytes = paint(5, 3, 1, scene);
const indexBytes = paint(5, 3, 1, (x, y) => [x + y * 5]);
const palette = colors(256);
const colorMap: Entry = [320, 3, [0, 1, 2].flatMap((c) => palette.map((entry) => entry[c]! * 257))];
const tiffCases: Case[] = [
  await row("rgb-none", 2, await tiffOf(23, 17, 3, { compression: "none" })),
  await row("rgb-lzw-predictor", 2, await tiffOf(96, 40, 3, { compression: "lzw", predictor: "horizontal" })),
  await row("rgb-lzw-plain", 2, await tiffOf(96, 40, 3, { compression: "lzw", predictor: "none" })),
  await row("rgba-deflate", 6, await tiffOf(64, 48, 4, { compression: "deflate", predictor: "horizontal" })),
  await row("rgb-packbits", 2, await tiffOf(23, 17, 3, { compression: "packbits" })),
  await row("rgb-tiled-deflate", 2, await tiffOf(48, 40, 3, { compression: "deflate", tile: true, tileWidth: 32, tileHeight: 32 })),
  await row("grey-lzw", 0, await image(21, 13, 3).toColourspace("b-w").tiff({ compression: "lzw" }).toBuffer()),
  await row("big-endian-rgb", 2, tiff(false, plain(5, 3, 3, 2, rgbBytes), rgbBytes)),
  await row("white-is-zero", 0, tiff(true, plain(5, 3, 1, 0, greyBytes), greyBytes)),
  await row("palette", 3, tiff(false, plain(5, 3, 1, 3, indexBytes, [colorMap]), indexBytes)),
];
write(join(pixels, "🗂️tiff/📥️decode/🧪️tests/🧫️fixtures/🔣️.json"), {
  cases: tiffCases,
  refused: [
    refusal("cmyk", await image(8, 8, 3).toColourspace("cmyk").tiff({ compression: "none" }).toBuffer(), "CMYK TIFF is not supported. Convert it to RGB.", "CMYK-TIFF wird nicht unterstützt. Wandle es in RGB um."),
    refusal("sixteen-bit", await image(8, 8, 3).toColourspace("rgb16").tiff({ compression: "none" }).toBuffer(), "Only TIFF with 8 bits per sample is supported (not 1, 4, 16 or 32 bit).", "Nur TIFF mit 8 Bit je Kanal wird unterstützt (nicht 1, 4, 16 oder 32 Bit)."),
    refusal("jpeg-compressed", await tiffOf(16, 16, 3, { compression: "jpeg" }), "This TIFF compression (for example JPEG or fax) is not supported.", "Diese TIFF-Kompression (zum Beispiel JPEG oder Fax) wird nicht unterstützt."),
    refusal("two-pages", tiff(true, plain(5, 3, 3, 2, rgbBytes), rgbBytes, plain(5, 3, 3, 2, rgbBytes)), "Multi-page TIFF is not supported. Save one page and import it.", "Mehrseitige TIFF-Dateien werden nicht unterstützt. Speichere eine Seite und importiere sie."),
  ],
});

const few = (x: number, y: number) => [[10, 20, 30, 255], [200, 40, 40, 255], [40, 200, 90, 128], [240, 240, 10, 255], [0, 0, 0, 0]][(Math.floor(x / 3) + Math.floor(y / 2)) % 5]!;
const noise = () => [random(), random(), random(), 255];
const webp = (width: number, height: number, channels: 3 | 4, options: Parameters<ReturnType<typeof sharp>["webp"]>[0], pixel = scene) => image(width, height, channels, pixel).webp(options).toBuffer();
const webpCases: Case[] = [
  await row("lossless-scene", 2, await webp(61, 47, 3, { lossless: true, effort: 6 })),
  await row("lossless-alpha", 6, await webp(40, 33, 4, { lossless: true, exact: true })),
  await row("lossless-palette", 6, await webp(37, 21, 4, { lossless: true, effort: 6, exact: true }, few)),
  await row("lossless-noise", 2, await webp(48, 32, 3, { lossless: true, effort: 0 }, noise)),
  await row("lossless-large", 2, await webp(192, 128, 3, { lossless: true, effort: 6 }, (x, y) => [(x * x + y) & 255, ((x >> 3) * (y >> 3) * 5) & 255, x < 90 ? 20 : (random() >> 2), 255])),
  await row("lossy-q80", 2, await webp(61, 47, 3, { quality: 80 })),
  await row("lossy-q5-filtered", 2, await webp(80, 64, 3, { quality: 5 })),
  await row("lossy-q100", 2, await webp(33, 18, 3, { quality: 100 })),
  await row("lossy-one-pixel-wide", 2, await webp(1, 19, 3, { quality: 90 })),
  await row("lossy-noise", 2, await webp(48, 48, 3, { quality: 92 }, noise)),
  await row("lossy-alpha", 6, await webp(45, 31, 4, { quality: 80 })),
  await row("lossy-alpha-filtered", 6, await webp(64, 40, 4, { quality: 70, alphaQuality: 40, effort: 6 })),
];
const chunkOf = (code: string, payload: Buffer) => Buffer.concat([Buffer.from(code), u32(payload.length), payload, Buffer.alloc(payload.length & 1)]);
const rawAlpha = (file: Buffer, filtering: number, width: number, height: number) => {
  const alpha = paint(width, height, 1, (x, y) => [(x * 7 + y * 13 + ((x * y) >> 2)) & 255]);
  const predict = (x: number, y: number) => {
    const at = (i: number, j: number) => alpha[j * width + i]!;
    if (filtering === 0 || (x === 0 && y === 0)) return 0;
    if (y === 0) return at(x - 1, y);
    if (x === 0) return at(x, y - 1);
    return filtering === 1 ? at(x - 1, y) : filtering === 2 ? at(x, y - 1) : Math.max(0, Math.min(255, at(x - 1, y) + at(x, y - 1) - at(x - 1, y - 1)));
  };
  const coded = Buffer.from(alpha.map((value, i) => (value - predict(i % width, Math.floor(i / width))) & 255));
  const chunks: Buffer[] = [];
  for (let at = 12; at < file.length; ) {
    const code = file.toString("ascii", at, at + 4);
    const length = file.readUInt32LE(at + 4);
    chunks.push(code === "ALPH" ? chunkOf("ALPH", Buffer.concat([Buffer.from([filtering << 2]), coded])) : chunkOf(code, file.subarray(at + 8, at + 8 + length)));
    at += 8 + length + (length & 1);
  }
  const body = Buffer.concat([Buffer.from("WEBP"), ...chunks]);
  return Buffer.concat([Buffer.from("RIFF"), u32(body.length), body]);
};
const carrier = await webp(21, 14, 4, { quality: 85 });
for (const [filtering, name] of ["none", "horizontal", "vertical", "gradient"].entries()) webpCases.push(await row(`lossy-raw-alpha-${name}`, 6, rawAlpha(carrier, filtering, 21, 14)));
const frames = paint(8, 16, 4, (x, y) => (y < 8 ? [255, 0, 0, 255] : [0, 0, 255, 255]));
const animated = await sharp(frames, { raw: { width: 8, height: 16, channels: 4, pageHeight: 8 } }).webp({ loop: 0, delay: [100, 100] }).toBuffer();
write(join(pixels, "🕸️webp/📥️decode/🧪️tests/🧫️fixtures/🔣️.json"), {
  cases: webpCases,
  refused: [refusal("animated", animated, "Animated WebP is not supported. Export one frame as a still image.", "Animiertes WebP wird nicht unterstützt. Exportiere ein Einzelbild.")],
});

const ingress: [string, string, Buffer][] = [
  ["bmp-rgb24", "image/bmp", bmpFiles[0]![2]],
  ["tiff-orientation-6", "image/tiff", await image(16, 8, 3).withMetadata({ orientation: 6 }).tiff({ compression: "lzw" }).toBuffer()],
  ["webp-lossy-orientation-8", "image/webp", await image(16, 8, 3).withMetadata({ orientation: 8 }).webp({ quality: 90 }).toBuffer()],
  ["webp-lossless-alpha", "image/webp", await webp(12, 9, 4, { lossless: true, exact: true })],
];
const extended = [];
for (const [name, mime, file] of ingress) {
  const { width, height, rgba } = name.startsWith("bmp") ? { ...bmpCases[0]!, rgba: Buffer.from(bmpCases[0]!.rgba, "base64") } : await decoded(file, true);
  extended.push({ name, mime, base64: file.toString("base64"), width, height, rgba: [...rgba], tolerance: 0 });
}
write(join(editor, "🎮️commands/📥️import-png/🧪️tests/extended-formats.json"), { cases: extended });
rmSync(scratch, { recursive: true, force: true });
for (const [name, list] of Object.entries({ bmpCases, tiffCases, webpCases })) console.log(name, list.map((c) => `${c.name}:${c.width}x${c.height}:${c.base64.length}`).join(" "));

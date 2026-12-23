/** 🧫️ Writes `🔣️.json`: files with hand-built ICC profiles and 16-bit samples, with the pixels of `sharp` (libvips, lcms)
 * and `pngjs` as expected values. Run with Bun. */
import { PNG } from "pngjs";
import sharp from "sharp";
import { deflateSync } from "node:zlib";

const be32 = (v: number) => [v >>> 24, (v >>> 16) & 255, (v >>> 8) & 255, v & 255];
const be16 = (v: number) => [(v >>> 8) & 255, v & 255];
const ascii = (s: string) => [...s].map((c) => c.charCodeAt(0));
const s15 = (v: number) => be32(Math.round(v * 65536) | 0);
const xyz = (v: number[]) => [...ascii("XYZ "), 0, 0, 0, 0, ...v.flatMap(s15)];
const gamma = (g: number) => [...ascii("curv"), 0, 0, 0, 0, ...be32(1), ...be16(Math.round(g * 256))];
const table = (g: number, n: number) => [...ascii("curv"), 0, 0, 0, 0, ...be32(n), ...Array.from({ length: n }, (_, i) => be16(Math.round((i / (n - 1)) ** g * 65535))).flat()];
const srgbCurve = [...ascii("para"), 0, 0, 0, 0, 0, 3, 0, 0, ...[2.4, 1 / 1.055, 0.055 / 1.055, 1 / 12.92, 0.04045].flatMap(s15)];
const description = (text: string) => [...ascii("desc"), 0, 0, 0, 0, ...be32(text.length + 1), ...ascii(text), 0, ...new Array(78).fill(0)];
const profile = (space: string, tags: [string, number[]][]) => {
  const all: [string, number[]][] = [["desc", description("semio test")], ["cprt", [...ascii("text"), 0, 0, 0, 0, ...ascii("none"), 0]], ["wtpt", xyz([0.9642, 1, 0.8249])], ...tags];
  let offset = 132 + all.length * 12;
  const table: number[] = [...be32(all.length)], body: number[] = [];
  for (const [name, data] of all) {
    table.push(...ascii(name), ...be32(offset), ...be32(data.length));
    const padded = [...data, ...new Array((4 - (data.length % 4)) % 4).fill(0)];
    body.push(...padded);
    offset += padded.length;
  }
  const header = new Array(128).fill(0);
  header.splice(0, 4, ...be32(128 + table.length + body.length));
  header.splice(8, 4, 2, 0x40, 0, 0);
  header.splice(12, 12, ...ascii("mntr"), ...ascii(space), ...ascii("XYZ "));
  header.splice(36, 4, ...ascii("acsp"));
  header.splice(68, 12, ...[0.9642, 1, 0.8249].flatMap(s15));
  return Uint8Array.from([...header, ...table, ...body]);
};
const rgb = (colorants: number[][], curve: number[]) => profile("RGB ", [["rXYZ", xyz(colorants[0]!)], ["gXYZ", xyz(colorants[1]!)], ["bXYZ", xyz(colorants[2]!)], ["rTRC", curve], ["gTRC", curve], ["bTRC", curve]]);
const p3 = [[0.5151, 0.2412, -0.0011], [0.292, 0.6922, 0.0419], [0.1571, 0.0666, 0.7841]];
const adobe = [[0.6097, 0.3111, 0.0195], [0.2053, 0.6257, 0.0609], [0.1492, 0.0632, 0.7446]];
const srgb = [[0.4361, 0.2225, 0.0139], [0.3851, 0.7169, 0.0971], [0.1431, 0.0606, 0.7142]];
const profiles = {
  p3: rgb(p3, srgbCurve),
  adobe: rgb(adobe, gamma(563 / 256)),
  table: rgb(adobe, table(1.8, 1024)),
  grey18: profile("GRAY", [["kTRC", gamma(1.8)]]),
  srgb: rgb(srgb, srgbCurve),
  lut: profile("RGB ", []),
  cmyk: profile("CMYK", []),
};

const width = 16, height = 8;
const levels = [0, 40, 96, 128, 180, 230, 255, 77];
const colour = Uint8Array.from({ length: width * height * 3 }, (_, i) => {
  const at = Math.floor(i / 3), x = at % width, y = Math.floor(at / width);
  return [levels[x % 8]!, levels[y]!, levels[(x + y) >> 2]!][i % 3]!;
});
const grey = Uint8Array.from({ length: width * height }, (_, i) => (i * 2) % 256);

const crc = (bytes: number[]) => {
  let c = ~0;
  for (const b of bytes) {
    c ^= b;
    for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (0xedb88320 & -(c & 1));
  }
  return ~c >>> 0;
};
const chunk = (type: string, data: number[]) => [...be32(data.length), ...ascii(type), ...data, ...be32(crc([...ascii(type), ...data]))];
const png = (w: number, h: number, depth: number, type: number, raw: Uint8Array, icc?: Uint8Array) => {
  const stride = raw.length / h;
  const filtered = Uint8Array.from({ length: (stride + 1) * h }, (_, i) => (i % (stride + 1) === 0 ? 0 : raw[Math.floor(i / (stride + 1)) * stride + (i % (stride + 1)) - 1]!));
  return Uint8Array.from([137, 80, 78, 71, 13, 10, 26, 10, ...chunk("IHDR", [...be32(w), ...be32(h), depth, type, 0, 0, 0]),
    ...(icc ? chunk("iCCP", [...ascii("p"), 0, 0, ...deflateSync(icc)]) : []), ...chunk("IDAT", [...deflateSync(filtered)]), ...chunk("IEND", [])]);
};
const jpeg = async (icc: Uint8Array) => {
  const plain = [...(await sharp(colour, { raw: { width, height, channels: 3 } }).jpeg({ quality: 100, chromaSubsampling: "4:4:4" }).toBuffer())];
  const half = Math.floor(icc.length / 2);
  const app2 = [icc.slice(0, half), icc.slice(half)].flatMap((part, i) => [255, 226, ...be16(part.length + 16), ...ascii("ICC_PROFILE"), 0, i + 1, 2, ...part]);
  return Uint8Array.from([255, 216, ...app2, ...plain.slice(2)]);
};
const webp = async (icc: Uint8Array) => {
  const plain = [...(await sharp(colour, { raw: { width, height, channels: 3 } }).webp({ lossless: true }).toBuffer())];
  const le = (v: number, n: number) => Array.from({ length: n }, (_, i) => (v >>> (8 * i)) & 255);
  const body = [...ascii("WEBP"), ...ascii("VP8X"), ...le(10, 4), 0x20, 0, 0, 0, ...le(width - 1, 3), ...le(height - 1, 3), ...ascii("ICCP"), ...le(icc.length, 4), ...icc, ...(icc.length & 1 ? [0] : []), ...plain.slice(12)];
  return Uint8Array.from([...ascii("RIFF"), ...le(body.length, 4), ...body]);
};
const tiff = (w: number, h: number, bits: number, photometric: number, samples: number, data: number[], options: { little: boolean; icc?: Uint8Array; deflate?: boolean }) => {
  const { little, icc, deflate } = options;
  const u16 = (v: number) => (little ? be16(v).reverse() : be16(v));
  const u32 = (v: number) => (little ? be32(v).reverse() : be32(v));
  const strip = deflate ? [...deflateSync(Uint8Array.from(data))] : data;
  const extra: number[] = [];
  const entries: [number, number, number, number[]][] = [[256, 3, 1, u16(w)], [257, 3, 1, u16(h)], [258, 3, samples, Array.from({ length: samples }, () => u16(bits)).flat()], [259, 3, 1, u16(deflate ? 8 : 1)], [262, 3, 1, u16(photometric)], [273, 4, 1, []], [277, 3, 1, u16(samples)], [278, 3, 1, u16(h)], [279, 4, 1, u32(strip.length)], [317, 3, 1, u16(deflate ? 2 : 1)]];
  if (samples === 2 || samples === 4) entries.push([338, 3, 1, u16(2)]);
  if (icc) entries.push([34675, 7, icc.length, [...icc]]);
  const start = 8 + 2 + entries.length * 12 + 4;
  const directory = [...u16(entries.length)];
  const stripAt = () => start + extra.length;
  let patch = 0;
  for (const [tag, type, count, value] of entries) {
    directory.push(...u16(tag), ...u16(type), ...u32(count));
    if (tag === 273) { patch = directory.length; directory.push(0, 0, 0, 0); }
    else if (value.length <= 4) directory.push(...value, ...new Array(4 - value.length).fill(0));
    else { directory.push(...u32(start + extra.length)); extra.push(...value); if (extra.length & 1) extra.push(0); }
  }
  directory.splice(patch, 4, ...u32(stripAt()));
  return Uint8Array.from([...ascii(little ? "II" : "MM"), ...u16(42), ...u32(8), ...directory, ...u32(0), ...extra, ...strip]);
};

const raw = async (file: Uint8Array) => [...(await sharp(file).ensureAlpha().toColourspace("srgb").raw().toBuffer())];
const base64 = (bytes: Uint8Array) => Buffer.from(bytes).toString("base64");
const colourRows = (w: number) => Uint8Array.from(colour.subarray(0, w * height * 3));
const converted: { name: string; file: Uint8Array; tolerance: number }[] = [
  { name: "png-p3", file: png(width, height, 8, 2, colourRows(width), profiles.p3), tolerance: 2 },
  { name: "png-table", file: png(width, height, 8, 2, colourRows(width), profiles.table), tolerance: 2 },
  { name: "png-grey18", file: png(width, height, 8, 0, grey, profiles.grey18), tolerance: 2 },
  { name: "jpeg-adobe", file: await jpeg(profiles.adobe), tolerance: 4 },
  { name: "tiff-adobe", file: tiff(width, height, 8, 2, 3, [...colour], { little: true, icc: profiles.adobe }), tolerance: 2 },
  { name: "webp-p3", file: await webp(profiles.p3), tolerance: 2 },
];
const cases = [];
for (const { name, file, tolerance } of converted) {
  const decoded = await sharp(file).keepIccProfile().ensureAlpha().raw().toBuffer();
  cases.push({ name, file: base64(file), decoded: [...decoded], rgba: await raw(file), tolerance });
}
const unchanged = [{ name: "png-srgb", file: base64(png(width, height, 8, 2, colourRows(width), profiles.srgb)) }, { name: "png-plain", file: base64(png(width, height, 8, 2, colourRows(width))) }];
const damaged = Uint8Array.from(profiles.p3);
damaged.set([0, 0, 0, 0], 36);
const refused = [
  { name: "lut", file: base64(png(width, height, 8, 2, colourRows(width), profiles.lut)), code: "raster.import.profile-unsupported" },
  { name: "cmyk", file: base64(png(width, height, 8, 2, colourRows(width), profiles.cmyk)), code: "raster.import.profile-unsupported" },
  { name: "grey-profile-on-colour", file: base64(png(width, height, 8, 2, colourRows(width), profiles.grey18)), code: "raster.import.profile-unsupported" },
  { name: "damaged", file: base64(png(width, height, 8, 2, colourRows(width), damaged)), code: "raster.import.profile-damaged" },
];

const boundaries = [0, 1, 127, 128, 129, 255, 256, 257, 384, 385, 386, 511, 32767, 32768, 32896, 65278, 65406, 65407, 65534, 65535];
const sample = (i: number) => boundaries[i % boundaries.length]!;
const deepWidth = 10, deepHeight = 4;
const words = (channels: number) => Array.from({ length: deepWidth * deepHeight * channels }, (_, i) => sample(i * 3 + Math.floor(i / 7)));
const pngjs = (file: Uint8Array) => [...PNG.sync.read(Buffer.from(file)).data];
const deep = [];
for (const [name, type, channels] of [["png-grey16", 0, 1], ["png-grey-alpha16", 4, 2], ["png-rgb16", 2, 3], ["png-rgba16", 6, 4]] as const) {
  const file = png(deepWidth, deepHeight, 16, type, Uint8Array.from(words(channels).flatMap(be16)));
  deep.push({ name, file: base64(file), rgba: pngjs(file) });
}
for (const [name, photometric, channels, little, deflate] of [["tiff-rgb16-le", 2, 3, true, false], ["tiff-rgba16-be", 2, 4, false, false], ["tiff-grey16-be-predictor", 1, 1, false, true], ["tiff-white16-le-predictor", 0, 1, true, true]] as const) {
  const values = words(channels);
  const stored = deflate ? values.map((v, i) => (Math.floor(i / channels) % deepWidth === 0 ? v : (v - values[i - channels]!) & 65535)) : values;
  const file = tiff(deepWidth, deepHeight, 16, photometric, channels, stored.flatMap((v) => (little ? be16(v).reverse() : be16(v))), { little, deflate });
  const colors = channels < 3 ? 1 : 3;
  const expected = Uint8Array.from({ length: deepWidth * deepHeight * (colors === 1 ? 1 : channels) }, () => 0);
  const reference = png(deepWidth, deepHeight, 16, colors === 1 ? 0 : channels === 3 ? 2 : 6, Uint8Array.from(values.map((v) => (photometric === 0 ? 65535 - v : v)).flatMap(be16)));
  const read = await sharp(file).raw({ depth: "ushort" }).toColourspace(colors === 1 ? "grey16" : "rgb16").toBuffer();
  const libtiff = new Uint16Array(read.buffer, read.byteOffset, expected.length);
  const stride = libtiff.length / (deepWidth * deepHeight);
  values.forEach((v, i) => {
    const want = photometric === 0 ? 65535 - v : v;
    if (libtiff[Math.floor(i / channels) * stride + (i % channels)] !== want) throw new Error(`${name}: libtiff reads other samples at ${i}`);
  });
  deep.push({ name, file: base64(file), rgba: pngjs(reference) });
}
await Bun.write(new URL("./🔣️.json", import.meta.url), JSON.stringify({ width, height, converted: cases, unchanged, refused, deepWidth, deepHeight, deep }) + "\n");

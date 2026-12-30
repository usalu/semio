// Writes the KTX2 and Zstandard fixtures of the gltf ktx2 decoder.
// Usage: node ktx2-fixtures.mjs <folder holding basis_encoder.js and basis_encoder.wasm of BinomialLLC/basis_universal>
// Expected pixels come from the basis transcoder shipped with three.js; Zstandard streams from the libzstd of node.
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { constants, zstdCompressSync } from "node:zlib";

const root = resolve(import.meta.dirname, "../../../../../../..");
const fixtures = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🧱️ktx2/🧪️tests/🧫️fixtures");

async function load(folder, name) {
  const module = { exports: {} };
  const source = readFileSync(join(folder, `${name}.js`), "utf8");
  new Function("module", "exports", "require", "__filename", "__dirname", "process", source)(module, module.exports, createRequire(join(folder, "x.cjs")), join(folder, `${name}.js`), folder, process);
  return module.exports({ wasmBinary: readFileSync(join(folder, `${name}.wasm`)) });
}

const encoder = await load(resolve(process.argv[2]), "basis_encoder");
const oracle = await load(join(root, "node_modules/three/examples/jsm/libs/basis"), "basis_transcoder");
encoder.initializeBasis();
oracle.initializeBasis();

let seed = 7;
const random = () => (seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) >>> 16;

const pictures = {
  smooth: (x, y, w, h) => [(x * 255) / Math.max(w - 1, 1), (y * 255) / Math.max(h - 1, 1), 128, 255],
  flat: () => [200, 40, 90, 255],
  clear: (x, y) => [x * 17, y * 23, 255 - x * 9, (x + y) * 11],
  gray: (x, y) => [x * 13 + y * 7, x * 13 + y * 7, x * 13 + y * 7, 255],
  grayClear: (x, y) => [x * 13 + y * 7, x * 13 + y * 7, x * 13 + y * 7, 255 - y * 12],
  redGreen: (x, y) => [x * 16, 255 - y * 16, 0, 255],
  noise: () => [random() & 255, random() & 255, random() & 255, 255],
  mixed: (x, y) => {
    const block = ((x >> 2) + (y >> 2) * 5) % 8;
    const inner = [x & 3, y & 3];
    if (block === 0) return [90, 120, 150, 255];
    if (block === 1) return inner[0] < 2 ? [250, 10, 10, 255] : [10, 10, 250, 255];
    if (block === 2) return inner[1] < 2 ? [20, 240, 30, 255] : inner[0] < 2 ? [240, 230, 20, 255] : [200, 20, 220, 255];
    if (block === 3) return [inner[0] * 80, inner[1] * 80, 255 - inner[0] * 80, 255];
    if (block === 4) return [random() & 255, random() & 255, random() & 255, 255];
    if (block === 5) return [128 + inner[0], 128 + inner[0], 128 + inner[0], 255];
    if (block === 6) return inner[0] + inner[1] < 3 ? [0, 0, 0, 255] : [255, 255, 255, 255];
    return [(x * 3) & 255, (y * 5) & 255, ((x + y) * 2) & 255, 255];
  },
  mixedClear: (x, y) => {
    const [r, g, b] = pictures.mixed(x, y);
    const block = ((x >> 2) + (y >> 2) * 3) % 5;
    return [r, g, b, [255, 0, (x & 3) * 80, random() & 255, (y & 3) * 80 + 10][block]];
  },
  tiles: (x, y) => [((x >> 3) % 3) * 100, ((y >> 3) % 2) * 200, (((x >> 3) + (y >> 3)) % 4) * 60, 255],
};

function encode({ picture, width, height, uastc = false, mips = false, srgb = true, swizzle, quality = 128, flags = 2 }) {
  const rgba = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) rgba.set(pictures[picture](x, y, width, height).map((v) => Math.max(0, Math.min(255, Math.round(v)))), (y * width + x) * 4);
  const basis = new encoder.BasisEncoder();
  const out = new Uint8Array(4 << 20);
  basis.setCreateKTX2File(true);
  basis.setKTX2UASTCSupercompression(false);
  basis.setKTX2AndBasisSRGBTransferFunc(srgb);
  basis.setSliceSourceImage(0, rgba, width, height, 0);
  basis.setFormatMode(uastc ? 1 : 0);
  basis.setPerceptual(srgb);
  basis.setMipSRGB(srgb);
  basis.setMipGen(mips);
  basis.setCheckForAlpha(true);
  if (swizzle) basis.setSwizzle(...swizzle);
  basis.setQualityLevel(quality);
  basis.setPackUASTCFlags(flags);
  const length = basis.encode(out);
  basis.delete();
  if (!length) throw new Error(`encoding ${picture} ${width}x${height} failed`);
  return out.slice(0, length);
}

const fnv = (bytes) => {
  let hash = 0xcbf29ce484222325n;
  for (const byte of bytes) hash = ((hash ^ BigInt(byte)) * 0x100000001b3n) & 0xffffffffffffffffn;
  return hash.toString(16).padStart(16, "0");
};

function transcoded(ktx2) {
  const file = new oracle.KTX2File(ktx2);
  if (!file.isValid() || !file.startTranscoding()) throw new Error("the oracle refuses the file");
  const levels = [];
  for (let level = 0; level < file.getLevels(); level++) {
    const { origWidth: width, origHeight: height } = file.getImageLevelInfo(level, 0, 0);
    const pixels = new Uint8Array(file.getImageTranscodedSizeInBytes(level, 0, 0, 13));
    if (!file.transcodeImage(pixels, level, 0, 0, 13, 0, -1, -1)) throw new Error("the oracle cannot transcode");
    levels.push({ width, height, pixels });
  }
  file.close();
  file.delete();
  return levels;
}

function supercompressed(ktx2) {
  const view = new DataView(ktx2.buffer, ktx2.byteOffset, ktx2.byteLength);
  const count = view.getUint32(40, true);
  const levels = Array.from({ length: count }, (_, i) => ({ at: Number(view.getBigUint64(80 + i * 24, true)), length: Number(view.getBigUint64(88 + i * 24, true)) }));
  const first = Math.min(...levels.map((level) => level.at));
  const packed = levels.map((level) => zstdCompressSync(ktx2.slice(level.at, level.at + level.length), { params: { [constants.ZSTD_c_compressionLevel]: 19, [constants.ZSTD_c_checksumFlag]: 1 } }));
  const out = new Uint8Array(first + packed.reduce((sum, bytes) => sum + bytes.length, 0));
  out.set(ktx2.slice(0, first));
  const target = new DataView(out.buffer);
  target.setUint32(44, 2, true);
  let at = first;
  for (let i = count - 1; i >= 0; i--) {
    out.set(packed[i], at);
    target.setBigUint64(80 + i * 24, BigInt(at), true);
    target.setBigUint64(88 + i * 24, BigInt(packed[i].length), true);
    target.setBigUint64(96 + i * 24, BigInt(levels[i].length), true);
    at += packed[i].length;
  }
  return out;
}

const cases = [
  { name: "etc1s-color", picture: "smooth", width: 16, height: 16, mips: true },
  { name: "etc1s-uneven-alpha", picture: "clear", width: 13, height: 11, mips: true },
  { name: "etc1s-gray", picture: "gray", width: 8, height: 8, srgb: false },
  { name: "etc1s-red-green", picture: "redGreen", width: 16, height: 16, srgb: false, swizzle: [0, 0, 0, 1], redGreen: true },
  { name: "etc1s-blocks", picture: "mixed", width: 96, height: 64, quality: 200 },
  { name: "etc1s-tiles", picture: "tiles", width: 256, height: 128, mips: true, quality: 64 },
  { name: "etc1s-noise", picture: "noise", width: 40, height: 36, quality: 255 },
  { name: "etc1s-one-texel", picture: "flat", width: 1, height: 1 },
  { name: "uastc-color", picture: "smooth", width: 16, height: 16, uastc: true, mips: true },
  { name: "uastc-blocks", picture: "mixed", width: 96, height: 64, uastc: true, flags: 3 },
  { name: "uastc-blocks-alpha", picture: "mixedClear", width: 96, height: 64, uastc: true, flags: 3 },
  { name: "uastc-uneven-alpha", picture: "clear", width: 13, height: 11, uastc: true, mips: true },
  { name: "uastc-gray", picture: "gray", width: 16, height: 16, uastc: true, srgb: false, flags: 3 },
  { name: "uastc-gray-alpha", picture: "grayClear", width: 24, height: 24, uastc: true, srgb: false, flags: 3 },
  { name: "uastc-red-green", picture: "redGreen", width: 16, height: 16, uastc: true, srgb: false, swizzle: [0, 0, 0, 1], redGreen: true },
  { name: "uastc-flat", picture: "flat", width: 8, height: 8, uastc: true },
  { name: "uastc-zstd", picture: "mixedClear", width: 64, height: 64, uastc: true, mips: true, zstd: true },
  { name: "uastc-zstd-repetitive", picture: "tiles", width: 256, height: 256, uastc: true, zstd: true },
];

// Marks the two channels as red and green (RRR+GGG, or RRRG for UASTC) in the data format descriptor; the encoder
// build writes them as RGB+AAA, which holds the same texels.
function markedRedGreen(ktx2, uastc) {
  const at = new DataView(ktx2.buffer, ktx2.byteOffset).getUint32(48, true) + 31;
  if (uastc) ktx2[at] = 5;
  else [ktx2[at], ktx2[at + 16]] = [3, 4];
  return ktx2;
}

const textures = cases.map((entry) => {
  let ktx2 = encode(entry);
  if (entry.zstd) ktx2 = supercompressed(ktx2);
  if (entry.redGreen) ktx2 = markedRedGreen(ktx2, entry.uastc);
  const levels = transcoded(ktx2).map(({ width, height, pixels }) => {
    if (entry.redGreen) for (let at = 0; at < pixels.length; at += 4) pixels.set([pixels[at], pixels[at + 3], 0, 255], at);
    return { width, height, fnv: fnv(pixels), ...(pixels.length <= 1024 ? { rgba: Buffer.from(pixels).toString("base64") } : {}) };
  });
  return { name: entry.name, ktx2: Buffer.from(ktx2).toString("base64"), levels };
});

const word = ["semio", "glTF", "texture", "KTX2", " ", ".", "zstandard", "block"];
const text = (length) => {
  let out = "";
  while (out.length < length) out += word[random() % word.length];
  return Buffer.from(out.slice(0, length));
};
const plains = {
  empty: Buffer.alloc(0),
  short: Buffer.from("abc"),
  run: Buffer.alloc(5000, 7),
  text: text(3000),
  "two-blocks": text(150000),
  noise: Buffer.from(Array.from({ length: 2000 }, () => random() & 255)),
  skewed: Buffer.from(Array.from({ length: 6000 }, () => [0, 0, 0, 0, 1, 1, 2, 3, 200][random() % 9])),
  wide: Buffer.from(Array.from({ length: 4000 }, () => Math.min(random() & 255, random() & 255, random() & 255))),
};
const zstd = [];
for (const [name, plain] of Object.entries(plains)) {
  for (const level of [1, 19]) {
    const packed = zstdCompressSync(plain, { params: { [constants.ZSTD_c_compressionLevel]: level, [constants.ZSTD_c_checksumFlag]: level === 19 ? 1 : 0 } });
    zstd.push({ name: `${name}-${level}`, compressed: packed.toString("base64"), length: plain.length, fnv: fnv(plain) });
  }
}

writeFileSync(join(fixtures, "ktx2.json"), `${JSON.stringify({ textures })}\n`);
writeFileSync(join(fixtures, "zstd.json"), `${JSON.stringify({ streams: zstd })}\n`);
for (const texture of textures) console.log(texture.name, Buffer.from(texture.ktx2, "base64").length, texture.levels.length);

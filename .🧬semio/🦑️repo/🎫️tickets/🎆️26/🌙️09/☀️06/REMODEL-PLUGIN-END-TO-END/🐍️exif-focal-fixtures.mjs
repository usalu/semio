/** 🧫️ Writes the focal-ratio fixture: hand-built TIFF blocks in the styles of camera vendors, plus one PNG written by
 * libvips. Run with Bun: `bun 🐍️exif-focal-fixtures.mjs <fixture.json>`. */
import { writeFileSync } from "node:fs";
import sharp from "sharp";

const [ASCII, SHORT, LONG, RATIONAL] = [2, 3, 4, 5];
const SIZE = { [ASCII]: 1, [SHORT]: 2, [LONG]: 4, [RATIONAL]: 8 };
const FRAME_DIAGONAL_MM = Math.hypot(36, 24);

/** 🧱️ A TIFF block: header, IFD0, the Exif IFD behind it, then the values that do not fit an entry. */
function tiff(little, image, exif) {
  const first = 8;
  const second = first + 2 + 12 * (image.length + 1) + 4;
  const data = second + 2 + 12 * exif.length + 4;
  const tail = [];
  const u16 = (value) => (little ? [value & 255, (value >> 8) & 255] : [(value >> 8) & 255, value & 255]);
  const u32 = (value) => (little ? [...u16(value & 65535), ...u16(value >>> 16)] : [...u16(value >>> 16), ...u16(value & 65535)]);
  const entry = ([tag, type, value]) => {
    const bytes = type === ASCII ? [...Buffer.from(`${value}\0`)] : type === SHORT ? u16(value) : type === LONG ? u32(value) : [...u32(value[0]), ...u32(value[1])];
    const count = type === ASCII ? bytes.length : bytes.length / SIZE[type];
    if (bytes.length <= 4) return [...u16(tag), ...u16(type), ...u32(count), ...bytes, ...Array(4 - bytes.length).fill(0)];
    const offset = data + tail.length;
    tail.push(...bytes, ...(bytes.length % 2 ? [0] : []));
    return [...u16(tag), ...u16(type), ...u32(count), ...u32(offset)];
  };
  const directory = (entries) => [...u16(entries.length), ...entries.sort((a, b) => a[0] - b[0]).flatMap(entry), ...u32(0)];
  const head = [...Buffer.from(little ? "II" : "MM"), ...u16(42), ...u32(first)];
  return Buffer.from([...head, ...directory([...image, [0x8769, LONG, second]]), ...directory([...exif]), ...tail]);
}

const make = (value) => [0x010f, ASCII, value];
const model = (value) => [0x0110, ASCII, value];
const orientation = (value) => [0x0112, SHORT, value];
const focal = (numerator, denominator = 1) => [0x920a, RATIONAL, [numerator, denominator]];
const equivalent = (value) => [0xa405, SHORT, value];
const zoom = (numerator, denominator = 1) => [0xa404, RATIONAL, [numerator, denominator]];
const pixels = (width, height) => [[0xa002, LONG, width], [0xa003, LONG, height]];
const plane = (unit, x, per = 1) => [[0xa20e, RATIONAL, [x, per]], [0xa20f, RATIONAL, [x, per]], [0xa210, SHORT, unit]];

const byEquivalent = (millimetres, [width, height]) => ((millimetres / FRAME_DIAGONAL_MM) * Math.hypot(width, height)) / Math.max(width, height);
const bySensor = (millimetres, sensorWidthMm, factor = 1) => (millimetres / sensorWidthMm) * factor;

const cases = [];
function vendor(name, { little, image = [], exif, source, stored = source, ratio = null, turn = 1 }) {
  cases.push({ name, tiff: tiff(little, image, exif).toString("hex"), source, stored, orientation: turn, ratio });
}

vendor("apple-main-26mm-big-endian", { little: false, image: [make("Apple"), model("iPhone 14"), orientation(1)], exif: [focal(57, 10), equivalent(26), ...pixels(4032, 3024)], source: [4032, 3024], ratio: byEquivalent(26, [4032, 3024]) });
vendor("google-main-24mm-little-endian", { little: true, image: [make("Google"), model("Pixel 8")], exif: [focal(69, 10), equivalent(24), ...pixels(4080, 3072)], source: [4080, 3072], ratio: byEquivalent(24, [4080, 3072]) });
vendor("samsung-ultra-wide-13mm", { little: true, image: [make("samsung"), model("SM-S911B")], exif: [focal(22, 10), equivalent(13), ...pixels(4000, 3000)], source: [4000, 3000], ratio: byEquivalent(13, [4000, 3000]) });
vendor("apple-telephoto-120mm", { little: false, image: [make("Apple")], exif: [focal(1575, 100), equivalent(120), ...pixels(4032, 3024)], source: [4032, 3024], ratio: byEquivalent(120, [4032, 3024]) });
vendor("phone-wide-frame-16-by-9", { little: true, image: [make("Acme")], exif: [equivalent(26)], source: [3840, 2160], ratio: byEquivalent(26, [3840, 2160]) });
vendor("apple-portrait-orientation-6", { little: false, image: [make("Apple"), orientation(6)], exif: [equivalent(26), ...pixels(4032, 3024)], source: [4032, 3024], stored: [3024, 4032], turn: 6, ratio: byEquivalent(26, [3024, 4032]) });
vendor("phone-resized-35mm", { little: true, image: [make("Acme")], exif: [equivalent(26), ...pixels(4032, 3024)], source: [1600, 1200], ratio: byEquivalent(26, [1600, 1200]) });
vendor("canon-system-camera-inch", { little: true, image: [make("Canon"), model("Canon EOS 80D")], exif: [focal(18), ...plane(2, 6000 * 254, 223), ...pixels(6000, 4000)], source: [6000, 4000], ratio: bySensor(18, 22.3) });
vendor("nikon-system-camera-centimetre-big-endian", { little: false, image: [make("NIKON CORPORATION"), model("NIKON D7500")], exif: [focal(35), ...plane(3, 556800, 235), ...pixels(5568, 3712)], source: [5568, 3712], ratio: bySensor(35, 23.5) });
vendor("system-camera-resized-keeps-capture-size", { little: true, image: [make("Canon")], exif: [focal(18), ...plane(2, 6000 * 254, 223), ...pixels(6000, 4000)], source: [1600, 1066], ratio: bySensor(18, 22.3) });
vendor("system-camera-portrait", { little: true, image: [make("Canon"), orientation(8)], exif: [focal(50), ...plane(2, 6000 * 254, 223), ...pixels(6000, 4000)], source: [1600, 1066], stored: [1066, 1600], turn: 8, ratio: bySensor(50, 22.3) });
vendor("compact-digital-zoom", { little: true, image: [make("Acme")], exif: [focal(45, 10), zoom(2), ...plane(3, 4000000, 617), ...pixels(4000, 3000)], source: [4000, 3000], ratio: bySensor(4.5, 6.17, 2) });
vendor("digital-zoom-unused", { little: true, image: [make("Acme")], exif: [focal(45, 10), zoom(0), ...plane(3, 4000000, 617), ...pixels(4000, 3000)], source: [4000, 3000], ratio: bySensor(4.5, 6.17) });
vendor("equivalent-already-holds-the-zoom", { little: true, image: [make("Acme")], exif: [equivalent(52), zoom(2), ...pixels(4000, 3000)], source: [4000, 3000], ratio: byEquivalent(52, [4000, 3000]) });
vendor("absurd-equivalent-falls-back-to-the-sensor", { little: true, image: [make("Acme")], exif: [equivalent(60000), focal(18), ...plane(2, 6000 * 254, 223), ...pixels(6000, 4000)], source: [6000, 4000], ratio: bySensor(18, 22.3) });
vendor("missing-focal-tags", { little: true, image: [make("Acme"), model("Scanner")], exif: [...pixels(4000, 3000)], source: [4000, 3000] });
vendor("millimetres-without-a-sensor-size", { little: false, image: [make("Acme")], exif: [focal(4)], source: [4000, 3000] });
vendor("equivalent-zero", { little: true, exif: [equivalent(0)], source: [4000, 3000] });
vendor("equivalent-below-the-plausible-ratio", { little: true, exif: [equivalent(5)], source: [4000, 3000] });
vendor("equivalent-above-the-plausible-ratio", { little: false, exif: [equivalent(1200)], source: [4000, 3000] });
vendor("zero-denominators", { little: true, exif: [focal(18, 0), ...plane(2, 1, 0)], source: [4000, 3000] });

const whole = tiff(false, [make("Apple")], [focal(57, 10), equivalent(26)]);
const hostile = (name, bytes) => cases.push({ name, tiff: Buffer.from(bytes).toString("hex"), source: [4032, 3024], stored: [4032, 3024], orientation: 1, ratio: null });
hostile("truncated-before-the-values", whole.subarray(0, 24));
hostile("first-directory-out-of-range", [0x49, 0x49, 42, 0, 255, 255, 255, 255]);
hostile("exif-directory-points-at-itself", [0x49, 0x49, 42, 0, 8, 0, 0, 0, 1, 0, 0x69, 0x87, 4, 0, 1, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0]);
hostile("value-offset-out-of-range", [0x49, 0x49, 42, 0, 8, 0, 0, 0, 1, 0, 0x69, 0x87, 4, 0, 1, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0x0a, 0x92, 5, 0, 1, 0, 0, 0, 0xfc, 255, 255, 255]);
hostile("endless-entry-count", [0x4d, 0x4d, 0, 42, 0, 0, 0, 8, 255, 255, 0x01, 0x0f, 0, 2, 255, 255, 255, 255, 255, 255, 255, 255]);
hostile("no-byte-order", [1, 2, 3, 4, 5, 6, 7, 8]);

const png = await sharp({ create: { width: 64, height: 48, channels: 3, background: "#808080" } })
  .withExif({ IFD0: { Make: "Acme" }, IFD2: { FocalLengthIn35mmFilm: "26" } })
  .png()
  .toBuffer();

writeFileSync(process.argv[2], `${JSON.stringify({ frameDiagonalMm: FRAME_DIAGONAL_MM, plausibleRatio: [0.3, 12], cases, libvipsPng: { hex: png.toString("hex"), size: [64, 48], equivalentMm: 26, ratio: byEquivalent(26, [64, 48]) } }, null, 1)}\n`);
console.log(`${cases.length} cases, PNG ${png.length} bytes, eXIf ${png.includes("eXIf")}`);

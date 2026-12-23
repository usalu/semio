// 📷️ Generates the photo-import fixtures with sharp (libvips + libjpeg), the third-party encoder and oracle.
// Usage (repo root): node <this file>
import sharp from "sharp";
import { writeFileSync } from "node:fs";

const out = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🖼️images/🧪️tests/🧫️fixtures/📷️photos";
const hex = (buffer) => buffer.toString("hex");
const jpgFixtures = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🚪️io/🧪️tests/🧫️fixtures/📈️progressive";

const scene = (width, height, channels) => {
  const data = Buffer.alloc(width * height * channels);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      const inside = (x - width * 0.35) ** 2 + (y - height * 0.4) ** 2 < (height * 0.25) ** 2;
      const value = [Math.round((255 * x) / (width - 1)), Math.round((255 * y) / (height - 1)), inside ? 230 : 40];
      for (let c = 0; c < channels; c++) data[(y * width + x) * channels + c] = channels === 1 ? (inside ? 230 : value[0] >> 1) : value[c];
    }
  return sharp(data, { raw: { width, height, channels } });
};

const rgb = async (bytes, orient = false) => {
  let image = sharp(bytes);
  if (orient) image = image.autoOrient();
  const { data, info } = await image.toColourspace("srgb").removeAlpha().raw().toBuffer({ resolveWithObject: true });
  return { width: info.width, height: info.height, rgb: hex(data) };
};

const progressive = [];
for (const [name, channels, chromaSubsampling, width, height] of [["color-420", 3, "4:2:0", 45, 35], ["color-444", 3, "4:4:4", 40, 24], ["gray", 1, "4:4:4", 33, 27]]) {
  const encode = async (isProgressive) => {
    let image = scene(width, height, channels);
    if (channels === 1) image = image.toColourspace("b-w");
    return image.jpeg({ quality: 90, progressive: isProgressive, chromaSubsampling, mozjpeg: false, optimiseScans: false, trellisQuantisation: false, overshootDeringing: false, quantisationTable: 0 }).toBuffer();
  };
  const baseline = await encode(false);
  const scans = await encode(true);
  progressive.push({ name, baseline: hex(baseline), progressive: hex(scans), oracle: await rgb(scans) });
}
writeFileSync(`${jpgFixtures}/🔣️.json`, `${JSON.stringify({ cases: progressive }, null, 1)}\n`);

const blocks = () => {
  const width = 24, height = 16;
  const data = Buffer.alloc(width * height * 3);
  const shades = [[250, 10, 10], [10, 250, 10], [10, 10, 250], [250, 250, 10], [10, 250, 250], [128, 128, 128]];
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) data.set(shades[Math.floor(y / 8) * 3 + Math.floor(x / 8)], (y * width + x) * 3);
  return sharp(data, { raw: { width, height, channels: 3 } });
};
const orientations = [];
for (let orientation = 1; orientation <= 8; orientation++) {
  const bytes = await blocks().jpeg({ quality: 100, chromaSubsampling: "4:4:4" }).withMetadata({ orientation }).toBuffer();
  orientations.push({ orientation, jpeg: hex(bytes), upright: await rgb(bytes, true) });
}
writeFileSync(`${out}/🔣️orientation.json`, `${JSON.stringify({ cases: orientations }, null, 1)}\n`);

const exif = [];
for (const entry of [
  { name: "phone", make: "Acme", model: "Phone 7", focalLength: [57, 10], focalLength35mm: 26, orientation: 6 },
  { name: "sensor-resolution", make: "Acme", model: "Compact", focalLength: [8, 1], focalPlane: { x: [160000, 1000], unit: 3 }, orientation: 1 },
  { name: "millimetres-only", make: "Acme", model: "Unknown", focalLength: [4, 1], orientation: 3 },
  { name: "no-focal", make: "Acme", model: "Scanner", orientation: 1 },
]) {
  const sub = {};
  if (entry.focalLength) sub.FocalLength = entry.focalLength.join("/");
  if (entry.focalLength35mm) sub.FocalLengthIn35mmFilm = String(entry.focalLength35mm);
  if (entry.focalPlane) Object.assign(sub, { FocalPlaneXResolution: entry.focalPlane.x.join("/"), FocalPlaneResolutionUnit: String(entry.focalPlane.unit), PixelXDimension: "64", PixelYDimension: "48" });
  const bytes = await scene(64, 48, 3).jpeg({ quality: 80 }).withExif({ IFD0: { Make: entry.make, Model: entry.model }, IFD2: sub }).withMetadata({ orientation: entry.orientation }).toBuffer();
  const diagonal = Math.hypot(64, 48);
  const focalPixels = entry.focalLength35mm
    ? (entry.focalLength35mm / Math.hypot(36, 24)) * diagonal
    : entry.focalPlane
      ? ((entry.focalLength[0] / entry.focalLength[1]) * entry.focalPlane.x[0]) / entry.focalPlane.x[1] / 10
      : null;
  exif.push({ ...entry, width: 64, height: 48, focalPixels, jpeg: hex(bytes) });
}
exif.push({ name: "no-exif", width: 64, height: 48, orientation: 1, focalPixels: null, jpeg: hex(await scene(64, 48, 3).jpeg().toBuffer()) });
writeFileSync(`${out}/🔣️exif.json`, `${JSON.stringify({ cases: exif }, null, 1)}\n`);

const source = await scene(160, 120, 3).png().toBuffer();
const shrunk = await sharp(source).resize(52, 39, { kernel: "cubic" }).removeAlpha().raw().toBuffer();
writeFileSync(`${out}/🔣️downscale.json`, `${JSON.stringify({ png: hex(source), width: 52, height: 39, rgb: hex(shrunk) }, null, 1)}\n`);

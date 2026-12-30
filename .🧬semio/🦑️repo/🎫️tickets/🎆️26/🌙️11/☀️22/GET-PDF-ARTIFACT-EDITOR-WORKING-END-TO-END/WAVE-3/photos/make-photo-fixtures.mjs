// 🖼️ Writes the photo passthrough fixture with sharp (libvips): bun make-photo-fixtures.mjs <fixture file>
import { writeFileSync } from "node:fs";
import sharp from "sharp";

const pixels = Buffer.from(Array.from({ length: 16 * 8 * 3 }, (_, at) => (at * 37) % 251));
const base = () => sharp(pixels, { raw: { width: 16, height: 8, channels: 3 } });
const jpeg = async (name, image, components, orientation = 1, progressive = false) => {
  const bytes = await image.jpeg({ progressive, quality: 90 }).toBuffer();
  const read = await sharp(bytes).metadata();
  const turned = orientation > 4;
  return {
    name, width: 16, height: 8, components, orientation, progressive, adobe: bytes.includes(Buffer.from("Adobe")),
    colorSpace: components === 1 ? "DeviceGray" : components === 3 ? "DeviceRgb" : "DeviceCmyk",
    decode: components === 4 && bytes.includes(Buffer.from("Adobe")) ? [1, 0, 1, 0, 1, 0, 1, 0] : [],
    bounds: turned ? [40, 40, 40, 80] : [20, 60, 80, 40],
    reader: { channels: read.channels, progressive: read.isProgressive, orientation: read.orientation ?? 1 },
    bytes: bytes.toString("base64"),
  };
};

const cases = [
  await jpeg("baseline", base(), 3),
  await jpeg("progressive", base(), 3, 1, true),
  await jpeg("gray", base().toColourspace("b-w"), 1),
  await jpeg("cmyk", base().toColourspace("cmyk"), 4),
  await jpeg("cmyk progressive", base().toColourspace("cmyk"), 4, 1, true),
];
for (let orientation = 1; orientation <= 8; orientation++) cases.push(await jpeg(`exif orientation ${orientation}`, base().withMetadata({ orientation }), 3, orientation));

writeFileSync(process.argv[2], `${JSON.stringify({ schema: "semio.pdf.photo-passthrough/v1", page: [200, 300], box: [20, 40, 80, 80], partBytes: 32768, paddedBytes: 200000, cases }, null, 1)}\n`);

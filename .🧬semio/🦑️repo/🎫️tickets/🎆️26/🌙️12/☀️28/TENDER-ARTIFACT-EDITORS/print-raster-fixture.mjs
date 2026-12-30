import sharp from "sharp";
import { writeFileSync } from "node:fs";

const width = 32, height = 16;
const data = Buffer.alloc(width * height * 4);
for (let y = 0; y < height; y++) {
  for (let x = 0; x < width; x++) {
    const color = x < width / 2 ? (y < height / 2 ? [200, 20, 40, 255] : [5, 65, 200, 255])
      : y < height / 2 ? [30, 200, 50, 0] : [20, 110, 150, 128];
    data.set(color, (y * width + x) * 4);
  }
}
const source = () => sharp(data, { raw: { width, height, channels: 4 } });
const oriented = [];
for (const orientation of [2, 5, 6, 7, 8]) {
  const encoded = await source().flatten({ background: "white" }).withMetadata({ orientation }).jpeg({ quality: 100 }).toBuffer();
  oriented.push({ name: `Oriented-${orientation}.JPG`, mime: "image/jpeg",
    width: orientation >= 5 ? height : width, height: orientation >= 5 ? width : height, bytes: encoded.toString("base64") });
}
const pngOrientation = await source().withMetadata({ orientation: 8 }).png().toBuffer();
const png = await source().png().toBuffer();
const gif = await source().gif().toBuffer();
const cases = [
  ...oriented,
  { name: "Oriented.png", mime: "image/png", width: height, height: width, bytes: pngOrientation.toString("base64") },
  { name: "Transparent.png", mime: "image/png", width, height, bytes: png.toString("base64") },
  { name: "Transparent.gif", mime: "image/gif", width, height, bytes: gif.toString("base64") },
];
writeFileSync("✏️s/🔌️plugins/📑️tender/formats/tests/print-raster.json", JSON.stringify({ cases }, null, 2) + "\n");

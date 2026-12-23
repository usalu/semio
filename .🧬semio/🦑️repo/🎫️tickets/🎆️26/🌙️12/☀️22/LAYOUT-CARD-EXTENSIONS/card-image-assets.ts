import { writeFileSync } from "node:fs";
import sharp from "sharp";

const folder = new URL("../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔨️modules/🃏️card/🧩️extensions/🖼️image/🧫️fixtures/", import.meta.url);

function picture(width: number, height: number, alpha: boolean): Buffer {
  const pixels = Buffer.alloc(width * height * 4);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const right = x >= width / 2;
      const low = y >= height / 2;
      const color = low ? (right ? [240, 200, 40] : [40, 90, 220]) : right ? [40, 170, 80] : [220, 50, 50];
      const marker = x < width / 4 && y < height / 4 && x + y < Math.min(width, height) / 4;
      const shade = 1 - (0.4 * x) / width;
      pixels.set([...(marker ? [255, 255, 255] : color.map((channel) => Math.round(channel * shade))), alpha && low && right ? Math.round((255 * (width - x)) / (width / 2 + 1)) : 255], (y * width + x) * 4);
    }
  }
  return pixels;
}

const raw = (width: number, height: number, alpha = false) => sharp(picture(width, height, alpha), { raw: { width, height, channels: 4 } });
const write = async (name: string, image: sharp.Sharp) => writeFileSync(new URL(name, folder), await image.toBuffer());

await write("alpha.png", raw(64, 48, true).png());
await write("interlaced.png", raw(37, 29).removeAlpha().png({ progressive: true }));
await write("palette.png", raw(64, 48).png({ palette: true }));
await write("deep.png", raw(32, 24, true).toColourspace("rgb16").png());
await write("gray.png", raw(32, 24).removeAlpha().toColourspace("b-w").png());
await write("photo.jpg", raw(96, 64).removeAlpha().jpeg({ quality: 95, chromaSubsampling: "4:4:4" }));
await write("subsampled.jpg", raw(96, 64).removeAlpha().jpeg({ quality: 90, chromaSubsampling: "4:2:0" }));
await write("progressive.jpg", raw(96, 64).removeAlpha().jpeg({ quality: 95, chromaSubsampling: "4:4:4", progressive: true }));
await write("turned.jpg", raw(96, 64).removeAlpha().jpeg({ quality: 95, chromaSubsampling: "4:4:4" }).withMetadata({ orientation: 6 }));
await write("odd.jpg", raw(93, 61).removeAlpha().jpeg({ quality: 95, chromaSubsampling: "4:4:4" }).withMetadata({ orientation: 1 }));
await write("still.gif", raw(48, 32).gif());
const frames = Buffer.concat([picture(48, 32, false), Buffer.alloc(48 * 32 * 4, 128)]);
await write("animated.gif", sharp(frames, { raw: { width: 48, height: 64, channels: 4, pageHeight: 32 } }).gif());

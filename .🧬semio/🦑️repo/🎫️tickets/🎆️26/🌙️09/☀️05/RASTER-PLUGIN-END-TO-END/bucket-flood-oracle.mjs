import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import sharp from "sharp";

const path = resolve(process.cwd(), "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🧪️tests/🧫️fixtures/pixel-work.json");
const { bucketNarrowGrant: row } = JSON.parse(await readFile(path, "utf8"));
const [r, g, b, a] = row.expectedPixel;
const result = await sharp({ create: { width: row.width, height: row.height, channels: 4, background: { r, g, b, alpha: a / 255 } } }).png().raw().toBuffer();
const expected = Uint8Array.from({ length: row.width * row.height * 4 }, (_, index) => row.expectedPixel[index % 4]);
if (!result.equals(Buffer.from(expected))) throw new Error("Sharp pixel output differs from fixture");
console.log("Sharp verified RGBA fixture:", row.width, row.height, result.length);

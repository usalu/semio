/** ✂️ Cuts a part out of a PNG and scales it for looking at: `bun crop.ts <in.png> <out.png> <left 0..1> <top 0..1> <width 0..1> <height 0..1> [pixels wide]`. */
import { createRequire } from "node:module";
const sharp = createRequire("/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🖨️preview/🟦️.ts")("sharp") as (input: string, options?: object) => { metadata(): Promise<{ width: number; height: number }>; extract(region: object): { resize(size: object): { png(): { toFile(path: string): Promise<unknown> } } } };
const [input, output, left, top, width, height, pixels = "1600"] = process.argv.slice(2);
const meta = await sharp(input!, { limitInputPixels: false }).metadata();
const region = { left: Math.round(Number(left) * meta.width), top: Math.round(Number(top) * meta.height), width: Math.round(Number(width) * meta.width), height: Math.round(Number(height) * meta.height) };
await sharp(input!, { limitInputPixels: false }).extract(region).resize({ width: Number(pixels) }).png().toFile(output!);
console.log(output, meta.width, meta.height);

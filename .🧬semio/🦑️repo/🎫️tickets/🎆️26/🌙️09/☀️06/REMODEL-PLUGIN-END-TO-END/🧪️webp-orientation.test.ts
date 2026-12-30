import { test, expect } from "bun:test";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import sharp from "sharp";
import { drawPictureOrientationV1, readWebpOrientationV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📷️picture-import/🧭️webp-orientation/🟦️.ts";
const law = JSON.parse(await readFile(new URL("./🧫️webp-orientation.json", import.meta.url), "utf8"));
for (const orientation of law.orientations as number[]) test(`WebP ${orientation} preserves exact sharp-oriented pixels`, async () => {
  const raw = Buffer.from(law.pixels);
  const encoded = await sharp(raw, { raw: { width: law.width, height: law.height, channels: 4 } }).withMetadata({ orientation }).webp({ lossless: true }).toBuffer();
  expect(await readWebpOrientationV1(new Blob([encoded]))).toBe(orientation);
  const oracle = await sharp(encoded).autoOrient().ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const width = orientation >= 5 ? law.height : law.width, height = orientation >= 5 ? law.width : law.height;
  expect([oracle.info.width, oracle.info.height]).toEqual([width, height]);
  const output = Buffer.alloc(width * height * 4); let matrix = [1, 0, 0, 1, 0, 0];
  const context = { save() {}, restore() {}, transform(...values: number[]) { matrix = values; }, drawImage(_image: unknown, _x: number, _y: number, w: number, h: number) {
    expect([w, h]).toEqual([law.width, law.height]);
    const [a,b,c,d,e,f] = matrix as [number,number,number,number,number,number];
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const dx = Math.floor(a*(x+0.5)+c*(y+0.5)+e), dy = Math.floor(b*(x+0.5)+d*(y+0.5)+f);
      raw.copy(output, (dy*width+dx)*4, (y*w+x)*4, (y*w+x+1)*4);
    }
  } };
  drawPictureOrientationV1(context as unknown as OffscreenCanvasRenderingContext2D, {} as ImageBitmap, width, height, orientation);
  expect(output).toEqual(oracle.data);
});
test("truncated and invalid RIFF metadata has no orientation", async () => {
  for (const bytes of [[], [82,73,70,70], [...Buffer.from("RIFF"),255,255,255,255,...Buffer.from("WEBP")]])
    expect(await readWebpOrientationV1(new Blob([Uint8Array.from(bytes)]))).toBe(1);
});

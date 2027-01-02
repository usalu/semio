import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import sharp from "sharp";

test("the neutral RGBA paging workload survives an independent PNG round trip", async () => {
  const descriptor = await readFile(new URL("./paging-rgba.txt", import.meta.url), "utf8");
  expect(descriptor).toMatch(/^[1-9]\d*(?: [1-9]\d*){3}\n$/u);
  const [width, height, multiplier, seed] = descriptor.trim().split(" ").map(Number) as [number, number, number, number];
  const source = Buffer.from(Uint8Array.from({ length: width * height * 4 }, (_, offset) => (offset * multiplier + seed) % 256));
  const png = await sharp(source, { raw: { width, height, channels: 4 } }).png().toBuffer();
  const { data, info } = await sharp(png).raw().toBuffer({ resolveWithObject: true });
  expect([info.width, info.height, info.channels]).toEqual([width, height, 4]);
  expect(data.equals(source)).toBe(true);
});

test("the neutral orientation maps agree with Sharp for all eight EXIF values", async () => {
  const descriptor = await readFile(new URL("./paging-orientation.txt", import.meta.url), "utf8");
  const source = Buffer.from([1, 2, 3, 4, 5, 6].flatMap(value => [value, 0, 0, 255]));
  for (const row of descriptor.trim().split("\n")) {
    const [orientation, width, height, ...expected] = row.split(" ").map(Number);
    const png = await sharp(source, { raw: { width: 2, height: 3, channels: 4 } }).withMetadata({ orientation }).png().toBuffer();
    const { data, info } = await sharp(png).autoOrient().ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    expect([info.width, info.height]).toEqual([width, height]);
    expect([...data].filter((_, index) => index % 4 === 0)).toEqual(expected);
  }
});

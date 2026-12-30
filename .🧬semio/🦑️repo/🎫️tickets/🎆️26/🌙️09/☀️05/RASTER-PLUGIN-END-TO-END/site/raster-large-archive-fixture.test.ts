import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import sharp from "sharp";
import fixture from "./raster-large-archive.fixture.json" with { type: "json" };
import { largeArchivePicturesV1 } from "./raster-large-archive-fixture.ts";

test("four independent chooser pictures exceed the lossless JSON budget", async () => {
  const pictures = await largeArchivePicturesV1();
  expect(pictures).toHaveLength(4);
  const digests = new Set<string>();
  for (const image of pictures) {
    expect(image.png.length).toBeLessThan(fixture.chooserLimit);
    const decoded = await sharp(image.png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    expect([decoded.info.width, decoded.info.height, decoded.info.channels]).toEqual([fixture.width, fixture.height, 4]);
    expect(decoded.data.equals(image.rgba)).toBe(true);
    digests.add(createHash("sha256").update(image.rgba).digest("hex"));
  }
  expect(digests.size).toBe(pictures.length);
  for (const image of pictures.slice(-2)) {
    for (let i = 3; i < image.rgba.length; i += 4) if (image.rgba[i] !== 255) throw new Error("Top two fixtures must be opaque");
  }
  const base64Bytes = pictures.reduce((total, image) => total + Buffer.byteLength(image.png.toString("base64")), 0);
  expect(base64Bytes).toBeGreaterThan(fixture.jsonLimit + 1024 * 1024);
  console.log("large archive fixture PNG bytes", pictures.map(image => image.png.length), "base64 total", base64Bytes);
}, 30000);

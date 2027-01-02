import assert from "node:assert/strict";
import { test } from "node:test";
import sharp from "sharp";
import { assertDrawRasterOrientationPixelsV1, makeRasterOrientationReferenceV1, rasterOrientationFormatV1 } from "./📥️raster-orientation.mjs";

for (const format of ["jpeg", "webp"]) test(`the Draw ${format} oracle accepts placement and refuses unturned or reflected pixels`, async () => {
  const { input, upright } = await makeRasterOrientationReferenceV1(format);
  const uprightSize = await sharp(upright).metadata();
  const placed = await sharp({ create: { width: 120, height: 130, channels: 4, background: "#ffffff00" } })
    .composite([{ input: upright, left: 17, top: 21 }]).png().toBuffer();
  const check = await assertDrawRasterOrientationPixelsV1(placed, upright);
  assert.deepEqual([check.width, check.height], [uprightSize.width, uprightSize.height]);
  await assert.rejects(assertDrawRasterOrientationPixelsV1(await sharp(input).png().toBuffer(), upright), /upright/);
  await assert.rejects(assertDrawRasterOrientationPixelsV1(await sharp(upright).flop().png().toBuffer(), upright), /upright/);
});

test("raster journey format explicitly selects JPEG or WebP", () => {
  assert.deepEqual(rasterOrientationFormatV1(), { name: "orientation.jpg", mimeType: "image/jpeg" });
  assert.deepEqual(rasterOrientationFormatV1("webp"), { name: "orientation.webp", mimeType: "image/webp" });
  assert.throws(() => rasterOrientationFormatV1("gif"), /format/);
});

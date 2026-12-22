/** 🧪️ Checks the image import law against sharp: upright JPEG pixels and the first frame of an animated GIF. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import law from "./formats.json";

for (const row of law.cases) {
  test(row.name, async () => {
    const source = Buffer.from(row.base64, "base64");
    const { data, info } = await sharp(source).rotate().ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    expect([info.width, info.height]).toEqual([row.width, row.height]);
    expect(data.length).toBe(row.rgba.length);
    expect(Math.max(...row.rgba.map((value, index) => Math.abs(value - data[index]!)))).toBeLessThanOrEqual(row.tolerance);
  });
}

test("the animated case really is animated", async () => {
  const row = law.cases.find((entry) => entry.name === "gif-animated-first-frame")!;
  expect((await sharp(Buffer.from(row.base64, "base64")).metadata()).pages).toBe(2);
});

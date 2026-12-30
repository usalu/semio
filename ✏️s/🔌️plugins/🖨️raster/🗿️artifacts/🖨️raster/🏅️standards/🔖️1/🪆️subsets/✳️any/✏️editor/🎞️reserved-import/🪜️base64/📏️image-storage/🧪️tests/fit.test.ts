/** 🧪️ Checks the shared fit vectors against sharp: each fitted extent is within the limit and keeps the shape sharp keeps. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📐️picture-limit/🧪️tests/📐️fit-extent.json";

test("🔬️ a fitted import keeps its shape within the limit", async () => {
  for (const { from, to } of fixture.cases) {
    const [width, height] = [to[0]!, to[1]!];
    expect(width * height).toBeLessThanOrEqual(fixture.fitPixels);
    const source = await sharp({ create: { width: from[0]!, height: from[1]!, channels: 3, background: "#ffffff" } }).png().toBuffer();
    const { info } = await sharp(source).resize({ width, fit: "inside" }).raw().toBuffer({ resolveWithObject: true });
    expect(Math.abs(info.height - height), `${from}`).toBeLessThanOrEqual(1);
  }
});

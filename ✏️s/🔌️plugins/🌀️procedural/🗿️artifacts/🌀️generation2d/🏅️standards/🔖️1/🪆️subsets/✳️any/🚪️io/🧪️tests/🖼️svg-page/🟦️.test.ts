/** 🖼️ The reviewed SVG pages rendered by librsvg (sharp) against the preview's own painter on a Skia canvas.
 * @see ./🔣️.json */
import { expect, test } from "bun:test";
import { createCanvas, Path2D } from "@napi-rs/canvas";
import Ajv2020 from "ajv/dist/2020";
import { XMLValidator } from "fast-xml-parser";
import sharp from "sharp";
import { paintDrawingScene } from "../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/🟦️.ts";
import fixture from "./🔣️.json";
import schema from "./🧬️.json";

Object.assign(globalThis, { Path2D });

test("the fixture follows its schema and every page is well-formed XML", () => {
  const { $schema, ...body } = schema;
  const validate = new Ajv2020().compile(body);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  for (const page of fixture.pages) expect(XMLValidator.validate(page.svg)).toBe(true);
});

test("librsvg paints every page as the preview paints its scenes", async () => {
  for (const page of fixture.pages.filter((page) => page.raster)) {
    const { data, info } = await sharp(Buffer.from(page.svg)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    const canvas = createCanvas(info.width, info.height);
    const context = canvas.getContext("2d");
    context.translate(page.translation[0]!, page.translation[1]!);
    for (const scene of page.scenes) paintDrawingScene(context as unknown as CanvasRenderingContext2D, scene as never, { clear: false });
    const expected = context.getImageData(0, 0, info.width, info.height).data;
    let painted = 0;
    let differing = 0;
    for (let at = 0; at < data.length; at += 4) {
      if (expected[at + 3]! > 0) painted += 1;
      const premultiplied = (pixels: ArrayLike<number>, channel: number) => (channel === 3 ? pixels[at + 3]! : (pixels[at + channel]! * pixels[at + 3]!) / 255);
      if ([0, 1, 2, 3].some((channel) => Math.abs(premultiplied(data, channel) - premultiplied(expected, channel)) > 48)) differing += 1;
    }
    expect(painted, page.name).toBeGreaterThan(100);
    expect(differing / painted, page.name).toBeLessThan(0.04);
  }
});

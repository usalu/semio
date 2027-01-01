import test from "node:test";
import assert from "node:assert/strict";
import { createCanvas, loadImage } from "@napi-rs/canvas";
import sharp from "sharp";
import fixture from "./🌈️gradient-preview.json" with { type: "json" };
import { gradientInteriorV1, gradientStrokeBandV1, gradientPreviewChangedV1, gradientPreviewMatchesV1 } from "./🌈️gradient-preview.mjs";

const rectangle = [[0.25, 0.25], [0.75, 0.75]];
const dimensions = [64, 64];
const paint = row => {
  const canvas = createCanvas(...dimensions), context = canvas.getContext("2d");
  context.fillStyle = `rgb(${row.outside},0,0)`;
  context.fillRect(0, 0, ...dimensions);
  context.fillStyle = `rgb(${row.inside},0,0)`;
  context.fillRect(32, 32, 16, 16);
  if (row.spot !== undefined) {
    context.fillStyle = `rgb(${row.spot},0,0)`;
    context.fillRect(37, 39, 1, 1);
  }
  return canvas.toBuffer("image/png");
};

test("live gradient evidence excludes moving overlays and isolated pixel noise", async () => {
  const original = await gradientInteriorV1(paint(fixture.cases[0]), rectangle);
  for (const row of fixture.cases) {
    const png = paint(row);
    const sampled = await gradientInteriorV1(png, rectangle);
    const reference = createCanvas(...dimensions).getContext("2d");
    reference.drawImage(await loadImage(png), 0, 0);
    assert.deepEqual(sampled[0].rgba, reference.getImageData(34, 38, 8, 4).data, row.name);
    assert.equal(gradientPreviewChangedV1(original, sampled), row.changed, row.name);
  }
  assert(gradientPreviewMatchesV1(original, await gradientInteriorV1(paint(fixture.cases[3]), rectangle)));
  const live = await gradientInteriorV1(paint(fixture.cases.at(-1)), rectangle);
  assert(!gradientPreviewMatchesV1(original, live));
  assert(gradientPreviewMatchesV1(live, await gradientInteriorV1(paint({ inside: 91, outside: 9 }), rectangle)));
});

test("the stroke band measures paint outside the fill and away from the handles", async () => {
  const shape = [[0.25, 0.30], [0.75, 0.70]];
  for (const { cssHeight, scale, expected } of fixture.strokePatchCases) {
    const painted = (stroke, fill, handle) => {
      const canvas = createCanvas(600 * scale, cssHeight * scale);
      const context = canvas.getContext("2d");
      context.scale(scale, scale);
      const top = cssHeight * shape[0][1], halfStroke = fixture.strokeBand.strokeWidth / 2;
      context.fillStyle = `rgb(${stroke},0,0)`;
      context.fillRect(150, top - halfStroke, 300, halfStroke);
      context.fillStyle = `rgb(${fill},0,0)`;
      context.fillRect(150, top, 300, cssHeight * (shape[1][1] - shape[0][1]));
      context.fillStyle = `rgb(${handle},0,0)`;
      context.fillRect(150 + 300 * fixture.strokeBand.dragAcross - 5, top - 5, 10, 10);
      return canvas.toBuffer("image/png");
    };
    const image = painted(20, 40, 60);
    const initial = await gradientStrokeBandV1(image, shape, cssHeight);
    const reference = await sharp(image).extract(expected).ensureAlpha().raw().toBuffer();
    assert.deepEqual([initial[0].width, initial[0].height], [expected.width, expected.height]);
    assert.deepEqual(Buffer.from(initial[0].rgba), reference);
    assert(initial[0].rgba.every((channel, index) => channel === [20, 0, 0, 255][index % 4]));
    const untouchedStroke = await gradientStrokeBandV1(painted(20, 120, 200), shape, cssHeight);
    const changedStroke = await gradientStrokeBandV1(painted(90, 40, 60), shape, cssHeight);
    assert(gradientPreviewMatchesV1(initial, untouchedStroke));
    assert(gradientPreviewChangedV1(initial, changedStroke));
  }
});

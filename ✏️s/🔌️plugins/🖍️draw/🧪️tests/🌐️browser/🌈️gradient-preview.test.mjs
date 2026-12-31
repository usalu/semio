import test from "node:test";
import assert from "node:assert/strict";
import { createCanvas, loadImage } from "@napi-rs/canvas";
import fixture from "./🌈️gradient-preview.json" with { type: "json" };
import { gradientInteriorV1, gradientPreviewChangedV1, gradientPreviewMatchesV1 } from "./🌈️gradient-preview.mjs";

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

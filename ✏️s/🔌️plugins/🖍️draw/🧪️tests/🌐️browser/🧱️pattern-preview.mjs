/** 🧱️ Checks that the displayed pattern tile carries both opaque source colours. */
import assert from "node:assert/strict";
import sharp from "sharp";
import fixture from "./🧱️pattern-preview.json" with { type: "json" };

export async function assertPatternPreviewV1(bytes, edge = fixture.edge) {
  const { data, info } = await sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.equal(info.width, edge);
  assert.equal(info.height, edge * fixture.height / fixture.width);
  for (const [portion, expected] of [[0.25, fixture.left], [0.75, fixture.right]]) {
    const pixel = (Math.floor(info.height / 2) * info.width + Math.floor(portion * info.width)) * 4;
    for (let channel = 0; channel < 4; channel++) {
      assert(Math.abs(data[pixel + channel] - expected[channel]) <= fixture.tolerance, "Pattern PNG lost the source colour or alpha");
    }
  }
  return { width: info.width, height: info.height };
}

export async function patternInteriorV1(bytes) {
  const picture = sharp(bytes).ensureAlpha();
  const { width, height } = await picture.metadata();
  const [[x0, y0], [x1, y1]] = fixture.shape;
  const dx = (x1 - x0) * fixture.interiorInset, dy = (y1 - y0) * fixture.interiorInset;
  const left = Math.ceil((x0 + dx) * width), top = Math.ceil((y0 + dy) * height);
  const right = Math.floor((x1 - dx) * width), bottom = Math.floor((y1 - dy) * height);
  const pixels = await picture.extract({ left, top, width: right - left, height: bottom - top }).raw().toBuffer();
  const expected = [fixture.left, fixture.right];
  const count = [0, 0];
  for (let offset = 0; offset < pixels.length; offset += 4) {
    for (let i = 0; i < expected.length; i++) {
      if (count[i] >= fixture.minimumColourPixels) continue;
      if (expected[i].every((channel, index) => Math.abs(pixels[offset + index] - channel) <= fixture.tolerance)) count[i]++;
    }
    if (count.every(value => value >= fixture.minimumColourPixels)) break;
  }
  return count.map(value => value >= fixture.minimumColourPixels);
}

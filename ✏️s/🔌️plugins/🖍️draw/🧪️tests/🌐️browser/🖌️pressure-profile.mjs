import assert from "node:assert/strict";
import { createCanvas, loadImage } from "@napi-rs/canvas";

/** 📏️ Compares corresponding interior cross-sections of two pressure strokes. */
export function assertPressureProfilesV1(before, low, high, fixture) {
  const { width, height } = before;
  assert(width > 0 && height > 0 && [low, high].every(image => image.width === width && image.height === height), "Stroke frame changed");
  const profile = (a, b, row) => fixture.samples.map(fraction => {
    const x = Math.round(fraction * width), center = Math.round(row * height), limit = Math.max(1, Math.floor(fixture.band * height));
    const changed = y => {
      const i = (y * width + x) * 4;
      return [0, 1, 2, 3].some(channel => Math.abs(a.data[i + channel] - b.data[i + channel]) >= fixture.difference);
    };
    assert(x >= 0 && x < width && center - limit >= 0 && center + limit < height, "Stroke profile outside frame");
    assert(changed(center), "Expected stroke at sampled center");
    let top = center, bottom = center;
    while (top > center - limit && changed(top - 1)) top--;
    while (bottom < center + limit && changed(bottom + 1)) bottom++;
    assert(top > center - limit && bottom < center + limit, "Stroke exceeds profile band");
    return bottom - top + 1;
  });
  const thinner = profile(before, low, fixture.y[0]), wider = profile(low, high, fixture.y[1]);
  assert(wider.every((value, i) => value > thinner[i]), "High pressure stroke must be wider at every sample");
  return { low: thinner, high: wider };
}

/** 🖼️ Decodes a canvas screenshot using the independent native image library. */
export async function pressureImageV1(png) {
  const image = await loadImage(png), canvas = createCanvas(image.width, image.height), ctx = canvas.getContext("2d");
  ctx.drawImage(image, 0, 0);
  return ctx.getImageData(0, 0, image.width, image.height);
}

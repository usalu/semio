/** 🌈️ Measures the painted interior of the fixture without sampling edges or gradient handles. */
import assert from "node:assert/strict";
import { createCanvas, loadImage } from "@napi-rs/canvas";
import fixture from "./🌈️gradient-preview.json" with { type: "json" };

export async function gradientInteriorV1(png, [[left, top], [right, bottom]]) {
  const image = await loadImage(png);
  return fixture.patches.map(([[x0, y0], [x1, y1]]) => {
    const x = Math.ceil((left + (right - left) * x0) * image.width);
    const y = Math.ceil((top + (bottom - top) * y0) * image.height);
    const width = Math.floor((left + (right - left) * x1) * image.width) - x;
    const height = Math.floor((top + (bottom - top) * y1) * image.height) - y;
    assert(width >= 4 && height >= 4, "The gradient preview needs a visible interior");
    const context = createCanvas(width, height).getContext("2d");
    context.drawImage(image, -x, -y);
    return { width, height, rgba: context.getImageData(0, 0, width, height).data };
  });
}

function changedFraction(before, after, tolerance) {
  let total = 0, changed = 0;
  assert.equal(after.length, before.length);
  for (const [index, original] of before.entries()) {
    const current = after[index];
    assert.equal(current.width, original.width, "Canvas width changed while measuring the gradient");
    assert.equal(current.height, original.height, "Canvas height changed while measuring the gradient");
    for (let offset = 0; offset < original.rgba.length; offset += 4) {
      total++;
      for (let channel = 0; channel < 3; channel++) {
        if (Math.abs(original.rgba[offset + channel] - current.rgba[offset + channel]) <= tolerance) continue;
        changed++;
        break;
      }
    }
  }
  return changed / total;
}

export function gradientPreviewChangedV1(before, after) {
  return changedFraction(before, after, fixture.colourStep) >= fixture.minChangedFraction;
}

export function gradientPreviewMatchesV1(before, after) {
  return changedFraction(before, after, fixture.matchStep) <= fixture.maxDriftFraction;
}

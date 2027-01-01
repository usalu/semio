/** 🌈️ Measures the painted interior of the fixture without sampling edges or gradient handles. */
import assert from "node:assert/strict";
import { createCanvas, loadImage } from "@napi-rs/canvas";
import fixture from "./🌈️gradient-preview.json" with { type: "json" };

function patch(image, [[x0, y0], [x1, y1]]) {
  const x = Math.ceil(x0), y = Math.ceil(y0);
  const width = Math.floor(x1) - x, height = Math.floor(y1) - y;
  assert(width >= 4 && height >= 4, "The gradient preview needs a visible sample");
  const context = createCanvas(width, height).getContext("2d");
  context.drawImage(image, -x, -y);
  return { width, height, rgba: context.getImageData(0, 0, width, height).data };
}

export async function gradientInteriorV1(png, [[left, top], [right, bottom]]) {
  const image = await loadImage(png);
  const position = ([x, y]) => [(left + (right - left) * x) * image.width, (top + (bottom - top) * y) * image.height];
  return fixture.patches.map(corners => patch(image, corners.map(position)));
}

export async function gradientStrokeBandV1(png, [[left, top], [right]], cssHeight) {
  assert(Number.isFinite(cssHeight) && cssHeight > 0, "The gradient preview needs a visible canvas");
  const image = await loadImage(png);
  const { along: [start, end], outsideCss: [near, far] } = fixture.strokeBand;
  const span = (right - left) * image.width, origin = left * image.width;
  const edge = top * image.height, scale = image.height / cssHeight;
  return [patch(image, [[origin + span * start, edge - far * scale], [origin + span * end, edge - near * scale]])];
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

/** 🖱️ Verifies the rendered camera after opposing Draw wheel notches. */
import assert from "node:assert/strict";
import { setTimeout as delay } from "node:timers/promises";
import { createCanvas, loadImage } from "@napi-rs/canvas";
import { canvasPixelsV1 } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/📷️canvas-picture.mjs";

const settings = { pixelStep: 10, changed: 0.002, restored: 0.001, notches: 10, delta: 120 };
async function decode(png) {
  const image = await loadImage(png);
  const target = createCanvas(image.width, image.height).getContext("2d");
  target.drawImage(image, 0, 0);
  return target.getImageData(0, 0, image.width, image.height);
}

export async function wheelPixelDistanceV1(before, after) {
  const original = await decode(before), next = await decode(after);
  assert.equal(next.width, original.width, "Canvas width changed while zooming");
  assert.equal(next.height, original.height, "Canvas height changed while zooming");
  let changed = 0;
  for (let offset = 0; offset < original.data.length; offset += 4) {
    for (let channel = 0; channel < 4; channel++) {
      if (Math.abs(original.data[offset + channel] - next.data[offset + channel]) <= settings.pixelStep) continue;
      changed++;
      break;
    }
  }
  return changed / (original.width * original.height);
}

async function settle(canvas, condition) {
  let previous;
  for (let attempt = 0; attempt < 30; attempt++) {
    const current = await canvasPixelsV1(canvas);
    if (previous?.equals(current) && await condition(current)) return current;
    previous = current;
    await delay(120);
  }
  throw Error("The Draw wheel did not settle on the required pixels");
}

export async function assertDrawWheelRoundtripV1(page, canvas) {
  const rect = await canvas.boundingBox();
  assert(rect && rect.width && rect.height, "The Draw canvas must be visible to use the wheel");
  await page.mouse.move(rect.x + rect.width * 0.84, rect.y + rect.height * 0.74);
  const start = await settle(canvas, async () => true);
  const notch = async direction => {
    await page.mouse.wheel(0, direction * settings.delta);
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  };
  await notch(-1);
  const inFrame = await settle(canvas, async frame => await wheelPixelDistanceV1(start, frame) >= settings.changed);
  const changedFraction = await wheelPixelDistanceV1(start, inFrame);
  await notch(1);
  for (let pass = 1; pass < settings.notches; pass++) {
    await notch(-1);
    await notch(1);
  }
  let driftFraction;
  try {
    await settle(canvas, async frame => {
      driftFraction = await wheelPixelDistanceV1(start, frame);
      return driftFraction <= settings.restored;
    });
  } catch (error) {
    if (driftFraction === undefined) throw error;
    throw Error(`Opposing wheel notches left ${(driftFraction * 100).toFixed(2)}% of canvas pixels changed`, { cause: error });
  }
  return { changedFraction, driftFraction, pairs: settings.notches };
}

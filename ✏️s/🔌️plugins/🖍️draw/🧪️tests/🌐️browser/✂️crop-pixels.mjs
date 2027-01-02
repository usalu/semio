import assert from "node:assert/strict";
import { createCanvas, loadImage } from "@napi-rs/canvas";

/** 🖼️ Encodes the authored asymmetric colour grid as an actual PNG. */
export async function cropFixturePngV1(fixture) {
  const canvas = createCanvas(fixture.width, fixture.height), context = canvas.getContext("2d");
  for (const [y, row] of fixture.colours.entries()) for (const [x, colour] of row.entries()) {
    context.fillStyle = colour;
    context.fillRect(x * fixture.tile, y * fixture.tile, fixture.tile, fixture.tile);
  }
  return canvas.encode("png");
}

/** 🔎️ Checks authored interior pixel colours and dimensions of a cropped PNG. */
export async function assertCropPixelsV1(bytes, fixture) {
  const image = await loadImage(bytes);
  assert.deepEqual([image.width, image.height], [fixture.crop.width, fixture.crop.height]);
  const context = createCanvas(image.width, image.height).getContext("2d");
  context.drawImage(image, 0, 0);
  for (const { x, y, rgba } of fixture.samples) assert.deepEqual([...context.getImageData(x, y, 1, 1).data], rgba);
}

const rgba = colour => [1, 3, 5].map(at => Number.parseInt(colour.slice(at, at + 2), 16));
const close = (data, at, rgb) => data[at + 3] > 240 && rgb.every((value, channel) => Math.abs(data[at + channel] - value) <= 8);
const pixels = async bytes => {
  const image = await loadImage(bytes), context = createCanvas(image.width, image.height).getContext("2d");
  context.drawImage(image, 0, 0);
  return context.getImageData(0, 0, image.width, image.height);
};
const frame = (image, colours) => {
  const { data, width, height } = image, targets = colours.map(rgba), counts = targets.map(() => 0);
  let left = width, top = height, right = -1, bottom = -1;
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const at = (y * width + x) * 4, index = targets.findIndex(target => close(data, at, target));
    if (index < 0) continue;
    counts[index]++;left = Math.min(left, x);right = Math.max(right, x);top = Math.min(top, y);bottom = Math.max(bottom, y);
  }
  assert(counts.every(count => count > 4), "Every expected fixture colour must be visible");
  return { left, top, right, bottom, width, height };
};

/** 📐️ Calibrates the image frame from its six painted colours, independent of the camera zoom. */
export async function cropFrameV1(bytes, fixture) {
  return frame(await pixels(bytes), fixture.colours.flat());
}

/** 🎯️ Checks the cropped image's authored colours and positions in a scaled or padded PNG. */
export async function assertRenderedCropV1(bytes, fixture) {
  const image = await pixels(bytes), { data, width } = image;
  const selected = fixture.samples.map(sample => sample.rgba.slice(0, 3));
  const selectedHex = selected.map(rgb => "#" + rgb.map(value => value.toString(16).padStart(2, "0")).join(""));
  const bounds = frame(image, selectedHex);
  const excluded = fixture.colours.flat().filter(colour => !selectedHex.includes(colour)).map(rgba);
  for (let at = 0; at < data.length; at += 4) assert(!excluded.some(rgb => close(data, at, rgb)), "A cropped-away colour remains visible");
  const scaleX = (bounds.right - bounds.left + 1) / fixture.crop.width;
  const scaleY = (bounds.bottom - bounds.top + 1) / fixture.crop.height;
  assert(Math.abs(scaleX - scaleY) * fixture.crop.width <= 2 + fixture.cropGeometryTolerance * Math.max(scaleX, scaleY),
    "The painted crop must preserve its source aspect ratio");
  const mapX = x => Math.round(bounds.left + x * scaleX);
  const mapY = y => Math.round(bounds.top + y * scaleY);
  for (const sample of fixture.samples) {
    const x = mapX(sample.x), y = mapY(sample.y);
    assert(close(data, (y * width + x) * 4, sample.rgba.slice(0, 3)), `Unexpected crop colour at ${x},${y}`);
  }
  for (const [row, colours] of fixture.colours.entries()) for (const [column, colour] of colours.entries()) {
    const x = column * fixture.tile - fixture.crop.left, y = row * fixture.tile - fixture.crop.top;
    const inset = fixture.interiorInset;
    const startX = Math.max(0, x) + inset, endX = Math.min(fixture.crop.width, x + fixture.tile) - inset;
    const startY = Math.max(0, y) + inset, endY = Math.min(fixture.crop.height, y + fixture.tile) - inset;
    if (startX >= endX || startY >= endY) continue;
    const rgb = rgba(colour), left = mapX(startX), right = mapX(endX);
    for (let py = mapY(startY), bottom = mapY(endY); py < bottom; py++) {
      for (let px = left; px < right; px++) {
        if (!close(data, (py * width + px) * 4, rgb)) assert.fail(`Unexpected crop interior at ${px},${py}`);
      }
    }
  }
}

/** 🖱️ Maps the visible image's left crop handle and one-third drag into CSS pixels. */
export function cropPointerV1(frame, box) {
  const painted = frame.right - frame.left + 1;
  return {
    x: box.x + frame.left / frame.width * box.width,
    y: box.y + (frame.top + frame.bottom + 1) / 2 / frame.height * box.height,
    delta: (painted / 3 + 2) / frame.width * box.width,
    painted,
  };
}

/** 🧪️ Whether the first tile is still visible at its calibrated interior pixel. */
export async function cropLeftSampleV1(bytes, frame, fixture) {
  const image = await pixels(bytes);
  assert.deepEqual([image.width, image.height], [frame.width, frame.height]);
  const x = Math.round(frame.left + (frame.right - frame.left + 1) / 6);
  const y = Math.round(frame.top + (frame.bottom - frame.top + 1) / 4);
  return close(image.data, (y * image.width + x) * 4, rgba(fixture.colours[0][0]));
}

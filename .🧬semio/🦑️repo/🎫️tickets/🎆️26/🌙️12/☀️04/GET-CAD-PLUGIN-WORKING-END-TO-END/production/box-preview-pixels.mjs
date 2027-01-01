import assert from "node:assert/strict";

const boxPixelPolicy = { channelDelta: 8, minimumInteriorPixels: 12, maximumClearedInteriorPixels: 2 };

/** 🖼️ Distinguishes filled changes from cursor, guide-line and antialiasing noise in four composited image crops. */
export function previewPixelEvidence(first, next, cleared, settled, policy = boxPixelPolicy) {
  const { width, height } = first;
  for (const frame of [first, next, cleared, settled]) {
    assert.ok(width >= 3 && height >= 3 && frame.width === width && frame.height === height
      && frame.data.length === width * height * 4, "Box pixel evidence has inconsistent image dimensions");
  }

  const interior = (before, after) => {
    const changed = new Uint8Array(width * height);
    for (let pixel = 0; pixel < changed.length; pixel++) {
      const offset = pixel * 4;
      changed[pixel] = Number(Math.max(
        Math.abs(before.data[offset] - after.data[offset]),
        Math.abs(before.data[offset + 1] - after.data[offset + 1]),
        Math.abs(before.data[offset + 2] - after.data[offset + 2]),
      ) >= policy.channelDelta);
    }

    let count = 0;
    for (let y = 1; y < height - 1; y++) {
      for (let x = 1; x < width - 1; x++) {
        const pixel = y * width + x;
        if (changed[pixel] &&
            changed[pixel - width - 1] && changed[pixel - width] && changed[pixel - width + 1] &&
            changed[pixel - 1] && changed[pixel + 1] &&
            changed[pixel + width - 1] && changed[pixel + width] && changed[pixel + width + 1]) count++;
      }
    }
    return count;
  };

  const interiorPixels = {
    first: interior(first, settled),
    next: interior(next, settled),
    movement: interior(first, next),
    cleared: interior(cleared, settled),
  };
  const passed = [interiorPixels.first, interiorPixels.next, interiorPixels.movement]
    .every(count => count >= policy.minimumInteriorPixels)
    && interiorPixels.cleared <= policy.maximumClearedInteriorPixels;
  return { passed, interiorPixels };
}

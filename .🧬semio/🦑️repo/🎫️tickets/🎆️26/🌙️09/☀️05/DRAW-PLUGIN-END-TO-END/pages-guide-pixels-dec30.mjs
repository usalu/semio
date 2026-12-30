import assert from "node:assert/strict";
import sharp from "sharp";

const decode = png => sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });

/** 📏️ Locates a new cyan guide spanning most of a canvas axis after subtracting its prior paint. */
export async function changedGuideLineV1(before, after, axis) {
  assert(axis === "x" || axis === "y");
  const [original, updated] = await Promise.all([decode(before), decode(after)]);
  const { width, height } = original.info;
  assert.equal(updated.info.width, width);
  assert.equal(updated.info.height, height);
  const front = updated.data, back = original.data;
  const columns = axis === "x", votes = new Uint32Array(columns ? width : height);
  for (let y = 0, pixel = 0; y < height; y++) {
    for (let x = 0; x < width; x++, pixel += 4) {
      const r = front[pixel], g = front[pixel + 1], b = front[pixel + 2];
      if (g - r < 30 || b - r < 35 || b < 135 || b + 10 < g) continue;
      const changed = Math.abs(r - back[pixel]) + Math.abs(g - back[pixel + 1]) + Math.abs(b - back[pixel + 2]);
      if (changed >= 45) votes[columns ? x : y]++;
    }
  }
  let best = -1, support = 0;
  for (const [index, count] of votes.entries()) {
    if (count > support) { best = index; support = count; }
  }
  return support >= (columns ? height : width) * 0.4 ? best : undefined;
}


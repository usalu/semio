/** 📐 Projects authored page coordinates onto a fitted white page. */
import assert from "node:assert/strict";
export const project = ([left, top, width, height], [x, y, w, h]) => [Math.round(left + x * width / 400), Math.round(top + y * height / 500), Math.round(w * width / 400), Math.round(h * height / 500)];
export const pageBounds = paint => {
  const { width, height, channels } = paint.info;
  const white = (x, y) => { const i = (y * width + x) * channels; return paint.data[i] >= 250 && paint.data[i + 1] >= 250 && paint.data[i + 2] >= 250; };
  const longest = (length, sample) => { let best = [0, 0], start = -1; for (let i = 0; i <= length; i++) { if (i < length && sample(i)) { if (start < 0) start = i; } else if (start >= 0) { if (i - start > best[1]) best = [start, i - start]; start = -1; } } return best; };
  const horizontal = [.2, .35, .5, .65, .8].map(n => longest(width, x => white(x, Math.floor(height * n)))).sort((a, b) => b[1] - a[1])[0];
  const vertical = [.3, .4, .5, .6, .7].map(n => longest(height, y => white(Math.floor(width * n), y))).sort((a, b) => b[1] - a[1])[0];
  const bounds = [horizontal[0], vertical[0], horizontal[1], vertical[1]];
  assert.ok(bounds[2] > 100 && bounds[3] > 100 && Math.abs(bounds[2] / 400 - bounds[3] / 500) < .04 * bounds[2] / 400, `400x500 fitted page: ${bounds}`);
  return bounds;
};

import { createCanvas, loadImage } from "@napi-rs/canvas";

/** 🎯️ Finds an interior rendered pixel of the fixture colour, nearest its visible bounds centre. */
export async function renderedColourTargetV1(png, colour) {
  if (!/^#[a-f\d]{6}$/iu.test(colour)) throw Error("Expected a six-digit fixture colour");
  const image = await loadImage(png), canvas = createCanvas(image.width, image.height), context = canvas.getContext("2d");
  context.drawImage(image, 0, 0);
  const { data, width, height } = context.getImageData(0, 0, image.width, image.height);
  const rgb = [1, 3, 5].map(index => parseInt(colour.slice(index, index + 2), 16));
  const matches = (x, y) => { const i = (y * width + x) * 4; return data[i + 3] > 240 && rgb.every((value, channel) => Math.abs(data[i + channel] - value) <= 8); };
  let left = width, top = height, right = -1, bottom = -1;
  for (let y = 1; y < height - 1; y++) for (let x = 1; x < width - 1; x++) if (matches(x, y)) { left = Math.min(left, x); right = Math.max(right, x); top = Math.min(top, y); bottom = Math.max(bottom, y); }
  if (right < 0) throw Error("No rendered fixture colour is visible");
  const cx = (left + right) / 2, cy = (top + bottom) / 2;
  let best, distance = Infinity;
  for (let y = top + 1; y < bottom; y++) for (let x = left + 1; x < right; x++) {
    if (!matches(x, y) || !matches(x - 1, y) || !matches(x + 1, y) || !matches(x, y - 1) || !matches(x, y + 1)) continue;
    const next = (x - cx) ** 2 + (y - cy) ** 2;
    if (next < distance) { best = [x / width, y / height]; distance = next; }
  }
  if (!best) throw Error("No interior fixture pixel is visible");
  return best;
}

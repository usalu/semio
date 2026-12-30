function pixelColor(data, offset) {
  const r = data[offset], g = data[offset + 1], b = data[offset + 2], a = data[offset + 3];
  if (a >= 250 && Math.min(r, g, b) >= 200) return 0;
  if (a >= 250 && r > 180 && g < 80 && b < 80) return 1;
  if (a >= 250 && b > 180 && r < 80 && g < 80) return 2;
  return 3;
}

/** 🎨 Measure a filled rectangular fixture with one pixel of antialiasing at its boundary. */
export function measureThumbnail(width, height, rgba) {
  const pixels = new Uint8Array(width * height);
  let left = width, top = height, right = -1, bottom = -1, marked = 0, red = 0, blue = 0;
  for (let y = 1; y < height - 1; y++) for (let x = 1; x < width - 1; x++) {
    const index = y * width + x;
    const color = pixelColor(rgba, index * 4);
    if (!color) continue;
    pixels[index] = color;
    marked++;
    red += Number(color === 1);
    blue += Number(color === 2);
    left = Math.min(left, x);
    top = Math.min(top, y);
    right = Math.max(right, x);
    bottom = Math.max(bottom, y);
  }
  const mainColor = red >= blue ? 1 : 2;
  let edgeNeutral = 0, interiorMismatch = 0;
  for (let y = top; y <= bottom; y++) for (let x = left; x <= right; x++) {
    const color = pixels[y * width + x];
    if (y === top || y === bottom || x === left || x === right) edgeNeutral += Number(color === 3);
    else interiorMismatch += Number(color !== mainColor);
  }
  const color = !marked ? null : !red && !blue || red && blue || interiorMismatch ? 'other' : red ? 'red' : 'blue';
  return { width, height, color, marked, edgeNeutral, interiorMismatch,
    occupancy: marked / (width * height),
    bounds: marked ? [left / width, top / height, (right + 1) / width, (bottom + 1) / height] : null };
}

/** 🖼️ Compare row image measurements with independently rendered page geometry. */
export function compareThumbnail(actual, expected) {
  if (!actual || actual.width < 8 || actual.height < 8 || actual.color !== expected.color) return false;
  if (Math.abs(actual.occupancy - expected.occupancy) > 0.025) return false;
  if (expected.bounds === null) return actual.bounds === null && actual.occupancy <= 0.005;
  return Array.isArray(actual.bounds) && actual.bounds.length === 4 && actual.bounds.every((value, i) => Number.isFinite(value) && Math.abs(value - expected.bounds[i]) <= 0.04);
}

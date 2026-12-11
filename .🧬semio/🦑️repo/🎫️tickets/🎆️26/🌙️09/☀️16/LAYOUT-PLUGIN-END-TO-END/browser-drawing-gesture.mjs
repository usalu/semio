/** 🎯️ Checks that both gesture corners changed at their actual canvas-local positions. */
export function gestureCornerWitness(before, after, { width, height, start, end, radius = 12, tolerance = 8 }) {
  if (before.info.width !== after.info.width || before.info.height !== after.info.height || before.info.channels !== 4 || after.info.channels !== 4 || !(width > 0) || !(height > 0)) {
    throw new RangeError("gesture witness requires equal RGBA captures and positive canvas bounds");
  }
  const sx = before.info.width / width, sy = before.info.height / height;
  const count = ([x, y]) => {
    const left = Math.max(0, Math.floor((x - radius) * sx)), right = Math.min(before.info.width, Math.ceil((x + radius) * sx));
    const top = Math.max(0, Math.floor((y - radius) * sy)), bottom = Math.min(before.info.height, Math.ceil((y + radius) * sy));
    let changed = 0;
    for (let row = top; row < bottom; row++) for (let column = left; column < right; column++) {
      const offset = (row * before.info.width + column) * 4;
      if ([0, 1, 2, 3].some(channel => Math.abs(before.data[offset + channel] - after.data[offset + channel]) > tolerance)) changed++;
    }
    return changed;
  };
  if (![...start, ...end].every(Number.isFinite) || [start, end].some(([x, y]) => x < radius || y < radius || x > width - radius || y > height - radius)) {
    throw new RangeError("gesture corners must fit inside the canvas witness");
  }
  return { start: count(start), end: count(end) };
}

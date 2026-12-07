/** 🟦 Counts the fixture's opaque blue paint using canvas-local world coordinates. */
export function bluePaintCount({ data, info }, [x, y, width, height]) {
  const left = Math.round(info.width / 2 + x);
  const top = Math.round(info.height / 2 + y);
  if (info.channels !== 3 || left < 0 || top < 0 || width < 1 || height < 1 ||
      left + width > info.width || top + height > info.height) {
    throw new RangeError("Drawing sample must fit the RGB canvas");
  }
  let count = 0;
  for (let row = top; row < top + height; row++) {
    for (let column = left; column < left + width; column++) {
      const offset = (row * info.width + column) * info.channels;
      if (data[offset] <= 24 && data[offset + 1] <= 24 && data[offset + 2] >= 230) count++;
    }
  }
  return count;
}

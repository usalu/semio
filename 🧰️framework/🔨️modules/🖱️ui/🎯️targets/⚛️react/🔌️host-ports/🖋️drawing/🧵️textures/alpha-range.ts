/** 📐 Inclusive alpha extrema over a rectangular texel range. */
export type AlphaRange = { min: number; max: number };
/** 🗺️ Conservative extrema of the original texture bytes. */
export type AlphaRangeIndex = { range: (minX: number, minY: number, maxX: number, maxY: number) => AlphaRange };

type Level = { width: number; height: number; min: Uint8Array; max: Uint8Array };

/** 🌳 Builds a compact hierarchy, yielding after each bounded batch of texels. The input must remain unchanged while the index is used. */
export function* prepareAlphaRange(alpha: Uint8Array, width: number, height: number): Generator<void, AlphaRangeIndex> {
  if (!Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width < 1 || height < 1 || width * height !== alpha.length) throw new RangeError("Invalid alpha texture dimensions");
  const levels: Level[] = [{ width, height, min: alpha, max: alpha }];
  let previous = levels[0]!;
  let processed = 0;
  while (previous.width > 1 || previous.height > 1) {
    const w = Math.ceil(previous.width / 2), h = Math.ceil(previous.height / 2);
    const next: Level = { width: w, height: h, min: new Uint8Array(w * h), max: new Uint8Array(w * h) };
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      let min = 255, max = 0;
      for (let dy = 0; dy < 2; dy++) for (let dx = 0; dx < 2; dx++) {
        const sx = x * 2 + dx, sy = y * 2 + dy;
        if (sx >= previous.width || sy >= previous.height) continue;
        const i = sy * previous.width + sx;
        min = Math.min(min, previous.min[i]!);
        max = Math.max(max, previous.max[i]!);
      }
      const i = y * w + x;
      next.min[i] = min;
      next.max[i] = max;
      if (++processed % 4096 === 0) yield;
    }
    levels.push(next);
    previous = next;
  }
  return { range(minX, minY, maxX, maxY) {
    if (![minX, minY, maxX, maxY].every(Number.isSafeInteger) || minX < 0 || minY < 0 || maxX >= width || maxY >= height || minX > maxX || minY > maxY) throw new RangeError("Invalid alpha range");
    let min = 255, max = 0;
    const stack: [number, number, number][] = [[levels.length - 1, 0, 0]];
    while (stack.length) {
      const [level, x, y] = stack.pop()!, size = 2 ** level;
      const left = x * size, top = y * size, right = Math.min(width - 1, left + size - 1), bottom = Math.min(height - 1, top + size - 1);
      if (right < minX || bottom < minY || left > maxX || top > maxY) continue;
      const current = levels[level]!;
      if ((left >= minX && right <= maxX && top >= minY && bottom <= maxY) || level === 0) {
        const i = y * current.width + x;
        min = Math.min(min, current.min[i]!);
        max = Math.max(max, current.max[i]!);
      } else {
        const child = levels[level - 1]!;
        for (let dy = 0; dy < 2; dy++) for (let dx = 0; dx < 2; dx++) {
          const cx = x * 2 + dx, cy = y * 2 + dy;
          if (cx < child.width && cy < child.height) stack.push([level - 1, cx, cy]);
        }
      }
    }
    return { min, max };
  } };
}

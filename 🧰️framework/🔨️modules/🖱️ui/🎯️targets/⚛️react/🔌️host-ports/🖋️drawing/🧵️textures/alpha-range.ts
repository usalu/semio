type AlphaRange = Readonly<{ min: number; max: number }>;

export interface AlphaRangeIndex {
  range(left: number, top: number, right: number, bottom: number): AlphaRange;
}

const TILE_SIZE = 8;
const TILES_PER_STEP = 32;

type Level = Readonly<{ columns: number; rows: number; extent: number; minimum: Uint8Array; maximum: Uint8Array }>;

function scan(data: Uint8Array, width: number, left: number, top: number, right: number, bottom: number): AlphaRange {
  let min = 255, max = 0;
  for (let y = top; y <= bottom; y++) {
    for (let offset = y * width + left, end = y * width + right; offset <= end; offset++) {
      const value = data[offset]!;
      min = Math.min(min, value);
      max = Math.max(max, value);
    }
  }
  return { min, max };
}

/** 🪜 Builds a tiled extrema pyramid in small cooperative construction steps. */
export function* prepareAlphaRange(data: Uint8Array, width: number, height: number): Generator<void, AlphaRangeIndex> {
  if (!Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width < 1 || height < 1 || data.length !== width * height) {
    throw new RangeError("Texture alpha extent does not match its pixels");
  }

  const levels: Level[] = [];
  let extent = TILE_SIZE, work = 0;
  for (;;) {
    const child = levels[levels.length - 1];
    const columns = Math.ceil(width / extent), rows = Math.ceil(height / extent);
    const minimum = new Uint8Array(columns * rows), maximum = new Uint8Array(columns * rows);
    for (let y = 0; y < rows; y++) {
      for (let x = 0; x < columns; x++) {
        const index = y * columns + x;
        if (child) {
          const left = 2 * x, top = 2 * y;
          const right = Math.min(left + 1, child.columns - 1), bottom = Math.min(top + 1, child.rows - 1);
          minimum[index] = scan(child.minimum, child.columns, left, top, right, bottom).min;
          maximum[index] = scan(child.maximum, child.columns, left, top, right, bottom).max;
        } else {
          const left = x * extent, top = y * extent;
          const bound = scan(data, width, left, top, Math.min(left + extent, width) - 1, Math.min(top + extent, height) - 1);
          minimum[index] = bound.min;
          maximum[index] = bound.max;
        }
        if (++work % TILES_PER_STEP === 0) yield;
      }
    }
    levels.push({ columns, rows, extent, minimum, maximum });
    if (columns === 1 && rows === 1) break;
    extent *= 2;
  }

  return {
    range(left, top, right, bottom) {
      if (![left, top, right, bottom].every(Number.isInteger) || left < 0 || top < 0 || right < left || bottom < top || right >= width || bottom >= height) {
        throw new RangeError("Texture alpha range is outside its pixels");
      }
      let min = 255, max = 0;
      const include = (lower: number, upper: number) => {
        min = Math.min(min, lower);
        max = Math.max(max, upper);
      };
      const visit = (depth: number, x: number, y: number) => {
        const level = levels[depth]!;
        if (x >= level.columns || y >= level.rows) return;
        const x0 = x * level.extent, y0 = y * level.extent;
        const x1 = Math.min(x0 + level.extent, width) - 1, y1 = Math.min(y0 + level.extent, height) - 1;
        if (x0 > right || y0 > bottom || x1 < left || y1 < top) return;
        const index = y * level.columns + x;
        const lower = level.minimum[index]!, upper = level.maximum[index]!;
        if (lower >= min && upper <= max) return;
        if (lower === upper || (x0 >= left && y0 >= top && x1 <= right && y1 <= bottom)) {
          include(lower, upper);
        } else if (depth === 0) {
          const found = scan(data, width, Math.max(left, x0), Math.max(top, y0), Math.min(right, x1), Math.min(bottom, y1));
          include(found.min, found.max);
        } else {
          for (let row = y * 2; row <= y * 2 + 1; row++) {
            for (let column = x * 2; column <= x * 2 + 1; column++) visit(depth - 1, column, row);
          }
        }
      };
      visit(levels.length - 1, 0, 0);
      return { min, max };
    },
  };
}

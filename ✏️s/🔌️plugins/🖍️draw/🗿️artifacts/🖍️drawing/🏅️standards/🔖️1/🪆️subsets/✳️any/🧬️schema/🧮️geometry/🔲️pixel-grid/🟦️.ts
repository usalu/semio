/** 🔲️ The pixel grid of high zoom and the raster size of pixel preview: one pixel per document unit; twin of the Rust module. */

/** 🔍️ Screen pixels per document unit from which single pixels are worth drawing. */
export const PIXEL_GRID_ZOOM = 8;
export const PIXEL_GRID_CAPACITY = 2048;

/** 📏️ The whole document coordinates between `low` and `high`, none below the grid zoom. */
export function pixelGridLines(low: number, high: number, zoom: number): readonly number[] {
  if (!(zoom >= PIXEL_GRID_ZOOM) || !(high >= low) || !Number.isFinite(high - low)) return [];
  const first = Math.ceil(low);
  const count = Math.min(PIXEL_GRID_CAPACITY, Math.floor(high) - first + 1);
  return Array.from({ length: Math.max(0, count) }, (_, at) => first + at);
}

/** 🖼️ `[left, top, width, height]` of the pixels covering a box of `[left, top, right, bottom]`; `null` above `maximumPixels`. */
export function pixelPreviewFrame([left, top, right, bottom]: readonly [number, number, number, number], maximumPixels: number): readonly [number, number, number, number] | null {
  const x = Math.floor(left), y = Math.floor(top);
  const width = Math.max(1, Math.ceil(right) - x), height = Math.max(1, Math.ceil(bottom) - y);
  return width * height <= maximumPixels ? [x, y, width, height] : null;
}

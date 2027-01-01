/** 🔎️ A small preview of an image asset at bounded cost; twin of the Rust module. */

/** 📐️ The longest preview edge a picker asks for. */
export const THUMBNAIL_EDGE = 48;
/** 🚧️ The longest preview edge that is made. */
export const THUMBNAIL_EDGE_LIMIT = 256;
/** 🚧️ The most samples one preview pixel reads along each axis. */
export const THUMBNAIL_SAMPLES = 4;

export type Sample = (index: number) => readonly [number, number, number, number];

/** 📐️ The preview size: the source when it already fits, else the longest edge becomes `edge`. */
export function thumbnailSize(width: number, height: number, edge: number): readonly [number, number] | null {
  if (![width, height, edge].every(value => Number.isInteger(value) && value > 0) || edge > THUMBNAIL_EDGE_LIMIT) return null;
  const longest = Math.max(width, height);
  if (longest <= edge) return [width, height];
  const side = (length: number): number => Math.max(1, Math.floor((length * edge + Math.floor(longest / 2)) / longest));
  return [side(width), side(height)];
}

function span(at: number, length: number, parts: number): number[] {
  const start = Math.floor((at * length) / parts);
  const size = Math.floor(((at + 1) * length) / parts) - start;
  const count = Math.min(size, THUMBNAIL_SAMPLES);
  return Array.from({ length: count }, (_, index) => start + Math.floor(((2 * index + 1) * size) / (2 * count)));
}

/** 🔎️ Straight-alpha RGBA rows of the preview, averaged in premultiplied space. */
export function thumbnail(width: number, height: number, edge: number, sample: Sample): { readonly width: number; readonly height: number; readonly pixels: Uint8Array } | null {
  const size = thumbnailSize(width, height, edge);
  if (!size || !Number.isSafeInteger(width * height)) return null;
  const [columns, rows] = size;
  const pixels = new Uint8Array(columns * rows * 4);
  const columnSamples = Array.from({ length: columns }, (_, column) => span(column, width, columns));
  let at = 0;
  for (let row = 0; row < rows; row += 1) {
    const rowSamples = span(row, height, rows);
    for (const samples of columnSamples) {
      const sums = [0, 0, 0];
      let alpha = 0;
      let count = 0;
      for (const y of rowSamples) {
        for (const x of samples) {
          const pixel = sample(y * width + x);
          for (let channel = 0; channel < 3; channel += 1) sums[channel]! += pixel[channel]! * pixel[3];
          alpha += pixel[3];
          count += 1;
        }
      }
      for (const sum of sums) pixels[at++] = alpha === 0 ? 0 : Math.floor((sum + Math.floor(alpha / 2)) / alpha);
      pixels[at++] = Math.floor((alpha + Math.floor(count / 2)) / count);
    }
  }
  return { width: columns, height: rows, pixels };
}

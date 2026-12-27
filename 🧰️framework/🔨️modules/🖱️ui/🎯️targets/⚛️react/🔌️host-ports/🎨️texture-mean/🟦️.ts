/**
 * 🎨️ The one colour a vector drawing shows for a textured primitive: the mean of the texture in linear light, weighted by
 * the area its triangles cover in texture space and by alpha. Twin of the native `texture_mean` kernel.
 * @see https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#samplers
 */

export type TextureWrap = "repeat" | "clamp" | "mirror";

/** 🖼️ Straight-alpha sRGB texels, four bytes each, top row first. */
export interface TexturePixels {
  readonly width: number;
  readonly height: number;
  readonly data: ArrayLike<number>;
}

/** 📏️ Larger textures are box filtered to this many cells per side, which keeps their mean. */
export const TEXTURE_CELLS = 256;
/** ✂️ Samples across each texel row a triangle covers. */
const SLICES = 4;
/** ⏱️ Texel rows of one bounded step. */
const ROWS = 32;

const LINEAR = Float64Array.from({ length: 256 }, (_, byte) => {
  const channel = byte / 255;
  return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
});

const modulo = (value: number, size: number): number => value - Math.floor(value / size) * size;

function index(value: number, size: number, wrap: TextureWrap): number {
  if (wrap === "clamp") return Math.min(size - 1, Math.max(0, value));
  if (wrap === "repeat") return modulo(value, size);
  const folded = modulo(value, 2 * size);
  return folded < size ? folded : 2 * size - 1 - folded;
}

/** 🧮️ Sums a textured primitive triangle by triangle. */
export class TextureMean {
  private readonly columns: number;
  private readonly rows: number;
  private readonly wrapU: TextureWrap;
  private readonly wrapV: TextureWrap;
  private readonly sums: Float64Array;
  private readonly covered = [0, 0, 0, 0];
  private readonly sampled = [0, 0, 0, 0];
  private area = 0;

  private constructor(
    columns: number,
    rows: number,
    wrapU: TextureWrap,
    wrapV: TextureWrap,
    /** ➕️ Per row `columns + 1` running sums of premultiplied linear red, green, blue and alpha. */
    sums: Float64Array,
  ) { this.columns = columns; this.rows = rows; this.wrapU = wrapU; this.wrapV = wrapV; this.sums = sums; }

  /** 🏗️ Reduces a texture, yielding every few rows. */
  static *prepare({ width, height, data }: TexturePixels, wrapU: TextureWrap, wrapV: TextureWrap): Generator<void, TextureMean> {
    const columns = Math.min(width, TEXTURE_CELLS), rows = Math.min(height, TEXTURE_CELLS), stride = 4 * (columns + 1);
    const sums = new Float64Array(stride * rows), counts = new Float64Array(columns * rows);
    for (let y = 0; y < height; y++) {
      const row = Math.floor((y * rows) / height);
      for (let x = 0; x < width; x++) {
        const column = Math.floor((x * columns) / width), from = 4 * (y * width + x), to = row * stride + 4 * (column + 1), alpha = data[from + 3]! / 255;
        for (let channel = 0; channel < 3; channel++) sums[to + channel]! += LINEAR[data[from + channel]!]! * alpha;
        sums[to + 3]! += alpha;
        counts[row * columns + column]!++;
      }
      if (y % ROWS === ROWS - 1) yield;
    }
    for (let row = 0; row < rows; row++) {
      for (let column = 0; column < columns; column++) {
        const at = row * stride + 4 * (column + 1), count = counts[row * columns + column]!;
        for (let channel = 0; channel < 4; channel++) sums[at + channel] = sums[at + channel]! / count + sums[at - 4 + channel]!;
      }
      if (row % ROWS === ROWS - 1) yield;
    }
    return new TextureMean(columns, rows, wrapU, wrapV, sums);
  }

  /** ∫️ The integral of one channel over `[0, x]` of a row, under the horizontal wrap. */
  private integral(row: number, x: number, channel: number): number {
    const { columns, sums } = this, base = row * 4 * (columns + 1) + channel;
    const inside = (at: number) => {
      const column = Math.min(columns - 1, Math.floor(at)), low = sums[base + 4 * column]!;
      return low + (at - column) * (sums[base + 4 * column + 4]! - low);
    };
    const total = sums[base + 4 * columns]!;
    if (this.wrapU === "clamp") {
      if (x < 0) return x * sums[base + 4]!;
      return x > columns ? total + (x - columns) * (total - sums[base + 4 * columns - 4]!) : inside(x);
    }
    if (this.wrapU === "repeat") {
      const turns = Math.floor(x / columns);
      return turns * total + inside(x - turns * columns);
    }
    const turns = Math.floor(x / (2 * columns)), rest = x - turns * 2 * columns;
    return turns * 2 * total + (rest <= columns ? inside(rest) : 2 * total - inside(2 * columns - rest));
  }

  /** 🔺️ Adds one triangle given by its three texture coordinates. */
  add(au: number, av: number, bu: number, bv: number, cu: number, cv: number): void {
    const { columns, rows } = this;
    let x0 = au * columns, y0 = av * rows, x1 = bu * columns, y1 = bv * rows, x2 = cu * columns, y2 = cv * rows;
    if (!Number.isFinite(x0 + y0 + x1 + y1 + x2 + y2)) return;
    const column = index(Math.floor((x0 + x1 + x2) / 3), columns, this.wrapU), line = index(Math.floor((y0 + y1 + y2) / 3), rows, this.wrapV);
    const cell = line * 4 * (columns + 1) + 4 * column;
    for (let channel = 0; channel < 4; channel++) this.sampled[channel]! += this.sums[cell + 4 + channel]! - this.sums[cell + channel]!;
    if (y1 < y0) [x0, y0, x1, y1] = [x1, y1, x0, y0];
    if (y2 < y0) [x0, y0, x2, y2] = [x2, y2, x0, y0];
    if (y2 < y1) [x1, y1, x2, y2] = [x2, y2, x1, y1];
    if (!(y2 > y0)) return;
    const even = y2 - y0 > SLICES * rows ? SLICES * rows : 0;
    let start = y0;
    for (let step = 1; start < y2; step++) {
      let end = even ? (step >= even ? y2 : y0 + ((y2 - y0) * step) / even) : Math.min(y2, Math.floor(start) + 1);
      if (!even && y1 > start && y1 < end) end = y1;
      const height = (end - start) / SLICES;
      for (let slice = 0; slice < SLICES; slice++) {
        const y = start + (slice + 0.5) * height;
        const long = x0 + ((x2 - x0) * (y - y0)) / (y2 - y0);
        const short = y < y1 ? x0 + ((x1 - x0) * (y - y0)) / (y1 - y0) : x1 + ((x2 - x1) * (y - y1)) / (y2 - y1);
        const left = Math.min(long, short), right = Math.max(long, short);
        if (!(right > left)) continue;
        const row = index(Math.floor(y), rows, this.wrapV);
        for (let channel = 0; channel < 4; channel++) this.covered[channel]! += (this.integral(row, right, channel) - this.integral(row, left, channel)) * height;
        this.area += (right - left) * height;
      }
      start = end;
    }
  }

  /** 🎯️ The mean linear colour; triangles without any area in texture space, as of a palette, count their centres. Nothing when transparent. */
  mean(): [number, number, number] | undefined {
    const [red, green, blue, alpha] = (this.area > 0 ? this.covered : this.sampled) as [number, number, number, number];
    return alpha > 0 ? [red / alpha, green / alpha, blue / alpha] : undefined;
  }
}

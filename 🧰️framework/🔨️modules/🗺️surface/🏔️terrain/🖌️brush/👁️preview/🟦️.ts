/** 👁️ The heights a raise-lower, smooth or level stroke will produce, computed stamp by stamp without editing the document. Native twin: {@link ./🦀️.rs}; the real edit is the GIS terrain `📐️elevation-edit` inference. */
export type TerrainPreviewBrush = { readonly operation: string; readonly radius: number; readonly value: number };
type Sample = readonly [column: number, row: number];
type Operation = "raise-lower" | "smooth" | "level";

const missingAt = (hex: string | undefined, ordinal: number): boolean =>
  hex !== undefined && (parseInt(hex.slice(2 * (ordinal >> 3), 2 * (ordinal >> 3) + 2), 16) & (1 << (ordinal % 8))) !== 0;

const ratio = (numerator: number, denominator: number): number =>
  Math.floor((Math.abs(numerator) + Math.floor(denominator / 2)) / denominator) * Math.sign(numerator);

export class TerrainStrokePreview {
  /** 🗺️ South-first row-major millimetres. */
  readonly heights: Int32Array;
  private applied = 0;
  private last: Sample;
  private readonly width: number;
  private readonly missing: string | undefined;
  private readonly operation: Operation;
  private readonly radius: number;
  private readonly value: number;

  private constructor(heights: Int32Array, width: number, missing: string | undefined, operation: Operation, radius: number, value: number, first: Sample) {
    this.heights = heights;
    this.width = width;
    this.missing = missing;
    this.operation = operation;
    this.radius = radius;
    this.value = value;
    this.last = first;
  }

  /** 🎟️ `brush.value` is the authored action value: metres, or percent for smoothing. */
  static create(heights: ArrayLike<number>, width: number, missing: string | undefined, { operation, radius, value }: TerrainPreviewBrush, first: Sample): TerrainStrokePreview | undefined {
    if (operation !== "raise-lower" && operation !== "smooth" && operation !== "level") return undefined;
    const anchor = first[1] * width + first[0];
    if (first[0] >= width || anchor >= heights.length || (operation === "level" && missingAt(missing, anchor))) return undefined;
    const amount = operation === "level" ? heights[anchor]! : operation === "smooth" ? value : Math.round(value * 1000);
    return new TerrainStrokePreview(Int32Array.from(heights), width, missing, operation, radius, amount, first);
  }

  /** 🖌️ Stamps the samples not seen yet and returns the ordinals whose height changed. */
  follow(samples: readonly Sample[]): number[] {
    const changed = new Set<number>();
    const spacing = Math.max(1, Math.floor((this.radius + 1) / 2));
    for (; this.applied < samples.length; this.applied += 1) {
      const to = samples[this.applied]!;
      const from = this.last;
      this.last = to;
      if (this.applied === 0) {
        this.stamp(to, changed);
        continue;
      }
      const steps = Math.ceil(Math.max(Math.abs(to[0] - from[0]), Math.abs(to[1] - from[1])) / spacing);
      for (let step = 1; step <= steps; step += 1) {
        const at = (axis: 0 | 1): number => Math.floor((from[axis] * (steps - step) + to[axis] * step + Math.floor(steps / 2)) / steps);
        this.stamp([at(0), at(1)], changed);
      }
    }
    return [...changed];
  }

  private stamp([column, row]: Sample, changed: Set<number>): void {
    const { heights, width, radius } = this;
    const height = heights.length / width;
    const limit = (radius + 1) * (radius + 1);
    const west = Math.max(0, column - radius);
    const east = Math.min(width, column + radius + 1);
    const south = Math.max(0, row - radius);
    const north = Math.min(height, row + radius + 1);
    const left = Math.max(0, west - 1);
    const right = Math.min(width, east + 1);
    const bottom = Math.max(0, south - 1);
    const top = Math.min(height, north + 1);
    const window: number[] = [];
    if (this.operation === "smooth") {
      for (let y = bottom; y < top; y += 1) for (let x = left; x < right; x += 1) window.push(heights[y * width + x]!);
    }
    for (let y = south; y < north; y += 1) {
      for (let x = west; x < east; x += 1) {
        const ordinal = y * width + x;
        const weight = limit - (x - column) ** 2 - (y - row) ** 2;
        if (weight <= 0 || missingAt(this.missing, ordinal)) continue;
        const current = heights[ordinal]!;
        let next = this.value;
        if (this.operation === "raise-lower") next = current + ratio(this.value * weight, limit);
        else if (this.operation === "smooth") {
          let sum = 0;
          let count = 0;
          for (let ny = Math.max(bottom, y - 1); ny < Math.min(top, y + 2); ny += 1) {
            for (let nx = Math.max(left, x - 1); nx < Math.min(right, x + 2); nx += 1) {
              if (missingAt(this.missing, ny * width + nx)) continue;
              sum += window[(ny - bottom) * (right - left) + nx - left]!;
              count += 1;
            }
          }
          next = current + ratio((sum - count * current) * this.value * weight, count * limit * 100);
        }
        if (next === current) continue;
        heights[ordinal] = next;
        changed.add(ordinal);
      }
    }
  }
}

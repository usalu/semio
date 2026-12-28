/** 🎨️ Straight RGBA8 to at most 256 colours as a resumable job: the exact palette when it fits, else median cut over a 6-bit histogram with optional Floyd-Steinberg dithering; twin of the Rust module. */

import { PAGE_BYTES, Pages } from "../../📄️pages/🟦️.ts";

export const GIF_MAXIMUM_PIXELS = 16_777_216;
/** 📏️ Widest and tallest image the quantiser takes, so that eight rows fit one band. */
export const GIF_MAXIMUM_SIDE = 16_384;
/** 🎞️ Most bytes one `pushRows` band holds. */
export const GIF_MAXIMUM_BAND_BYTES = PAGE_BYTES;
/** ⏱️ Most pixels one `advance` call works through. */
export const GIF_MAXIMUM_TURN = 65_536;
const TRANSPARENT = 0xffffffff;

export interface GifQuantizeOptions {
  /** Palette entries including the transparent one, 2 to 256. */
  readonly colours?: number;
  readonly dither?: boolean;
  /** Alpha below this is transparent; other partial alpha is composited over `matte`. */
  readonly alphaThreshold?: number;
  readonly matte?: readonly [number, number, number];
}

export interface GifIndexedImage {
  readonly width: number;
  readonly height: number;
  /** Three bytes per entry. */
  readonly palette: Uint8Array;
  readonly indices: Pages<Uint8Array>;
  readonly transparentIndex: number | null;
  /** Every opaque pixel kept its colour. */
  readonly exact: boolean;
}

export type GifQuantizeRefusal = "extent" | "band" | "colours";
export interface GifQuantizeProgress { readonly completed: number; readonly total: number; readonly done: boolean; readonly cancelled: boolean }

export class GifQuantizeError extends RangeError {
  readonly refusal: GifQuantizeRefusal;
  constructor(refusal: GifQuantizeRefusal) {
    super(refusal);
    this.refusal = refusal;
  }
}

const BINS = 1 << 18;
interface Box { readonly bins: Uint32Array; readonly count: number; readonly range: number; readonly shift: number }

/** 🧮️ The largest size in bytes of every buffer a quantiser job holds; image-sized arrays are pages. */
export const GIF_QUANTIZE_BUFFERS = {
  page: PAGE_BYTES,
  band: GIF_MAXIMUM_BAND_BYTES,
  counts: BINS * 4,
  sums: BINS * 4,
  nearest: BINS * 2,
  boxBins: BINS * 4,
  ditherRow: (GIF_MAXIMUM_SIDE + 2) * 3 * 4,
  palette: 256 * 3,
} as const;

/**
 * 📤️ Push the rows in bands, then advance until done. Work is counted in pixels per pass. Working memory is at most 4 bytes per pixel plus 8 MiB, in
 * pages of at most 1 MiB: one `advance` releases at most one page, or splits one box, or works through at most 65536 pixels.
 */
export class GifQuantizeJob {
  private phase: "receive" | "plan" | "split" | "map" | "release" | "done" = "receive";
  private at = 0;
  private rows = 0;
  private completed = 0;
  private readonly total: number;
  private readonly width: number;
  private readonly height: number;
  private readonly colours: number;
  private readonly dither: boolean;
  private readonly threshold: number;
  private readonly matte: readonly [number, number, number];
  private readonly flat: Pages<Uint32Array>;
  private seen: Map<number, number> | null = new Map();
  private exact = false;
  private transparent = false;
  private counts = new Uint32Array(BINS);
  private sums = [new Uint32Array(BINS), new Uint32Array(BINS), new Uint32Array(BINS)];
  private boxes: Box[] = [];
  private palette = new Uint8Array(0);
  private readonly indices: Pages<Uint8Array>;
  private nearest = new Int16Array(0);
  private errors = new Int32Array(0);
  private below = new Int32Array(0);
  private readonly trash: ArrayBufferView[] = [];
  private output: GifIndexedImage | null = null;
  private cancelled = false;

  constructor(width: number, height: number, options: GifQuantizeOptions = {}) {
    if (!Number.isInteger(width) || !Number.isInteger(height) || width < 1 || height < 1 || width > GIF_MAXIMUM_SIDE || height > GIF_MAXIMUM_SIDE || width * height > GIF_MAXIMUM_PIXELS) throw new GifQuantizeError("extent");
    this.colours = options.colours ?? 256;
    if (!Number.isInteger(this.colours) || this.colours < 2 || this.colours > 256) throw new GifQuantizeError("colours");
    this.width = width;
    this.height = height;
    this.dither = options.dither ?? false;
    this.threshold = options.alphaThreshold ?? 128;
    this.matte = options.matte ?? [255, 255, 255];
    this.flat = new Pages(Uint32Array, width * height);
    this.indices = new Pages(Uint8Array, width * height);
    this.total = width * height * 2 + 256;
  }

  /** 🛑️ Stops the job; further `advance` calls release one page each until `released`. */
  cancel(): void {
    this.cancelled = true;
    this.seen = this.output = null;
    this.flat.discard(this.trash);
    this.indices.discard(this.trash);
    this.drop();
    this.trash.push(...this.boxes.map((box) => box.bins));
    this.boxes = [];
  }

  private drop(): void {
    if (this.counts.length) this.trash.push(this.counts, ...this.sums);
    this.counts = new Uint32Array(0);
    this.sums = [];
  }

  released(): boolean { return this.trash.length === 0; }

  progress(): GifQuantizeProgress {
    return { completed: this.completed, total: this.total, done: this.phase === "done" && !this.cancelled, cancelled: this.cancelled };
  }

  receivedRows(): number { return this.rows; }

  result(): GifIndexedImage | null { return this.cancelled ? null : this.output; }

  /**
   * 📥️ Copies the next packed RGBA8 rows into the job, already composited. A band holds at most 1 MiB, starts at `receivedRows()` and, unless it
   * ends the image, holds a multiple of eight rows. It allocates at most one page.
   */
  pushRows(band: Uint8Array, firstRow: number): void {
    const stride = this.width * 4, rows = band.length / stride;
    if (this.cancelled || this.phase !== "receive" || firstRow !== this.rows || !Number.isInteger(rows) || rows < 1 || band.length > GIF_MAXIMUM_BAND_BYTES || firstRow + rows > this.height || (rows % 8 !== 0 && firstRow + rows !== this.height)) throw new GifQuantizeError("band");
    const flat = this.flat, matte = this.matte, [reds, greens, blues] = this.sums;
    for (let i = 0, at = firstRow * this.width; i < band.length; i += 4, at++) {
      if ((at & flat.mask) === 0) flat.grow();
      const alpha = band[i + 3]!;
      if (alpha < this.threshold) {
        flat.held[at >>> flat.shift]![at & flat.mask] = TRANSPARENT;
        this.transparent = true;
        continue;
      }
      const r = Math.floor((band[i]! * alpha + matte[0] * (255 - alpha) + 127) / 255);
      const g = Math.floor((band[i + 1]! * alpha + matte[1] * (255 - alpha) + 127) / 255);
      const b = Math.floor((band[i + 2]! * alpha + matte[2] * (255 - alpha) + 127) / 255);
      const colour = (r << 16) | (g << 8) | b;
      const bin = ((r >> 2) << 12) | ((g >> 2) << 6) | (b >> 2);
      flat.held[at >>> flat.shift]![at & flat.mask] = colour;
      this.counts[bin]!++;
      reds![bin]! += r;
      greens![bin]! += g;
      blues![bin]! += b;
      if (this.seen && !this.seen.has(colour)) {
        if (this.seen.size === this.colours) this.seen = null;
        else this.seen.set(colour, this.seen.size);
      }
    }
    this.rows += rows;
    this.completed += rows * this.width;
    if (this.rows === this.height) this.phase = "plan";
  }

  advance(maximum: number): GifQuantizeProgress {
    if (this.trash.length) {
      this.trash.pop();
      if (!this.trash.length && this.phase === "release") this.complete();
      return this.progress();
    }
    if (this.cancelled) return this.progress();
    const budget = Math.min(maximum, GIF_MAXIMUM_TURN);
    if (budget <= 0) return this.progress();
    if (this.phase === "plan") this.plan();
    else if (this.phase === "split") {
      this.split();
      this.completed = Math.min(this.total - 1, this.completed + 1);
    } else if (this.phase === "map") this.completed = Math.min(this.total - 1, this.completed + this.map(budget));
    if ((this.phase as string) === "release" && !this.trash.length) this.complete();
    return this.progress();
  }

  private complete(): void {
    this.phase = "done";
    this.completed = this.total;
  }

  private plan(): void {
    const offset = this.transparent ? 1 : 0;
    if (this.seen && this.seen.size + offset <= this.colours) {
      this.exact = true;
      this.palette = new Uint8Array((this.seen.size + offset) * 3);
      for (const [colour, index] of this.seen) this.palette.set([colour >> 16, (colour >> 8) & 255, colour & 255], (index + offset) * 3);
      this.phase = "map";
      return;
    }
    this.seen = null;
    let used = 0;
    for (let bin = 0; bin < BINS; bin++) if (this.counts[bin]) used++;
    const bins = new Uint32Array(used);
    for (let bin = 0, at = 0; bin < BINS; bin++) if (this.counts[bin]) bins[at++] = bin;
    this.boxes = [this.box(bins)];
    this.phase = "split";
  }

  private box(bins: Uint32Array): Box {
    let count = 0, range = 0, shift = 6;
    for (const bin of bins) count += this.counts[bin]!;
    for (const candidate of [6, 12, 0]) {
      let low = 63, high = 0;
      for (const bin of bins) {
        const value = (bin >> candidate) & 63;
        low = Math.min(low, value);
        high = Math.max(high, value);
      }
      if (high - low > range) {
        range = high - low;
        shift = candidate;
      }
    }
    return { bins, count, range, shift };
  }

  /** ✂️ Halves the box with the most pixels times spread at its weighted median. */
  private split(): void {
    const offset = this.transparent ? 1 : 0;
    let chosen = -1, most = 0;
    this.boxes.forEach((box, index) => {
      if (box.count * box.range > most) {
        most = box.count * box.range;
        chosen = index;
      }
    });
    if (this.boxes.length + offset >= this.colours || chosen < 0) {
      this.finishPalette(offset);
      return;
    }
    const { bins, count, shift } = this.boxes[chosen]!;
    const key = (bin: number) => (bin >> shift) & 63;
    const sizes = new Uint32Array(64), weights = new Float64Array(64);
    for (const bin of bins) {
      sizes[key(bin)]!++;
      weights[key(bin)]! += this.counts[bin]!;
    }
    let first = -1;
    for (let value = 0, cut = 0, seen = 0; value < 64 && first < 0; value++) {
      if (!sizes[value]) continue;
      if ((seen + weights[value]!) * 2 < count && cut + sizes[value]! < bins.length) {
        seen += weights[value]!;
        cut += sizes[value]!;
        continue;
      }
      for (const bin of bins) {
        if (key(bin) !== value) continue;
        if (cut === bins.length - 1 || seen * 2 >= count) {
          first = bin;
          break;
        }
        seen += this.counts[bin]!;
        cut++;
      }
    }
    const below = (bin: number) => key(bin) < key(first) || (key(bin) === key(first) && bin < first);
    let size = 0;
    for (const bin of bins) if (below(bin)) size++;
    const low = new Uint32Array(size), high = new Uint32Array(bins.length - size);
    for (let i = 0, l = 0, h = 0; i < bins.length; i++) {
      const bin = bins[i]!;
      if (below(bin)) low[l++] = bin;
      else high[h++] = bin;
    }
    this.boxes[chosen] = this.box(low);
    this.boxes.push(this.box(high));
    this.trash.push(bins);
  }

  private finishPalette(offset: number): void {
    this.palette = new Uint8Array((this.boxes.length + offset) * 3);
    this.boxes.forEach((box, index) => {
      for (let c = 0; c < 3; c++) {
        let sum = 0;
        for (const bin of box.bins) sum += this.sums[c]![bin]!;
        this.palette[(index + offset) * 3 + c] = Math.floor((sum + Math.floor(box.count / 2)) / box.count);
      }
      this.trash.push(box.bins);
    });
    this.boxes = [];
    this.nearest = new Int16Array(BINS).fill(-1);
    if (this.dither) {
      this.errors = new Int32Array((this.width + 2) * 3);
      this.below = new Int32Array((this.width + 2) * 3);
    }
    this.phase = "map";
  }

  private closest(bin: number): number {
    let found = this.nearest[bin]!;
    if (found >= 0) return found;
    const r = ((bin >> 12) << 2) + 2, g = (((bin >> 6) & 63) << 2) + 2, b = ((bin & 63) << 2) + 2;
    let least = Infinity;
    for (let index = this.transparent ? 1 : 0; index * 3 < this.palette.length; index++) {
      const distance = (this.palette[index * 3]! - r) ** 2 + (this.palette[index * 3 + 1]! - g) ** 2 + (this.palette[index * 3 + 2]! - b) ** 2;
      if (distance < least) {
        least = distance;
        found = index;
      }
    }
    this.nearest[bin] = found;
    return found;
  }

  private map(budget: number): number {
    const flat = this.flat, indices = this.indices, width = this.width, offset = this.transparent ? 1 : 0;
    const from = this.at, to = Math.min(flat.length, from + budget);
    let input = flat.held[0]!, out = indices.held[indices.held.length - 1]!;
    for (let i = from; i < to; i++) {
      if ((i & indices.mask) === 0) {
        indices.grow();
        out = indices.held[indices.held.length - 1]!;
      }
      const colour = input[i & flat.mask]!, x = i % width;
      if (colour === TRANSPARENT) out[i & indices.mask] = 0;
      else if (this.exact) out[i & indices.mask] = this.seen!.get(colour)! + offset;
      else {
        let bin = 0;
        const wanted = [colour >> 16, (colour >> 8) & 255, colour & 255];
        for (let c = 0; c < 3; c++) {
          if (this.dither) wanted[c] = Math.max(0, Math.min(255, wanted[c]! + ((this.errors[(x + 1) * 3 + c]! + 8) >> 4)));
          bin = (bin << 6) | (wanted[c]! >> 2);
        }
        const index = this.closest(bin);
        out[i & indices.mask] = index;
        if (this.dither) {
          for (let c = 0; c < 3; c++) {
            const error = wanted[c]! - this.palette[index * 3 + c]!;
            this.errors[(x + 2) * 3 + c]! += error * 7;
            this.below[x * 3 + c]! += error * 3;
            this.below[(x + 1) * 3 + c]! += error * 5;
            this.below[(x + 2) * 3 + c]! += error;
          }
        }
      }
      if (this.dither && !this.exact && x === width - 1) {
        [this.errors, this.below] = [this.below, this.errors];
        this.below.fill(0);
      }
      if (((i + 1) & flat.mask) === 0) {
        this.trash.push(flat.popFront()!);
        input = flat.held[0]!;
      }
    }
    this.at = to;
    if (to === flat.length) {
      this.output = { width, height: this.height, palette: this.palette, indices, transparentIndex: this.transparent ? 0 : null, exact: this.exact };
      flat.discard(this.trash);
      this.drop();
      this.seen = null;
      this.phase = "release";
    }
    return to - from;
  }
}

/** 🎨️ Quantises in one call; callers that must stay responsive drive [`GifQuantizeJob`] instead. */
export function quantizeGif(rgba: Uint8Array, width: number, height: number, options: GifQuantizeOptions = {}): GifIndexedImage {
  const job = new GifQuantizeJob(width, height, options);
  if (rgba.length !== width * height * 4) throw new GifQuantizeError("band");
  const rows = Math.max(8, Math.floor(GIF_MAXIMUM_BAND_BYTES / (width * 4)) & ~7);
  for (let row = 0; row < height; row += rows) job.pushRows(rgba.subarray(row * width * 4, Math.min(height, row + rows) * width * 4), row);
  while (!job.advance(GIF_MAXIMUM_TURN).done) {}
  return job.result()!;
}

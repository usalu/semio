/** 🖼️ Ticket-only TypeScript twin of the resumable sparse-thumbnail fallback. */
import { sampleThumbnailV1, THUMBNAIL_SIDE } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🖼️row-thumbnail/🟦️.ts";

type Cell = readonly [number, number, number, number];
export const SPARSE_THUMBNAIL_ALPHA_CAP = 64;
export const SPARSE_THUMBNAIL_TURN_WORK = 4096;
export type SparseThumbnailProgress = { work: number; scannedPixels: number; completedCells: number; totalCells: number; done: boolean };

/** 🧺️ A transferred, exclusive source remains owned until completion or cancellation. */
export class SparseThumbnailJob {
  private constructor(private source: ArrayBuffer | undefined, private bytes: Uint8Array | undefined, private readonly width: number, private readonly height: number, private readonly columns: number, private readonly rows: number, private readonly cells: Cell[]) {}
  private cell = 0;
  private x = 0;
  private y = 0;
  private best: Cell = [0, 0, 0, 0];
  private started = false;
  private scanned = 0;

  /** 🎟️ Transfers an exclusively owned buffer; invalid inputs are returned without transfer. */
  static begin(source: ArrayBuffer, width: number, height: number): { job: SparseThumbnailJob } | { refused: ArrayBuffer } {
    const long = Math.max(width, height), bytes = width * height * 4;
    if (!(source instanceof ArrayBuffer) || !Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width <= 0 || height <= 0 || !Number.isSafeInteger(bytes) || bytes > source.byteLength || !Number.isSafeInteger(long * (THUMBNAIL_SIDE * 2 + 1))) return { refused: source };
    let owned: ArrayBuffer;
    try { owned = structuredClone(source, { transfer: [source] }); } catch { return { refused: source }; }
    const view = new Uint8Array(owned), baseline = sampleThumbnailV1(view, width, height);
    if (!baseline) return { refused: owned };
    const fit = (side: number) => Math.min(THUMBNAIL_SIDE, Math.max(1, Math.floor((side * THUMBNAIL_SIDE * 2 + long) / (long * 2))));
    return { job: new SparseThumbnailJob(owned, view, width, height, fit(width), fit(height), baseline) };
  }
  get done(): boolean { return this.cell === this.columns * this.rows; }
  /** ⏭️ Inspects at most the budgeted source pixels or skips; incomplete cells stay private. */
  advance(budget: number): SparseThumbnailProgress {
    if (!this.bytes) throw new Error("thumbnail source was returned");
    if (!Number.isSafeInteger(budget) || budget < 0) throw new Error("invalid thumbnail work budget");
    let work = 0; const limit = Math.min(budget, SPARSE_THUMBNAIL_TURN_WORK), left = (THUMBNAIL_SIDE - this.columns) >> 1, top = (THUMBNAIL_SIDE - this.rows) >> 1;
    while (work < limit && !this.done) {
      const column = this.cell % this.columns, row = Math.floor(this.cell / this.columns), target = (top + row) * THUMBNAIL_SIDE + left + column;
      if (this.cells[target]![3] !== 0) { this.cell++; this.started = false; work++; continue; }
      const x0 = Math.floor(column * this.width / this.columns), x1 = Math.ceil((column + 1) * this.width / this.columns), y0 = Math.floor(row * this.height / this.rows), y1 = Math.ceil((row + 1) * this.height / this.rows);
      if (!this.started) { this.x = x0; this.y = y0; this.best = [0, 0, 0, 0]; this.started = true; }
      const at = (this.y * this.width + this.x) * 4, alpha = this.bytes[at + 3]!; this.scanned++; work++;
      if (alpha > this.best[3]) this.best = [this.bytes[at]!, this.bytes[at + 1]!, this.bytes[at + 2]!, alpha];
      this.x++; if (this.x === x1) { this.x = x0; this.y++; }
      if (this.y === y1) { if (this.best[3]) this.cells[target] = [this.best[0], this.best[1], this.best[2], Math.min(this.best[3], SPARSE_THUMBNAIL_ALPHA_CAP)]; this.cell++; this.started = false; }
    }
    return { work, scannedPixels: this.scanned, completedCells: this.cell, totalCells: this.columns * this.rows, done: this.done };
  }
  /** 🎁️ Returns complete cells with the original buffer, without copying pixel data. */
  take(): { cells: readonly Cell[]; source: ArrayBuffer } | undefined { if (!this.done || !this.source) return undefined; const source = this.source; this.source = undefined; this.bytes = undefined; return { cells: this.cells, source }; }
  /** 🛑️ Returns the owned source without publishing the partial thumbnail. */
  cancel(): ArrayBuffer | undefined { const source = this.source; this.source = undefined; this.bytes = undefined; return source; }
}

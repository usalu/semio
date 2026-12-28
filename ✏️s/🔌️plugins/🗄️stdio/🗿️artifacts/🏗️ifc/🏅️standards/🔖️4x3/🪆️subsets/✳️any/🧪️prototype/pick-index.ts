import type { Point } from "./render.ts";

/** 🔎 Index projected faces in painter order while bounding the entries per face. */
export class PreviewPickIndex {
  readonly #width: number;
  readonly #height: number;
  readonly #columns: number;
  readonly #rows: number;
  readonly #bins: (number[] | undefined)[];
  readonly #wide: number[] = [];
  #tileReferences = 0;

  constructor(width: number, height: number, pixelRatio: number) {
    this.#width = width;
    this.#height = height;
    this.#columns = Math.max(1, Math.min(64, Math.ceil(width / (32 * pixelRatio))));
    this.#rows = Math.max(1, Math.min(64, Math.ceil(height / (32 * pixelRatio))));
    this.#bins = new Array(this.#columns * this.#rows);
  }

  #column(x: number): number {
    return Math.max(0, Math.min(this.#columns - 1, Math.floor(x * this.#columns / this.#width)));
  }

  #row(y: number): number {
    return Math.max(0, Math.min(this.#rows - 1, Math.floor(y * this.#rows / this.#height)));
  }

  add(index: number, [a, b, c]: [Point, Point, Point]): void {
    const left = Math.min(a[0], b[0], c[0]), right = Math.max(a[0], b[0], c[0]);
    const top = Math.min(a[1], b[1], c[1]), bottom = Math.max(a[1], b[1], c[1]);
    if (right < 0 || bottom < 0 || left >= this.#width || top >= this.#height) return;
    const minColumn = this.#column(left), maxColumn = this.#column(right);
    const minRow = this.#row(top), maxRow = this.#row(bottom);
    const tiles = (maxColumn - minColumn + 1) * (maxRow - minRow + 1);
    if (tiles > 16 || this.#tileReferences + tiles > 1_048_576) {
      this.#wide.push(index);
      return;
    }
    this.#tileReferences += tiles;
    for (let row = minRow; row <= maxRow; row++) {
      const start = row * this.#columns;
      for (let column = minColumn; column <= maxColumn; column++) {
        (this.#bins[start + column] ??= []).push(index);
      }
    }
  }

  *candidates(x: number, y: number): Generator<number> {
    if (!(x >= 0 && x < this.#width && y >= 0 && y < this.#height)) return;
    const tile = this.#bins[this.#row(y) * this.#columns + this.#column(x)];
    let local = (tile?.length ?? 0) - 1, wide = this.#wide.length - 1;
    while (local >= 0 && wide >= 0) {
      if (tile![local]! > this.#wide[wide]!) yield tile![local--]!;
      else yield this.#wide[wide--]!;
    }
    while (local >= 0) yield tile![local--]!;
    while (wide >= 0) yield this.#wide[wide--]!;
  }
}

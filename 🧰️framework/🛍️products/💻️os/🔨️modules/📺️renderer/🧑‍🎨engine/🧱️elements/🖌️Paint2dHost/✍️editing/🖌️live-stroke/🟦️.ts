/** 🖌️ A brush, eraser or pencil stroke in flight as a layer overlay: every pixel keeps the strongest coverage any segment has
 * laid on it, by the final kernel's rule, so appending a point costs that point's segment and never the path before it. */
import { segmentCoverage } from "../../../../../../../../../🔨️modules/🔲️pixels/🖊️pressure/🟦️.ts";
import type { PixelRect } from "../../../../../../../../../🔨️modules/🔲️pixels/✍️editing/🟦️.ts";

type Point = readonly [number, number];

/** 🎨️ What a covered pixel shows: one colour, or the transparency checkerboard an erased pixel leaves. */
export type LiveInk = { readonly kind: "color"; readonly color: readonly [number, number, number] } | { readonly kind: "checker" };

export type LiveStrokeSpec = {
  readonly width: number;
  readonly height: number;
  readonly size: number;
  readonly hardness: number;
  readonly opacity: number;
  readonly ink: LiveInk;
  readonly selection?: Uint8Array;
};

const CHECKER = 8;

export class LiveStroke {
  private readonly coverage: Uint8Array;
  private last: Point | null = null;
  private left = Infinity;
  private top = Infinity;
  private right = -1;
  private bottom = -1;

  private readonly spec: LiveStrokeSpec;
  private readonly image: Uint8ClampedArray;
  /** 🪟️ `image` receives straight-alpha RGBA of the whole layer and stays zero where the stroke has not been. */
  constructor(spec: LiveStrokeSpec, image: Uint8ClampedArray) {
    this.spec = spec;
    this.image = image;
    this.coverage = new Uint8Array(spec.width * spec.height);
  }

  extend(point: Point): void {
    this.segment(point);
  }

  /** 🧾️ The rectangle of pixels changed since the last call, or `null`. */
  takeChanged(): PixelRect | null {
    if (this.right < 0) return null;
    const rect = { x: this.left, y: this.top, width: this.right - this.left + 1, height: this.bottom - this.top + 1 };
    this.left = this.top = Infinity;
    this.right = this.bottom = -1;
    return rect;
  }

  private segment(point: Point): void {
    const { width, height, size, hardness } = this.spec, reach = size / 2, from = this.last ?? point;
    const pair = this.last ? [this.last, point] : [point];
    this.last = point;
    const minX = Math.max(0, Math.floor(Math.min(from[0], point[0]) - reach)), maxX = Math.min(width - 1, Math.ceil(Math.max(from[0], point[0]) + reach));
    const minY = Math.max(0, Math.floor(Math.min(from[1], point[1]) - reach)), maxY = Math.min(height - 1, Math.ceil(Math.max(from[1], point[1]) + reach));
    for (let y = minY; y <= maxY; y++) {
      for (let x = minX, at = y * width + minX; x <= maxX; x++, at++) {
        const known = this.coverage[at]!;
        if (known === 255) continue;
        const coverage = segmentCoverage(pair, undefined, size, hardness, x + 0.5, y + 0.5, pair.length - 1);
        if (coverage > known) this.cover(x, y, at, coverage);
      }
    }
  }

  private cover(x: number, y: number, at: number, coverage: number): void {
    const { opacity, ink, selection } = this.spec;
    this.coverage[at] = coverage;
    const alpha = (coverage / 255) * opacity * ((selection ? selection[at]! : 255) / 255);
    const [red, green, blue] = ink.kind === "color" ? ink.color : (x % (2 * CHECKER) < CHECKER) === (y % (2 * CHECKER) < CHECKER) ? [204, 204, 204] : [255, 255, 255];
    const to = at * 4;
    this.image[to] = red!;
    this.image[to + 1] = green!;
    this.image[to + 2] = blue!;
    this.image[to + 3] = Math.round(alpha * 255);
    this.left = Math.min(this.left, x);
    this.top = Math.min(this.top, y);
    this.right = Math.max(this.right, x);
    this.bottom = Math.max(this.bottom, y);
  }
}

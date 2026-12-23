/** 🎭️ Quick mask, the TypeScript twin of `🦀️.rs`: a stroke pulls the coverage of a selection toward its `alpha` (255 selects,
 * 0 deselects). Neighbourhood zero: the tiles of the stroke are independent. */
import { coverTiles, type CoverRect } from "../🧭️tile-cover/🟦️.ts";
import { strokeBounds, type PixelAlphaBrush, type PixelPoint } from "../✍️editing/🟦️.ts";
import { segmentCoverage } from "../🖊️pressure/🟦️.ts";

export const MAXIMUM_POINTS = 131_072;
export type QuickMaskStroke = Omit<PixelAlphaBrush, "pen"> & { points: readonly PixelPoint[] };
export type CoverageSpan = { start: number; length: number; coverage: number };

function check(stroke: QuickMaskStroke): void {
  const within = (value: number, low: number, high: number) => value >= low && value <= high;
  const fits = within(stroke.size, 0.1, 4096) && within(stroke.opacity, 0, 1) && within(stroke.hardness, 0, 1) && Number.isInteger(stroke.alpha) && within(stroke.alpha, 0, 255);
  if (!fits || stroke.points.length < 1 || stroke.points.length > MAXIMUM_POINTS || !stroke.points.every(point => point.every(Number.isFinite))) throw new RangeError("stroke");
}
const segment = (points: readonly PixelPoint[], index: number, size: number, width: number, height: number) => strokeBounds(points.slice(Math.max(0, index - 1), index + 1), size, width, height);
const meets = (left: CoverRect, right: CoverRect) => left.x < right.x + right.width && right.x < left.x + left.width && left.y < right.y + right.height && right.y < left.y + left.height;

/** 🧭️ The tiles the stroke can change, row major. */
export function quickMaskTiles(stroke: QuickMaskStroke, width: number, height: number): CoverRect[] {
  check(stroke);
  return coverTiles(stroke.points.flatMap((_, index) => segment(stroke.points, index, stroke.size, width, height) ?? []), width, height);
}

/** 🖌️ Paints the stroke into `window`, the coverage of `rect` of a `width × height` image; answers whether a byte changed. */
export function paintQuickMask(window: Uint8Array, rect: CoverRect, width: number, height: number, stroke: QuickMaskStroke): boolean {
  check(stroke);
  if (window.length !== rect.width * rect.height) throw new RangeError("samples");
  const near = stroke.points.flatMap((_, index) => {
    const bounds = segment(stroke.points, index, stroke.size, width, height);
    return bounds && meets(bounds, rect) ? [index] : [];
  });
  let changed = false;
  for (let at = 0; at < window.length; at++) {
    const x = rect.x + (at % rect.width) + 0.5, y = rect.y + Math.floor(at / rect.width) + 0.5;
    let amount = 0;
    for (const index of near) amount = Math.max(amount, segmentCoverage(stroke.points, undefined, stroke.size, stroke.hardness, x, y, index));
    const weight = (amount / 255) * stroke.opacity;
    if (weight <= 0) continue;
    const next = Math.round(Math.max(0, Math.min(255, window[at]! + (stroke.alpha - window[at]!) * weight)));
    changed ||= next !== window[at];
    window[at] = next;
  }
  return changed;
}

/** 🎯️ The coverage of `rect` of an image `width` pixels wide; without a selection every pixel is selected. */
export function coveragePlane(selection: readonly CoverageSpan[] | null, width: number, rect: CoverRect): Uint8Array {
  const plane = new Uint8Array(rect.width * rect.height);
  if (selection === null) return plane.fill(255);
  for (let row = 0; row < rect.height; row++) {
    const low = (rect.y + row) * width + rect.x, high = low + rect.width;
    for (const span of selection) {
      const from = Math.max(span.start, low), to = Math.min(span.start + span.length, high);
      if (to > from) plane.fill(span.coverage, row * rect.width + from - low, row * rect.width + to - low);
    }
  }
  return plane;
}

/** 🧵️ The runs of equal non-zero coverage of a whole plane, `null` when every pixel is fully selected. */
export function planeSelection(plane: Uint8Array): CoverageSpan[] | null {
  if (plane.every(coverage => coverage === 255)) return null;
  const spans: CoverageSpan[] = [];
  plane.forEach((coverage, at) => {
    if (coverage === 0) return;
    const last = spans.at(-1);
    if (last && last.coverage === coverage && last.start + last.length === at) last.length++;
    else spans.push({ start: at, length: 1, coverage });
  });
  return spans;
}

/** 🌗️ The RGBA8 overlay of a coverage window: `tint` where nothing is selected, fading out as the coverage grows. */
export function quickMaskOverlay(window: Uint8Array, tint: readonly [number, number, number, number]): Uint8Array {
  const out = new Uint8Array(window.length * 4);
  window.forEach((coverage, at) => out.set([tint[0], tint[1], tint[2], Math.floor((tint[3] * (255 - coverage) + 127) / 255)], at * 4));
  return out;
}

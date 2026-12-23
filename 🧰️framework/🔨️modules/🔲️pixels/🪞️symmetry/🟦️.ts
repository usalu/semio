/** 🪞️ Symmetry painting, the TypeScript twin of `🦀️.rs`: a stroke and its mirrored or radial copies painted as one, each pixel
 * taking the strongest coverage of any segment of any copy. Neighbourhood zero. */
import { coverTiles, type CoverRect } from "../🧭️tile-cover/🟦️.ts";
import { sourceOver, strokeBounds, type PixelBrush, type PixelPoint } from "../✍️editing/🟦️.ts";
import { segmentCoverage } from "../🖊️pressure/🟦️.ts";

export const MAXIMUM_SECTORS = 32;
export const MAXIMUM_POINTS = 131_072;
export const POINT_STEPS = 64;
export type Symmetry =
  | { kind: "none" }
  | { kind: "mirror"; axis: "vertical" | "horizontal" | "both"; center: PixelPoint }
  | { kind: "radial"; count: number; mirrored: boolean; center: PixelPoint };
export type SymmetricBrush = Omit<PixelBrush, "pen"> & { points: readonly PixelPoint[] };

/** 🧭️ Cosine and sine of `numerator / denominator` of a full turn, from additions, multiplications and divisions only. */
export function turn(numerator: number, denominator: number): [number, number] {
  const scaled = (numerator % denominator) * 4, quadrant = Math.floor(scaled / denominator);
  const angle = ((scaled % denominator) / denominator) * (Math.PI / 2), square = angle * angle;
  let cosine = 1, series = 1;
  for (let term = 10; term >= 1; term--) {
    cosine = 1 - (cosine * square) / ((2 * term - 1) * (2 * term));
    series = 1 - (series * square) / (2 * term * (2 * term + 1));
  }
  const sine = angle * series;
  return quadrant === 0 ? [cosine, sine] : quadrant === 1 ? [-sine, cosine] : quadrant === 2 ? [-cosine, -sine] : [sine, -cosine];
}

const snap = (value: number) => Math.floor(value * POINT_STEPS + 0.5) / POINT_STEPS;

/** 👯️ The strokes `symmetry` paints for `points`, the drawn one first and unchanged. */
export function symmetryCopies(symmetry: Symmetry, points: readonly PixelPoint[]): PixelPoint[][] {
  const maps: [number, number, number, number][] = [];
  if (symmetry.kind === "mirror") {
    if (symmetry.axis !== "horizontal") maps.push([-1, 0, 0, 1]);
    if (symmetry.axis !== "vertical") maps.push([1, 0, 0, -1]);
    if (symmetry.axis === "both") maps.push([-1, 0, 0, -1]);
  }
  if (symmetry.kind === "radial") {
    const { count, mirrored } = symmetry;
    if (!Number.isInteger(count) || count < 2 || count > MAXIMUM_SECTORS) throw new RangeError("symmetry");
    for (const flip of mirrored ? [1, -1] : [1])
      for (let index = flip === 1 ? 1 : 0; index < count; index++) {
        const [cosine, sine] = turn(index, count);
        maps.push([cosine, -sine * flip, sine, cosine * flip]);
      }
  }
  const drawn = points.map(point => [point[0], point[1]] as PixelPoint);
  if (symmetry.kind === "none") return [drawn];
  const [cx, cy] = symmetry.center;
  if (!Number.isFinite(cx) || !Number.isFinite(cy)) throw new RangeError("symmetry");
  return [drawn, ...maps.map(([a, b, c, d]) => points.map(([px, py]) => [snap(cx + a * (px - cx) + b * (py - cy)), snap(cy + c * (px - cx) + d * (py - cy))] as PixelPoint))];
}

const segment = (points: readonly PixelPoint[], index: number, size: number, width: number, height: number) => strokeBounds(points.slice(Math.max(0, index - 1), index + 1), size, width, height);
const meets = (left: CoverRect, right: CoverRect) => left.x < right.x + right.width && right.x < left.x + left.width && left.y < right.y + right.height && right.y < left.y + left.height;

/** 🖌️ A stroke with its copies over a `width × height` image, ready to paint tile by tile. */
export class SymmetricStroke {
  readonly copies: PixelPoint[][];
  private readonly brush: SymmetricBrush;
  private readonly width: number;
  private readonly height: number;
  constructor(brush: SymmetricBrush, symmetry: Symmetry, width: number, height: number) {
    const within = (value: number, low: number, high: number) => value >= low && value <= high;
    const fits = within(brush.size, 0.1, 4096) && within(brush.opacity, 0, 1) && within(brush.hardness, 0, 1);
    if (!fits || brush.points.length < 1 || brush.points.length > MAXIMUM_POINTS || !brush.points.every(point => point.every(Number.isFinite))) throw new RangeError("stroke");
    this.brush = brush;
    this.copies = symmetryCopies(symmetry, brush.points);
    this.width = width;
    this.height = height;
  }

  /** 🧭️ The tiles the stroke and its copies can change, row major. */
  tiles(): CoverRect[] {
    return coverTiles(this.copies.flatMap(points => points.flatMap((_, index) => segment(points, index, this.brush.size, this.width, this.height) ?? [])), this.width, this.height);
  }

  /** 🎨️ Paints into `window`, the RGBA8 pixels of `rect` as they were before the stroke; answers whether a byte changed. */
  paint(window: Uint8Array, rect: CoverRect, selection?: Uint8Array): boolean {
    const pixels = rect.width * rect.height, brush = this.brush;
    if (window.length !== pixels * 4 || (selection !== undefined && selection.length !== pixels)) throw new RangeError("samples");
    const near = this.copies.flatMap(points =>
      points.flatMap((_, index) => {
        const bounds = segment(points, index, brush.size, this.width, this.height);
        return bounds && meets(bounds, rect) ? [[points, index] as const] : [];
      }),
    );
    let changed = false;
    for (let at = 0; at < pixels; at++) {
      const x = rect.x + (at % rect.width) + 0.5, y = rect.y + Math.floor(at / rect.width) + 0.5;
      let coverage = 0;
      for (const [points, index] of near) coverage = Math.max(coverage, segmentCoverage(points, undefined, brush.size, brush.hardness, x, y, index));
      const amount = (coverage / 255) * brush.opacity * ((selection?.[at] ?? 255) / 255);
      if (amount <= 0) continue;
      const before = [window[at * 4]!, window[at * 4 + 1]!, window[at * 4 + 2]!, window[at * 4 + 3]!] as const;
      const alpha = Math.round(Math.max(0, Math.min(255, before[3] * (1 - amount))));
      const after = !brush.erase ? sourceOver(before, brush.color, amount) : alpha > 0 ? [before[0], before[1], before[2], alpha] : [0, 0, 0, 0];
      changed ||= after.some((channel, c) => channel !== before[c]);
      window.set(after, at * 4);
    }
    return changed;
  }
}

/** 🖊️ TypeScript twin of the stroke kernel `🦀️.rs`: coverage runs `[start, length, coverage]` in, coverage runs out. */

export type StrokePosition = "inside" | "center" | "outside";
export type CoverageRun = [number, number, number];
export interface StrokeSettings {
  width: number;
  position: StrokePosition;
  opacity: number;
}

export const STROKE_WIDTH_MAXIMUM = 256;

/** ↔️ Pixels the stroke reaches outward and inward. */
export function strokeRadii(width: number, position: StrokePosition): [number, number] {
  if (position === "inside") return [0, width];
  if (position === "outside") return [width, 0];
  return [width - Math.floor(width / 2), Math.floor(width / 2)];
}

/** 🚪️ Admits the settings the Rust twin accepts, `null` otherwise. */
export function strokeSettings(width: number, position: string, opacity: number): StrokeSettings | null {
  const whole = (value: number, maximum: number) => Number.isInteger(value) && value >= 1 && value <= maximum;
  return (position === "inside" || position === "center" || position === "outside") && whole(width, STROKE_WIDTH_MAXIMUM) && whole(opacity, 100) ? { width, position, opacity } : null;
}

/** 🎨️ `#rrggbbaa` of the foreground colour `#rrggbb` at `opacity` percent, `null` for another colour form. */
export function strokeContentColor(color: string, opacity: number): string | null {
  return /^#[0-9a-fA-F]{6}$/.test(color) ? `${color}${Math.floor((opacity * 255 + 50) / 100).toString(16).padStart(2, "0")}` : null;
}

/** 🪟️ One line-wise square maximum or minimum; samples beyond a line do not take part. */
function filtered(plane: Uint8Array, width: number, height: number, radius: number, pick: (a: number, b: number) => number): Uint8Array {
  let source = plane;
  for (const [lines, length, stride, step] of [[height, width, 1, width], [width, height, width, 1]] as const) {
    const out = new Uint8Array(source.length);
    for (let line = 0; line < lines; line++)
      for (let at = 0; at < length; at++) {
        let value = source[line * step + at * stride]!;
        for (let other = Math.max(0, at - radius); other <= Math.min(length - 1, at + radius); other++) value = pick(value, source[line * step + other * stride]!);
        out[line * step + at * stride] = value;
      }
    source = out;
  }
  return source;
}

/** 🖊️ Stroke coverage of `selection` on a `width` × `height` canvas, everything outside it unselected. */
export function strokeCoverage(selection: Uint8Array, width: number, height: number, strokeWidth: number, position: StrokePosition): Uint8Array {
  const [outward, inward] = strokeRadii(strokeWidth, position);
  const paddedWidth = width + 2;
  const padded = new Uint8Array(paddedWidth * (height + 2));
  for (let y = 0; y < height; y++) padded.set(selection.subarray(y * width, (y + 1) * width), (y + 1) * paddedWidth + 1);
  const outer = filtered(padded, paddedWidth, height + 2, outward, Math.max);
  const inner = filtered(padded, paddedWidth, height + 2, inward, Math.min);
  return Uint8Array.from({ length: width * height }, (_, index) => {
    const from = (Math.floor(index / width) + 1) * paddedWidth + (index % width) + 1;
    return Math.max(0, outer[from]! - inner[from]!);
  });
}

export function decodeRuns(runs: readonly (readonly number[])[], count: number): Uint8Array {
  const coverage = new Uint8Array(count);
  for (const [start, length, alpha] of runs) coverage.fill(alpha!, start!, start! + length!);
  return coverage;
}

export function encodeRuns(coverage: Uint8Array): CoverageRun[] {
  const runs: CoverageRun[] = [];
  coverage.forEach((alpha, index) => {
    if (alpha === 0) return;
    const last = runs.at(-1);
    if (last && last[2] === alpha && last[0] + last[1] === index) last[1]++;
    else runs.push([index, 1, alpha]);
  });
  return runs;
}

/** ✂️ The stroke width a shape outline is rendered with before it is clipped by the shape's own coverage. */
export const shapeStrokeWidth = (width: number, position: StrokePosition): number => (position === "center" ? width : 2 * width);

/** 🌓️ Keeps the part of a shape stroke coverage that lies on the wanted side of the shape coverage. */
export function clippedStroke(stroke: number, shape: number, position: StrokePosition): number {
  if (position === "center") return stroke;
  return Math.floor((stroke * (position === "inside" ? shape : 255 - shape) + 127) / 255);
}

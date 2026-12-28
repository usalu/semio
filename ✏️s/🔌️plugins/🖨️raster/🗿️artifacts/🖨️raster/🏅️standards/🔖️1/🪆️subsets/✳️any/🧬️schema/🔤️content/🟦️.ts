/** 🔤️ Editable vector source of a raster pixel layer: one text block or one shape, with its admission bounds. */

export const MAX_TEXT_BYTES = 4096;
export const MIN_TEXT_SIZE = 1;
export const MAX_TEXT_SIZE = 1024;
export const MIN_LINE_HEIGHT = 0.5;
export const MAX_LINE_HEIGHT = 4;
export const MAX_CONTENT_EXTENT = 16384;
export const MAX_STROKE_WIDTH = 1024;
export const MIN_POLYGON_POINTS = 3;
export const MAX_POLYGON_POINTS = 1024;
export const MAX_CONTENT_PIXELS = 16 * 1024 * 1024;
export const REGULAR_FONT_WEIGHT = 400;
export const BOLD_FONT_WEIGHT = 700;
export const CONTENT_FONT_WEIGHTS: readonly number[] = [REGULAR_FONT_WEIGHT, BOLD_FONT_WEIGHT];
export const MIN_POLYGON_SIDES = 3;
export const MAX_POLYGON_SIDES = 64;
export const DEFAULT_POLYGON_SIDES = 3;

export type RasterFontFamily = "anta" | "kellySlab" | "shareTechMono" | "notoEmoji" | "libertinusSerif";
export type RasterTextAlignment = "left" | "center" | "right";
export type RasterStrokePosition = "inside" | "center" | "outside";

export interface RasterPoint {
  x: number;
  y: number;
}

export interface RasterStroke {
  color: string;
  width: number;
  position?: RasterStrokePosition;
}

export type RasterShape =
  | { kind: "rectangle"; x: number; y: number; width: number; height: number }
  | { kind: "roundedRectangle"; x: number; y: number; width: number; height: number; radius: number }
  | { kind: "ellipse"; x: number; y: number; width: number; height: number }
  | { kind: "line"; x1: number; y1: number; x2: number; y2: number }
  | { kind: "polygon"; points: RasterPoint[] };

export interface RasterTextContent {
  kind: "text";
  text: string;
  fontFamily: RasterFontFamily;
  size: number;
  weight: number;
  italic: boolean;
  alignment: RasterTextAlignment;
  color: string;
  lineHeight: number;
  boxWidth?: number;
}

export interface RasterShapeContent {
  kind: "shape";
  shape: RasterShape;
  fill?: string;
  stroke?: RasterStroke;
}

export type RasterLayerContent = RasterTextContent | RasterShapeContent;

/** 🚪️ Admits one content object that the Rust twin accepts, or throws naming the position and the refusal. */
export function parseRasterLayerContent(value: unknown, at = "$"): RasterLayerContent {
  const row = value as RasterLayerContent;
  if (typeof value !== "object" || value === null || (row.kind !== "text" && row.kind !== "shape")) throw new Error(`${at}: text or shape expected`);
  const fault = rasterContentFault(row);
  if (fault !== null) throw new Error(`${at}: ${fault}`);
  return structuredClone(row);
}

/** 🧾️ The wire name of the kind and its numbers in declared order; polygon points interleave x and y. */
export function shapeParts(shape: RasterShape): { kind: string; numbers: number[] } {
  if (shape.kind === "polygon") return { kind: shape.kind, numbers: shape.points.flatMap((point) => [point.x, point.y]) };
  if (shape.kind === "line") return { kind: shape.kind, numbers: [shape.x1, shape.y1, shape.x2, shape.y2] };
  return { kind: shape.kind, numbers: [shape.x, shape.y, shape.width, shape.height, ...(shape.kind === "roundedRectangle" ? [shape.radius] : [])] };
}

/** 🧩️ Rebuilds a shape from {@link shapeParts}. */
export function shapeFromParts(kind: string, numbers: readonly number[]): RasterShape {
  const [a, b, c, d, e] = numbers as number[];
  if (kind === "polygon" && numbers.length % 2 === 0) return { kind, points: Array.from({ length: numbers.length / 2 }, (_, index) => ({ x: numbers[index * 2]!, y: numbers[index * 2 + 1]! })) };
  if (kind === "line" && numbers.length === 4) return { kind, x1: a!, y1: b!, x2: c!, y2: d! };
  if ((kind === "rectangle" || kind === "ellipse") && numbers.length === 4) return { kind, x: a!, y: b!, width: c!, height: d! };
  if (kind === "roundedRectangle" && numbers.length === 5) return { kind, x: a!, y: b!, width: c!, height: d!, radius: e! };
  throw new Error("Raster shape geometry");
}

/** ⬡️ The regular polygon of `sides` corners, first corner on top and clockwise, stretched so that its bounds are exactly `[x, y, x + width, y + height]`. */
export function regularPolygon(sides: number, [x, y, width, height]: readonly [number, number, number, number]): RasterShape {
  if (!Number.isInteger(sides) || sides < MIN_POLYGON_SIDES || sides > MAX_POLYGON_SIDES) throw new RangeError("raster.content.point-count-invalid");
  const unit = Array.from({ length: sides }, (_, index) => (index / sides) * 2 * Math.PI - Math.PI / 2).map((angle) => [Math.cos(angle), Math.sin(angle)] as const);
  const us = unit.map(([u]) => u);
  const vs = unit.map(([, v]) => v);
  const [left, top, right, bottom] = [Math.min(...us), Math.min(...vs), Math.max(...us), Math.max(...vs)];
  const grid = (value: number): number => Math.round(value * 1e6) / 1e6;
  return { kind: "polygon", points: unit.map(([u, v]) => ({ x: grid(x + ((u - left) / (right - left)) * width), y: grid(y + ((v - top) / (bottom - top)) * height) })) };
}

/** 📐️ `[min x, min y, max x, max y]` of the geometry without its stroke. */
export function shapeBounds(shape: RasterShape): [number, number, number, number] {
  if (shape.kind === "line") return [Math.min(shape.x1, shape.x2), Math.min(shape.y1, shape.y2), Math.max(shape.x1, shape.x2), Math.max(shape.y1, shape.y2)];
  if (shape.kind === "polygon") {
    const xs = shape.points.map((point) => point.x);
    const ys = shape.points.map((point) => point.y);
    return [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)];
  }
  return [shape.x, shape.y, shape.x + shape.width, shape.y + shape.height];
}

const COLOR = /^#[0-9a-fA-F]{8}$/u;

function shapeFault(shape: RasterShape): string | null {
  const coordinate = (value: number): boolean => Number.isFinite(value) && Math.abs(value) <= MAX_CONTENT_EXTENT;
  const extent = (value: number): boolean => value > 0 && value <= MAX_CONTENT_EXTENT;
  if (shape.kind === "polygon") {
    if (shape.points.length < MIN_POLYGON_POINTS || shape.points.length > MAX_POLYGON_POINTS) return "raster.content.point-count-invalid";
    return shape.points.every((point) => coordinate(point.x) && coordinate(point.y)) ? null : "raster.content.geometry-invalid";
  }
  if (shape.kind === "line") return [shape.x1, shape.y1, shape.x2, shape.y2].every(coordinate) && (shape.x1 !== shape.x2 || shape.y1 !== shape.y2) ? null : "raster.content.geometry-invalid";
  const radius = shape.kind !== "roundedRectangle" || (shape.radius >= 0 && shape.radius <= MAX_CONTENT_EXTENT);
  return coordinate(shape.x) && coordinate(shape.y) && extent(shape.width) && extent(shape.height) && radius ? null : "raster.content.geometry-invalid";
}

/** ✅️ The refusal identifier of inadmissible content, or `null`; twin of Rust `RasterLayerContent::validate`. */
export function rasterContentFault(content: RasterLayerContent): string | null {
  if (content.kind === "text") {
    if (content.text.trim() === "") return "raster.content.text-empty";
    if (new TextEncoder().encode(content.text).length > MAX_TEXT_BYTES) return "raster.content.text-too-long";
    if (!(content.size >= MIN_TEXT_SIZE && content.size <= MAX_TEXT_SIZE)) return "raster.content.size-invalid";
    if (!CONTENT_FONT_WEIGHTS.includes(content.weight)) return "raster.content.weight-unsupported";
    if (content.italic && content.fontFamily !== "libertinusSerif") return "raster.content.italic-unsupported";
    if (!(content.lineHeight >= MIN_LINE_HEIGHT && content.lineHeight <= MAX_LINE_HEIGHT)) return "raster.content.line-height-invalid";
    if (content.boxWidth !== undefined && !(content.boxWidth >= 1 && content.boxWidth <= MAX_CONTENT_EXTENT)) return "raster.content.box-width-invalid";
    return COLOR.test(content.color) ? null : "raster.content.color-invalid";
  }
  const geometry = shapeFault(content.shape);
  if (geometry !== null) return geometry;
  if (content.stroke === undefined && (content.fill === undefined || content.shape.kind === "line")) return "raster.content.paint-missing";
  if (content.fill !== undefined && !COLOR.test(content.fill)) return "raster.content.color-invalid";
  if (content.stroke !== undefined) {
    if (!COLOR.test(content.stroke.color)) return "raster.content.color-invalid";
    if (!(content.stroke.width > 0 && content.stroke.width <= MAX_STROKE_WIDTH)) return "raster.content.stroke-width-invalid";
    const position = content.stroke.position ?? "center";
    if (!["inside", "center", "outside"].includes(position) || (position !== "center" && content.shape.kind === "line")) return "raster.content.stroke-position-invalid";
  }
  const half = (content.stroke?.width ?? 0) * ({ inside: 0, center: 0.5, outside: 1 }[content.stroke?.position ?? "center"]);
  const [left, top, right, bottom] = shapeBounds(content.shape);
  const width = Math.ceil(right + half) - Math.floor(left - half);
  const height = Math.ceil(bottom + half) - Math.floor(top - half);
  return width > MAX_CONTENT_EXTENT || height > MAX_CONTENT_EXTENT || width * height > MAX_CONTENT_PIXELS ? "raster.content.canvas-too-large" : null;
}

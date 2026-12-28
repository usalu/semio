/** 🔤️ The text and shape layer commands: what each payload means as content, and where the rendered image is placed. */
import type { RasterLayerContent, RasterShape } from "../../../🧬️schema/🔤️content/🟦️.ts";
import { DEFAULT_POLYGON_SIDES, rasterContentFault, regularPolygon, REGULAR_FONT_WEIGHT, shapeBounds } from "../../../🧬️schema/🔤️content/🟦️.ts";

export type AddTextLayer = { x: number; y: number; text: string; fontFamily?: string; size?: number; color?: string; italic?: boolean; alignment?: string; lineHeight?: number; boxWidth?: number; weight?: number };

export type AddShapeLayer = { shape: string; x1: number; y1: number; x2: number; y2: number; xs: number[]; ys: number[]; fill?: string; stroke?: string; strokeWidth?: number; radius?: number; sides?: number };

export type EditLayerContent = { layerId: string; text?: string; fontFamily?: string; size?: number; italic?: boolean; alignment?: string; color?: string; lineHeight?: number; boxWidth?: number; x?: number; y?: number; width?: number; height?: number; radius?: number; x2?: number; y2?: number; fill?: string; stroke?: string; strokeWidth?: number; strokePosition?: "inside" | "center" | "outside"; weight?: number; shape?: string; sides?: number };

export type RasterizeLayer = { layerId: string };

export type PlannedContent = { content: RasterLayerContent; anchor: [number, number] };

export type ContentExtent = { offset: [number, number]; size: [number, number] };

export type ContentTransform = { x: number; y: number; a: number; b: number; c: number; d: number };

export const DEFAULT_SHAPE_SIDE = 128;
export const DEFAULT_TEXT_SIZE = 48;
export const DEFAULT_LINE_HEIGHT = 1.25;
export const DEFAULT_STROKE_WIDTH = 4;

const FAMILIES = ["anta", "kellySlab", "shareTechMono", "notoEmoji", "libertinusSerif"];
const ALIGNMENTS = ["left", "center", "right"];
const TEXT_MEMBERS = ["text", "fontFamily", "size", "italic", "alignment", "color", "lineHeight", "boxWidth", "weight"] as const;
const SHAPE_MEMBERS = ["x", "y", "width", "height", "radius", "x2", "y2", "fill", "stroke", "strokeWidth", "strokePosition", "shape", "sides"] as const;

function refuse(code: string): never {
  throw new RangeError(code);
}

function admitted(content: RasterLayerContent): RasterLayerContent {
  const fault = rasterContentFault(content);
  return fault ? refuse(fault) : content;
}

const opaque = (paint: string) => (paint.length === 7 ? `${paint}ff` : paint);

function textContent(fields: { text: string; fontFamily: string; size: number; italic: boolean; alignment: string; color: string; lineHeight: number; boxWidth?: number; weight: number }): RasterLayerContent {
  if (!FAMILIES.includes(fields.fontFamily)) refuse("raster.content.font-unknown");
  if (!ALIGNMENTS.includes(fields.alignment)) refuse("raster.content.alignment-unknown");
  const { boxWidth, ...rest } = fields;
  return admitted({ kind: "text", ...rest, ...(boxWidth ? { boxWidth } : {}) } as RasterLayerContent);
}

/** 🔤️ The content and anchor `addTextLayer` means under the session paint colour. */
export function plannedText(payload: AddTextLayer, paint: string): PlannedContent {
  if (!Number.isFinite(payload.x) || !Number.isFinite(payload.y)) refuse("raster.content.geometry-invalid");
  const content = textContent({ text: payload.text, fontFamily: payload.fontFamily ?? "anta", size: payload.size ?? DEFAULT_TEXT_SIZE, italic: payload.italic ?? false, alignment: payload.alignment ?? "left", color: payload.color ?? opaque(paint), lineHeight: payload.lineHeight ?? DEFAULT_LINE_HEIGHT, boxWidth: payload.boxWidth, weight: payload.weight ?? REGULAR_FONT_WEIGHT });
  return { content, anchor: [payload.x, payload.y] };
}

/** 🔷️ The content and anchor `addShapeLayer` means; a click without a drag makes a default shape centred on the point, and a
 * polygon without points is the regular one of the payload's `sides` (else `sides`) filling the box. */
export function plannedShape(payload: AddShapeLayer, paint: string, sides = DEFAULT_POLYGON_SIDES): PlannedContent {
  const { x1, y1, x2, y2, xs, ys } = payload;
  if (![x1, y1, x2, y2, ...xs, ...ys].every(Number.isFinite) || xs.length !== ys.length) refuse("raster.content.geometry-invalid");
  const clicked = Math.abs(x2 - x1) < 1 && Math.abs(y2 - y1) < 1;
  const half = DEFAULT_SHAPE_SIDE / 2;
  const [left, top, right, bottom] = clicked ? [x1 - half, y1 - half, x1 + half, y1 + half] : [Math.min(x1, x2), Math.min(y1, y2), Math.max(x1, x2), Math.max(y1, y2)];
  const width = Math.max(right - left, 1);
  const height = Math.max(bottom - top, 1);
  let anchor: [number, number] = [left, top];
  const box = { x: 0, y: 0, width, height };
  let shape: RasterShape;
  if (payload.shape === "rectangle") shape = { kind: "rectangle", ...box };
  else if (payload.shape === "roundedRectangle") shape = { kind: "roundedRectangle", ...box, radius: payload.radius ?? Math.min(width, height) / 8 };
  else if (payload.shape === "ellipse") shape = { kind: "ellipse", ...box };
  else if (payload.shape === "line") shape = clicked ? { kind: "line", x1: 0, y1: height / 2, x2: width, y2: height / 2 } : { kind: "line", x1: x1 - left, y1: y1 - top, x2: x2 - left, y2: y2 - top };
  else if (payload.shape === "polygon" && xs.length === 0) shape = regularPolygon(payload.sides ?? sides, [0, 0, width, height]);
  else if (payload.shape === "polygon") {
    anchor = [Math.min(...xs), Math.min(...ys)];
    shape = { kind: "polygon", points: xs.map((x, at) => ({ x: x - anchor[0], y: ys[at] - anchor[1] })) };
  } else refuse("raster.content.shape-unknown");
  const line = shape.kind === "line";
  const fill = line ? undefined : payload.fill === undefined ? opaque(paint) : payload.fill || undefined;
  const color = payload.stroke || (line ? opaque(paint) : undefined);
  return { content: admitted({ kind: "shape", shape, ...(fill ? { fill } : {}), ...(color ? { stroke: { color, width: payload.strokeWidth ?? DEFAULT_STROKE_WIDTH } } : {}) }), anchor };
}

/** 🔀️ `shape` as `kind` in the same bounds: a line runs from the top left to the bottom right corner, and a side shorter than
 * one pixel takes the length of the other so that the new shape stays visible. */
function converted(shape: RasterShape, kind: string, sides: number): RasterShape {
  const [left, top, right, bottom] = shapeBounds(shape);
  const side = (length: number, other: number) => (length < 1 ? Math.max(other, 1) : length);
  const [width, height] = [side(right - left, bottom - top), side(bottom - top, right - left)];
  const [x, y] = [left - (width - (right - left)) / 2, top - (height - (bottom - top)) / 2];
  if (kind === "rectangle" || kind === "ellipse") return { kind, x, y, width, height };
  if (kind === "roundedRectangle") return { kind, x, y, width, height, radius: Math.min(width, height) / 8 };
  if (kind === "line") return { kind, x1: left, y1: top, x2: right, y2: bottom };
  if (kind === "polygon") return regularPolygon(sides, [x, y, width, height]);
  return refuse("raster.content.shape-unknown");
}

/** ✏️ `current` with the members `payload` names replaced; members the content kind does not have are refused. */
export function editedContent(payload: EditLayerContent, current: RasterLayerContent): RasterLayerContent {
  const named = (members: readonly (keyof EditLayerContent)[]) => members.some(member => payload[member] !== undefined);
  if (current.kind === "text") {
    if (named(SHAPE_MEMBERS)) refuse("raster.content.member-mismatch");
    const fontFamily = payload.fontFamily ?? current.fontFamily;
    return textContent({
      text: payload.text ?? current.text,
      fontFamily,
      size: payload.size ?? current.size,
      italic: (payload.italic ?? current.italic) && fontFamily === "libertinusSerif",
      alignment: payload.alignment ?? current.alignment,
      color: payload.color ?? current.color,
      lineHeight: payload.lineHeight ?? current.lineHeight,
      boxWidth: payload.boxWidth ?? current.boxWidth,
      weight: payload.weight ?? current.weight,
    });
  }
  if (named(TEXT_MEMBERS)) refuse("raster.content.member-mismatch");
  const held = payload.shape === undefined || payload.shape === current.shape.kind ? current.shape : converted(current.shape, payload.shape, payload.sides ?? DEFAULT_POLYGON_SIDES);
  if (payload.sides !== undefined && held.kind !== "polygon") refuse("raster.content.member-mismatch");
  const allowed = { rectangle: ["x", "y", "width", "height"], ellipse: ["x", "y", "width", "height"], roundedRectangle: ["x", "y", "width", "height", "radius"], line: ["x", "y", "x2", "y2"], polygon: [] as string[] }[held.kind];
  if ((["x", "y", "width", "height", "radius", "x2", "y2"] as const).some(member => payload[member] !== undefined && !allowed.includes(member))) refuse("raster.content.member-mismatch");
  let shape = { ...held } as Record<string, unknown>;
  for (const member of allowed) {
    const value = payload[member as "x"];
    if (value !== undefined) shape[held.kind === "line" && (member === "x" || member === "y") ? `${member}1` : member] = value;
  }
  if (held.kind === "polygon" && payload.sides !== undefined) {
    const [left, top, right, bottom] = shapeBounds(held);
    shape = regularPolygon(payload.sides, [left, top, right - left, bottom - top]) as Record<string, unknown>;
  }
  const fill = payload.fill === undefined ? current.fill : payload.fill || undefined;
  const color = payload.stroke === undefined ? (current.stroke?.color ?? (payload.shape === "line" ? fill : undefined)) : payload.stroke || undefined;
  const width = payload.strokeWidth ?? current.stroke?.width ?? DEFAULT_STROKE_WIDTH;
  const position = payload.strokePosition ?? current.stroke?.position;
  return admitted({ kind: "shape", shape: shape as RasterShape, ...(fill ? { fill } : {}), ...(color ? { stroke: { color, width, ...(position ? { position } : {}) } } : {}) });
}

const center = (extent: ContentExtent): [number, number] => [extent.offset[0] + extent.size[0] / 2, extent.offset[1] + extent.size[1] / 2];

/** 🌱️ The placement of a new layer: its image is centred on the layer origin, and the content origin stays on `anchor`. */
export function newPlacement(anchor: [number, number], extent: ContentExtent): ContentTransform {
  const [x, y] = center(extent);
  return { x: anchor[0] + x, y: anchor[1] + y, a: 1, b: 0, c: 0, d: 1 };
}

/** 🔁️ The placement and size after `before` became `after`: the content origin keeps its canvas position under the layer's own matrix. */
export function replacedPlacement(transform: ContentTransform, size: [number, number], before: ContentExtent, after: ContentExtent): { transform: ContentTransform; size: [number, number] } {
  const scale = [size[0] / before.size[0], size[1] / before.size[1]];
  const [old, next] = [center(before), center(after)];
  const dx = (next[0] - old[0]) * scale[0];
  const dy = (next[1] - old[1]) * scale[1];
  const side = (length: number, factor: number) => Math.min(Math.max(Math.round(length * factor), 1), 16384);
  return { transform: { ...transform, x: transform.x + transform.a * dx + transform.c * dy, y: transform.y + transform.b * dx + transform.d * dy }, size: [side(after.size[0], scale[0]), side(after.size[1], scale[1])] };
}

export type CommitTextEdit = { id: string; value: string };

export type TextCommit = { add: AddTextLayer } | { edit: EditLayerContent } | null;

/** 🧷️ Reads the overlay id `new:<x>,<y>` or `layer:<id>`; blank text for a new layer leaves the document alone. */
export function textCommit({ id, value }: CommitTextEdit): TextCommit {
  const layer = /^layer:(.+)$/s.exec(id);
  if (layer) return { edit: { layerId: layer[1], text: value } };
  const point = /^new:([^,]+),([^,]+)$/.exec(id);
  const [x, y] = [Number(point?.[1]), Number(point?.[2])];
  if (!point || !Number.isFinite(x) || !Number.isFinite(y)) refuse("raster.content.geometry-invalid");
  return value.trim() ? { add: { x, y, text: value } } : null;
}

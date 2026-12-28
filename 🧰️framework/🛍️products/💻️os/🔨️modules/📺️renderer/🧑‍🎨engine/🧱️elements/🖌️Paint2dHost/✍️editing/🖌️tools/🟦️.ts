/** 🖌️ The stroke tools of the pixel editor: which utility paints what, when it is refused, the clone source and the live preview. */
import { encodePath, MAXIMUM_DABS, MAXIMUM_STROKE_POINTS } from "../../../../../../../../../🔨️modules/🔲️pixels/🎛️adjust/🟦️.ts";
import type { PixelCursor, PixelExtent } from "../⌨️keyboard/🟦️.ts";

export type StrokeTool = "brush" | "eraser" | "pencil" | "clone" | "heal" | "smudge" | "dodge" | "burn";
export type Tool = StrokeTool | "layers" | "hand" | "gradient" | "rectangle" | "ellipse" | "lasso" | "wand" | "bucket" | "magicEraser" | "eyedropper";
export type TonalRange = "shadows" | "midtones" | "highlights" | "all";
export type PaintTools = {
  readonly gradientShape: "linear" | "radial";
  readonly gradientDither: boolean;
  readonly gradientStops: readonly { readonly at: number; readonly color: string }[];
  readonly tonalRange: TonalRange;
  readonly shapeKind: "rectangle" | "roundedRectangle" | "ellipse" | "line" | "polygon";
  readonly shapeSides: number;
  readonly magicContiguous: boolean;
  readonly eyedropperSampleAll: boolean;
  readonly eyedropperSampleSize: 1 | 3 | 5;
};
export type Point = readonly [number, number];
export type RetouchSource = { readonly layerId: string; readonly point: Point; readonly offset: Point | null };
export type ToolRefusal = "locked" | "hidden" | "pixelsOnly" | "noSource" | "contentLayer" | "alphaLocked";

/** 🎨️ The options a host paints with while the editor publishes none. */
export const DEFAULT_PAINT_TOOLS: PaintTools = { gradientShape: "linear", gradientDither: false, gradientStops: [], tonalRange: "midtones", shapeKind: "rectangle", shapeSides: 3, magicContiguous: true, eyedropperSampleAll: false, eyedropperSampleSize: 1 };

/** 🧰️ The pixel tool each active utility id selects. */
export const surfaceTools: ReadonlyMap<string, Tool> = new Map<string, Tool>([
  ["panCanvas", "hand"],
  ["paintBrush", "brush"],
  ["paintPencil", "pencil"],
  ["paintEraser", "eraser"],
  ["paintGradient", "gradient"],
  ["retouchClone", "clone"],
  ["retouchHeal", "heal"],
  ["retouchSmudge", "smudge"],
  ["retouchDodge", "dodge"],
  ["retouchBurn", "burn"],
  ["selectMarquee", "rectangle"],
  ["selectEllipse", "ellipse"],
  ["selectLasso", "lasso"],
  ["selectWand", "wand"],
  ["paintBucket", "bucket"],
  ["paintMagicEraser", "magicEraser"],
  ["sampleColor", "eyedropper"],
]);

export function isStrokeTool(tool: Tool): tool is StrokeTool {
  return isRetouchTool(tool) || tool === "brush" || tool === "eraser" || tool === "pencil";
}

export function isRetouchTool(tool: Tool): tool is "clone" | "heal" | "smudge" | "dodge" | "burn" {
  return tool === "clone" || tool === "heal" || tool === "smudge" || tool === "dodge" || tool === "burn";
}

export function usesSource(tool: Tool): boolean {
  return tool === "clone" || tool === "heal";
}

/** 🚫️ Why `tool` cannot edit this layer target, or `null`; selecting and sampling are never refused. */
export function toolRefusal(tool: Tool, layer: { readonly id: string; readonly locked: boolean; readonly visible?: boolean; readonly content?: boolean; readonly alphaLocked?: boolean }, target: "pixels" | "mask", source: RetouchSource | null): ToolRefusal | null {
  if (!isStrokeTool(tool) && tool !== "gradient" && tool !== "bucket" && tool !== "magicEraser") return null;
  if (layer.locked) return "locked";
  if (layer.visible === false) return "hidden";
  if (target === "pixels" && layer.content) return "contentLayer";
  if (target === "pixels" && layer.alphaLocked && (tool === "eraser" || tool === "magicEraser")) return "alphaLocked";
  if (isRetouchTool(tool) && target === "mask") return "pixelsOnly";
  return usesSource(tool) && source?.layerId !== layer.id ? "noSource" : null;
}

/** 🎯️ A newly set source point forgets the aligned offset. */
export function setRetouchSource(layerId: string, point: Point): RetouchSource {
  return { layerId, point, offset: null };
}

/** 📐️ The first stroke after setting the source fixes the whole-pixel offset (source minus destination); later strokes keep it. */
export function alignSource(source: RetouchSource, at: Point): RetouchSource & { readonly offset: Point } {
  return { ...source, offset: source.offset ?? [Math.round(source.point[0] - at[0]), Math.round(source.point[1] - at[1])] };
}

/** ✛️ Where the source cursor stands: following the pointer once aligned, else on the set point. */
export function sourceCursorPoint(source: RetouchSource, hover: Point | null): Point {
  return source.offset && hover ? [hover[0] + source.offset[0], hover[1] + source.offset[1]] : source.point;
}

/** ✉️ The samples one retouch stroke carries: the released kernels and the edit take 8,192. */
export const RETOUCH_POINT_CAP = MAXIMUM_STROKE_POINTS;
/** 🔢️ The samples that fit as numbers on the route `retouchStroke` runs on, which admits 4,096 decoded items; a longer
 * stroke sends its path as text pages. */
export const RETOUCH_COLUMN_CAP = 2000;
/** 📐️ The farthest a dropped sample may lie from the path that is sent, in pixels. */
export const RETOUCH_TOLERANCE = 0.25;

/** ✉️ Whether `points` stay within `share` of what one retouch edit takes: its samples, its stamps at a brush of `spacing`
 * pixels between stamps, and the 48 KiB of path its route's 64 KiB of raw arguments leave. */
export function retouchFits(points: readonly Point[], spacing: number, share: number): boolean {
  if (points.length > RETOUCH_POINT_CAP * share) return false;
  let length = 0;
  for (let index = 1; index < points.length; index++) length += Math.hypot(points[index]![0] - points[index - 1]![0], points[index]![1] - points[index - 1]![1]);
  return length / spacing <= MAXIMUM_DABS * share && (points.length <= RETOUCH_COLUMN_CAP || encodePath(points.map(sixteenths)).join("").length <= 49152 * share);
}

/** 🧱️ The farthest from the image's origin a retouch point lies, in pixels. */
export const RETOUCH_COORDINATE_REACH = 32767;

/** 📏️ Where the straight retouch line from `from` towards `to` ends for a brush of `size` pixels: `to`, or the farthest point
 * one edit still carries, inside the retouch coordinates and within `MAXIMUM_DABS` stamps at the kernel's spacing. */
export function straightRetouchEnd(from: Point, to: Point, size: number): Point {
  const spacing = Math.max(16, Math.floor(Math.max(16, Math.min(16384, Math.round(size * 16))) / 8)) / 16;
  const delta: Point = [to[0] - from[0], to[1] - from[1]];
  let share = Math.min(1, (spacing * (MAXIMUM_DABS - 1)) / Math.hypot(delta[0], delta[1]));
  for (const axis of [0, 1] as const) if (delta[axis] !== 0) share = Math.min(share, Math.max(0, (Math.sign(delta[axis]) * RETOUCH_COORDINATE_REACH - from[axis]) / delta[axis]));
  return [from[0] + delta[0] * share, from[1] + delta[1] * share];
}

const sixteenths = (point: Point): [number, number] => [Math.round(point[0] * 16), Math.round(point[1] * 16)];

/** 🪢️ `points` without those within [`RETOUCH_TOLERANCE`] of the segment that replaces them (Ramer–Douglas–Peucker), ends
 * kept. */
export function simplifiedPath(points: readonly Point[]): Point[] {
  if (points.length < 3) return [...points];
  const last = points.length - 1, kept = new Array<boolean>(points.length).fill(false), spans: [number, number][] = [[0, last]];
  kept[0] = kept[last] = true;
  while (spans.length) {
    const [start, end] = spans.pop()!;
    let far = start, distance = 0;
    for (let index = start + 1; index < end; index++) {
      const [x, y] = points[index]!, [ax, ay] = points[start]!, [bx, by] = points[end]!, dx = bx - ax, dy = by - ay;
      const along = dx === 0 && dy === 0 ? 0 : Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)));
      const away = Math.hypot(x - ax - along * dx, y - ay - along * dy);
      if (away > distance) { far = index; distance = away; }
    }
    if (distance > RETOUCH_TOLERANCE) { kept[far] = true; spans.push([start, far], [far, end]); }
  }
  return points.filter((_, index) => kept[index]);
}

/** 📤️ The one `retouchStroke` dispatch of a released stroke, positions on the 1/16 pixel grid. */
export function retouchStrokeArgs(tool: "clone" | "heal" | "smudge" | "dodge" | "burn", layerId: string, path: readonly Point[], offset: Point | null, tools: PaintTools) {
  const grid = (value: number) => Math.round(value * 16) / 16, columns = path.length <= RETOUCH_COLUMN_CAP;
  const args = { layerId, kind: tool, offsetX: offset?.[0] ?? 0, offsetY: offset?.[1] ?? 0, range: tools.tonalRange, xs: columns ? path.map((point) => grid(point[0])) : [], ys: columns ? path.map((point) => grid(point[1])) : [] };
  return columns ? args : { ...args, path: encodePath(path.map(sixteenths)) };
}

/** ⌨️ The keyboard stroke at the pixel cursor; smudge drags from the Shift-arrow anchor. */
export function keyboardStrokePath(tool: StrokeTool, cursor: PixelCursor, anchor: PixelCursor | null): readonly [Point, Point] {
  const center = (pixel: PixelCursor): Point => [pixel.x + 0.5, pixel.y + 0.5];
  return [center(tool === "smudge" ? (anchor ?? cursor) : cursor), center(cursor)];
}

export type StrokePreview = {
  readonly paint: "color" | "checker" | "source" | "smear";
  readonly color: string;
  readonly opacity: number;
  readonly blend: "normal" | "screen" | "multiply";
  readonly hardness: number;
};

/** 👁️ How an in-flight stroke of `tool` looks before the edit returns. */
export function strokePreview(tool: StrokeTool, options: { target: "pixels" | "mask"; color: string; maskValue: number; opacity: number; hardness: number }): StrokePreview {
  const { target, opacity } = options, hardness = tool === "pencil" ? 1 : options.hardness;
  const plain = { paint: "color", color: "#ffffff", opacity, blend: "normal", hardness } as const;
  if (target === "mask") {
    const value = tool === "eraser" ? 0 : options.maskValue;
    return { ...plain, color: `rgb(${value} ${value} ${value})` };
  }
  if (tool === "eraser") return { ...plain, paint: "checker" };
  if (tool === "clone" || tool === "heal") return { ...plain, paint: "source" };
  if (tool === "smudge") return { ...plain, paint: "smear", color: "#808080" };
  if (tool === "dodge") return { ...plain, opacity: opacity * 0.5, blend: "screen" };
  if (tool === "burn") return { ...plain, color: "#000000", opacity: opacity * 0.5, blend: "multiply" };
  return { ...plain, color: options.color };
}

/** ⭕️ The brush outline and source cross in layer coordinates under the view transform. */
export function guideGeometry(layerMatrix: readonly number[], camera: { x: number; y: number; zoom: number }, viewport: PixelExtent): string {
  const [a, b, c, d, e, f] = layerMatrix as [number, number, number, number, number, number], zoom = camera.zoom;
  return `matrix(${[a * zoom, b * zoom, c * zoom, d * zoom, (e - camera.x) * zoom + viewport.width / 2, (f - camera.y) * zoom + viewport.height / 2].join(", ")})`;
}

/** ✛️ A cross of `radius` layer pixels around `point` as an SVG path. */
export function crossPath(point: Point, radius: number): string {
  return `M ${point[0] - radius} ${point[1]} H ${point[0] + radius} M ${point[0]} ${point[1] - radius} V ${point[1] + radius}`;
}

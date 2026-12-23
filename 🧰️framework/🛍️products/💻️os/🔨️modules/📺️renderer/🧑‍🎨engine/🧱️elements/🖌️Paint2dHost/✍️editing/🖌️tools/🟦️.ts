/** 🖌️ The stroke tools of the pixel editor: which utility paints what, when it is refused, the clone source and the live preview. */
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
};
export type Point = readonly [number, number];
export type RetouchSource = { readonly layerId: string; readonly point: Point; readonly offset: Point | null };
export type ToolRefusal = "locked" | "pixelsOnly" | "noSource" | "contentLayer" | "alphaLocked";

/** 🎨️ The options a host paints with while the editor publishes none. */
export const DEFAULT_PAINT_TOOLS: PaintTools = { gradientShape: "linear", gradientDither: false, gradientStops: [], tonalRange: "midtones", shapeKind: "rectangle", shapeSides: 3 };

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
export function toolRefusal(tool: Tool, layer: { readonly id: string; readonly locked: boolean; readonly content?: boolean; readonly alphaLocked?: boolean }, target: "pixels" | "mask", source: RetouchSource | null): ToolRefusal | null {
  if (!isStrokeTool(tool) && tool !== "gradient" && tool !== "bucket" && tool !== "magicEraser") return null;
  if (layer.locked) return "locked";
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

/** 📤️ The one `retouchStroke` dispatch of a released stroke, positions on the 1/16 pixel grid. */
export function retouchStrokeArgs(tool: "clone" | "heal" | "smudge" | "dodge" | "burn", layerId: string, path: readonly Point[], offset: Point | null, tools: PaintTools) {
  const grid = (value: number) => Math.round(value * 16) / 16;
  return { layerId, kind: tool, offsetX: offset?.[0] ?? 0, offsetY: offset?.[1] ?? 0, range: tools.tonalRange, xs: path.map((point) => grid(point[0])), ys: path.map((point) => grid(point[1])) };
}

/** ⌨️ The keyboard stroke at the pixel cursor; smudge drags from the Shift-arrow anchor. */
export function keyboardStrokePath(tool: StrokeTool, cursor: PixelCursor, anchor: PixelCursor | null): readonly [Point, Point] {
  const center = (pixel: PixelCursor): Point => [pixel.x + 0.5, pixel.y + 0.5];
  return [center(tool === "smudge" ? (anchor ?? cursor) : cursor), center(cursor)];
}

/** 🌫️ Nested strokes, widest first, whose stacked coverage ramps linearly from the brush edge to the hard core. */
export function previewPasses(size: number, hardness: number, rings = 6): readonly { readonly width: number; readonly alpha: number }[] {
  const core = Math.min(1, Math.max(0, hardness));
  if (core >= 1) return [{ width: size, alpha: 1 }];
  return Array.from({ length: rings }, (_, ring) => ({ width: Math.max(0.5, size * (1 - (1 - core) * (ring / (rings - 1)))), alpha: 1 / (rings - ring) }));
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

/** 🔁️ Whether every frame redraws the whole path instead of only its new segments. */
export function redrawsWholePath(preview: StrokePreview, clipped: boolean): boolean {
  return clipped || preview.paint === "source" || preview.hardness < 1;
}

function trace(context: CanvasRenderingContext2D, path: readonly Point[], from: number): void {
  context.beginPath();
  context.moveTo(path[from]![0], path[from]![1]);
  for (let index = from; index < path.length; index++) context.lineTo(path[index]![0], path[index]![1]);
  context.stroke();
}

/** 🏁️ The transparency checkerboard an erased pixel preview shows. */
function checker(context: CanvasRenderingContext2D): string | CanvasPattern {
  const tile = document.createElement("canvas");
  tile.width = tile.height = 16;
  const ink = tile.getContext("2d");
  if (!ink) return "#ffffff";
  ink.fillStyle = "#ffffff";
  ink.fillRect(0, 0, 16, 16);
  ink.fillStyle = "#cccccc";
  ink.fillRect(0, 0, 8, 8);
  ink.fillRect(8, 8, 8, 8);
  return context.createPattern(tile, "repeat") ?? "#ffffff";
}

/** 🖊️ Draws `path` from sample `from` into a context already in layer pixel coordinates. */
export function paintStrokePreview(context: CanvasRenderingContext2D, preview: StrokePreview, path: readonly Point[], from: number, size: number, sources: { image?: CanvasImageSource | null; offset?: Point | null; clip?: CanvasImageSource | null }): void {
  context.lineCap = "round";
  context.lineJoin = "round";
  if (preview.paint === "smear" && sources.image) {
    const start = path[0]!;
    for (let index = Math.max(1, from); index < path.length; index++) {
      const point = path[index]!;
      context.save();
      context.beginPath();
      context.arc(point[0], point[1], size / 2, 0, Math.PI * 2);
      context.clip();
      context.drawImage(sources.image, point[0] - start[0], point[1] - start[1]);
      context.restore();
    }
  } else {
    context.strokeStyle = preview.paint === "checker" ? checker(context) : preview.color;
    for (const pass of previewPasses(size, preview.hardness)) {
      context.lineWidth = pass.width;
      context.globalAlpha = pass.alpha;
      trace(context, path, from);
    }
    context.globalAlpha = 1;
    if (preview.paint === "source" && sources.image && sources.offset) {
      context.globalCompositeOperation = "source-in";
      context.drawImage(sources.image, -sources.offset[0], -sources.offset[1]);
      context.globalCompositeOperation = "source-over";
    }
  }
  if (sources.clip) {
    context.globalCompositeOperation = "destination-in";
    context.drawImage(sources.clip, 0, 0);
    context.globalCompositeOperation = "source-over";
  }
}

/** ⭕️ The brush outline and source cross in layer coordinates under the view transform. */
export function guideGeometry(layerMatrix: readonly number[], camera: { x: number; y: number; zoom: number }, viewport: PixelExtent): string {
  const [a, b, c, d, e, f] = layerMatrix as [number, number, number, number, number, number], zoom = camera.zoom;
  return `matrix(${[a * zoom, b * zoom, c * zoom, d * zoom, (e - camera.x) * zoom + viewport.width / 2, (f - camera.y) * zoom + viewport.height / 2].join(" ")})`;
}

/** ✛️ A cross of `radius` layer pixels around `point` as an SVG path. */
export function crossPath(point: Point, radius: number): string {
  return `M ${point[0] - radius} ${point[1]} H ${point[0] + radius} M ${point[0]} ${point[1] - radius} V ${point[1] + radius}`;
}

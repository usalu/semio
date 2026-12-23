// #region 🧲️Header
/// <reference types="vite/client" />
/// <reference types="vitest/importMeta" />
/** 🖊️ `@semio-tech/framework-2d-js` — 2D drawing scene contracts, canvas raster, and export ports. */
// #endregion 🧲️Header
import { drawingTextLines, DRAWING_TEXT_LINE_HEIGHT } from "./📝️text/🟦️.ts";
export { drawingTextLines, drawingTextFallbackExtent, DRAWING_TEXT_LINE_HEIGHT, decodeDrawingTextLayout, encodeDrawingTextLayout, type DrawingTextFamily, type DrawingTextLayout } from "./📝️text/🟦️.ts";
export { PathFlattenJob, type PathFlattenInput, type FlatContour, type FlatContours, type PathFlattenProgress, type PathFlattenRetirement } from "./🛤️path/📏️flatten/🟦️.ts";
export { StrokeOutlineJob, type StrokeGeometryStyle, type StrokeOutlineInput, type StrokeOutlineProgress, type StrokeContours } from "./🛤️path/🖊️stroke/🟦️.ts";
export { BitmapTraceJob, traceBitmap, type BitmapTraceInput, type BitmapTraceProgress, type BitmapTraceOptions, type BitmapTraceRetirement, type BitmapTraceRetirementProgress } from "./🔍️trace/🟦️.ts";
export { BooleanJob, type BooleanOperand, type BooleanInput, type BooleanProgress, type BooleanRetirement, type BooleanRetirementProgress } from "./🔀️booleans/🟦️.ts";
export { PathBooleanJob, type PathBooleanOperand, type PathBooleanInput, type PathBooleanProgress, type PathBooleanRetirement, type PathBooleanRetirementProgress } from "./🔀️booleans/🛤️paths/🟦️.ts";


// #region 📐️Contracts
export * from "./📐️drawing-contract/🟦️.ts";
import { isDrawingRef, type DrawingNode, type DrawingScene, type FillStyle, type GradientStop, type PathSegment, type SceneNode, type StrokeStyle } from "./📐️drawing-contract/🟦️.ts";
// #endregion 📐️Contracts

// #region 📤️ExportPorts
/** 📄️ SVG serialization port for {@link DrawingScene}. */
export interface DrawingSvgExportPort {
  exportSvg(scene: DrawingScene): string;
}

/** 📕️ PDF serialization port for {@link DrawingScene}. */
export interface DrawingPdfExportPort {
  exportPdf(scene: DrawingScene): string;
}

/** 🖼️ PNG rasterization port for {@link DrawingScene}. */
export interface DrawingPngExportPort {
  exportPng(scene: DrawingScene): string;
}
// #endregion 📤️ExportPorts

// #region 🎨️CanvasRaster
const DRAWING_MITER_LIMIT = 10;

function rgbaCss(color: readonly number[]): string {
  return `rgba(${Math.round(color[0] * 255)},${Math.round(color[1] * 255)},${Math.round(color[2] * 255)},${color[3]})`;
}

function applyTransform(ctx: CanvasRenderingContext2D, transform: readonly [number, number, number, number, number, number]): void {
  const [a, b, c, d, e, f] = transform;
  ctx.transform(a, b, c, d, e, f);
}


function nodePath(node: DrawingNode): PathSegment[] {
  if (node.kind === "rect") {
    const { x, y, width, height } = node;
    return [{ kind: "move", to: [x, y] }, { kind: "line", to: [x + width, y] }, { kind: "line", to: [x + width, y + height] }, { kind: "line", to: [x, y + height] }, { kind: "close" }];
  }
  if (node.kind === "line")
    return [
      { kind: "move", to: [node.x1, node.y1] },
      { kind: "line", to: [node.x2, node.y2] },
    ];
  if (node.kind === "polygon" && node.points.length > 0) {
    const segments: PathSegment[] = [{ kind: "move", to: node.points[0]! }];
    for (let i = 1; i < node.points.length; i += 1) segments.push({ kind: "line", to: node.points[i]! });
    segments.push({ kind: "close" });
    return segments;
  }
  if (node.kind === "path") return [...node.segments];
  if (node.kind === "circle") return ellipsePath(node.cx, node.cy, node.r, node.r);
  if (node.kind === "ellipse") return ellipsePath(node.cx, node.cy, node.rx, node.ry);
  return [];
}

function ellipsePath(cx: number, cy: number, rx: number, ry: number): PathSegment[] {
  if (!(rx > 0 && ry > 0)) return [];
  const arc = (x: number): PathSegment => ({ kind: "arc", rx, ry, rotation: 0, largeArc: false, sweep: true, to: [x, cy] });
  return [{ kind: "move", to: [cx + rx, cy] }, arc(cx - rx), arc(cx + rx), { kind: "close" }];
}

/** 🪣️ Resolves constant gradient paint while preserving the last authored stop at tied offsets. */
export function constantGradientColor<T extends { readonly offset?: number; readonly color?: readonly number[] }>(stops: readonly T[], degenerate: boolean): T["color"] | readonly [0, 0, 0, 0] | undefined {
  if (stops.length === 0) return [0, 0, 0, 0];
  if (stops.length === 1) return stops[0]!.color;
  if (!degenerate) return undefined;
  let last = stops[0]!;
  for (const stop of stops) if ((stop.offset ?? 0) >= (last.offset ?? 0)) last = stop;
  return last.color;
}

type ResolvedPaint = { readonly color: readonly number[] } | { readonly gradient: Exclude<FillStyle, { readonly kind: "solid" }>; readonly stops: readonly GradientStop[] };

/** 🌈️ Resolves a fill as SVG does: stops keep their authored order, offsets clamp to 0..1 and never decrease, degenerate gradients are one color. */
function resolvePaint(fill: FillStyle): ResolvedPaint {
  if (fill.kind === "solid") return { color: fill.color };
  let floor = 0;
  const stops = fill.stops.map((stop) => ({ color: stop.color, offset: (floor = Math.min(1, Math.max(floor, stop.offset))) }));
  const constant = constantGradientColor(stops, fill.kind === "linearGradient" ? fill.x1 === fill.x2 && fill.y1 === fill.y2 : !(fill.r > 0));
  return constant ? { color: constant } : { gradient: fill, stops };
}

function paintFill(ctx: CanvasRenderingContext2D, fill: FillStyle): void {
  const paint = resolvePaint(fill);
  if ("color" in paint) {
    ctx.fillStyle = rgbaCss(paint.color);
    return;
  }
  const shape = paint.gradient;
  const gradient = shape.kind === "linearGradient" ? ctx.createLinearGradient(shape.x1, shape.y1, shape.x2, shape.y2) : ctx.createRadialGradient(shape.cx, shape.cy, 0, shape.cx, shape.cy, shape.r);
  for (const stop of paint.stops) gradient.addColorStop(stop.offset, rgbaCss(stop.color));
  ctx.fillStyle = gradient;
}

function visibleStroke(stroke: StrokeStyle | undefined): stroke is StrokeStyle {
  return stroke !== undefined && Number.isFinite(stroke.width) && stroke.width > 0;
}

function paintStroke(ctx: CanvasRenderingContext2D, stroke: StrokeStyle): void {
  ctx.strokeStyle = rgbaCss(stroke.color);
  ctx.lineWidth = stroke.width;
  ctx.lineCap = stroke.cap;
  ctx.lineJoin = stroke.join;
  ctx.miterLimit = DRAWING_MITER_LIMIT;
  ctx.setLineDash(stroke.dash ? [...stroke.dash] : []);
}

function cssFamily(family: string | undefined): string {
  return family === undefined ? "sans-serif" : `"${family}"`;
}

/** 🔗️ Rasterizes a {@link DrawingScene} to a PNG data URL. */
export function rasterizeDrawingSceneToPng(scene: DrawingScene): string {
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(1, Math.ceil(scene.width));
  canvas.height = Math.max(1, Math.ceil(scene.height));
  const ctx = canvas.getContext("2d");
  if (!ctx) throw new Error("canvas 2d unavailable");
  paintDrawingScene(ctx, scene);
  return canvas.toDataURL("image/png");
}

/** 🎨️ Paints a {@link DrawingScene} onto a 2D canvas context. */
export function paintDrawingScene(ctx: CanvasRenderingContext2D, scene: DrawingScene, options?: { readonly clear?: boolean }): void {
  const clear = options?.clear ?? true;
  if (clear) ctx.clearRect(0, 0, Math.max(1, scene.width), Math.max(1, scene.height));
  for (const entry of scene.nodes) {
    ctx.save();
    applyTransform(ctx, entry.transform);
    ctx.globalAlpha = entry.opacity ?? 1;
    if (entry.clip) ctx.clip(new Path2D(pathSegmentsToSvgD(entry.clip)));
    const segments = nodePath(entry.node);
    if (segments.length > 0) {
      const path = new Path2D(pathSegmentsToSvgD(segments));
      if (entry.fill) {
        paintFill(ctx, entry.fill);
        ctx.fill(path);
      }
      if (visibleStroke(entry.stroke)) {
        paintStroke(ctx, entry.stroke);
        ctx.stroke(path);
      }
    }
    if (entry.node.kind === "text") {
      ctx.font = `${entry.node.size}px ${cssFamily(entry.node.family)}`;
      ctx.textBaseline = entry.node.baseline ?? "alphabetic";
      ctx.textAlign = entry.node.anchor === "middle" ? "center" : entry.node.anchor === "end" ? "right" : "left";
      if (entry.fill) paintFill(ctx, entry.fill);
      if (visibleStroke(entry.stroke)) paintStroke(ctx, entry.stroke);
      let index = 0;
      for (const line of drawingTextLines(entry.node.content)) {
        const baseline = entry.node.y + index++ * entry.node.size * DRAWING_TEXT_LINE_HEIGHT;
        if (!line) continue;
        if (entry.fill) ctx.fillText(line, entry.node.x, baseline);
        if (visibleStroke(entry.stroke)) ctx.strokeText(line, entry.node.x, baseline);
      }
    }
    ctx.restore();
  }
}

/** ⏪️ {@link DrawingPngExportPort} backed by canvas readback. */
export const canvasDrawingPngExportPort: DrawingPngExportPort = {
  exportPng(scene) {
    return rasterizeDrawingSceneToPng(scene);
  },
};

/** 🌐️ Rasterizes SVG markup to a PNG data URL in the browser. */
export async function rasterizeSvgMarkupToPngDataUrl(svg: string, width: number, height: number): Promise<string> {
  if (typeof document === "undefined") {
    return `data:image/png;base64,`;
  }
  return await new Promise((resolve, reject) => {
    const image = new Image();
    image.onload = () => {
      const canvas = document.createElement("canvas");
      canvas.width = width;
      canvas.height = height;
      const ctx = canvas.getContext("2d");
      if (!ctx) {
        reject(new Error("canvas 2d unavailable"));
        return;
      }
      ctx.drawImage(image, 0, 0, width, height);
      resolve(canvas.toDataURL("image/png"));
    };
    image.onerror = () => reject(new Error("svg rasterize failed"));
    image.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
  });
}

/** 📂️ Serializes path segments to an SVG `d` attribute. */
export function pathSegmentsToSvgD(segments: readonly PathSegment[]): string {
  let d = "";
  for (const segment of segments) {
    if (segment.kind === "move") d += `M ${segment.to[0]} ${segment.to[1]} `;
    else if (segment.kind === "line") d += `L ${segment.to[0]} ${segment.to[1]} `;
    else if (segment.kind === "quad") d += `Q ${segment.ctrl[0]} ${segment.ctrl[1]} ${segment.to[0]} ${segment.to[1]} `;
    else if (segment.kind === "cubic") d += `C ${segment.ctrl1[0]} ${segment.ctrl1[1]} ${segment.ctrl2[0]} ${segment.ctrl2[1]} ${segment.to[0]} ${segment.to[1]} `;
    else if (segment.kind === "arc") d += `A ${segment.rx} ${segment.ry} ${segment.rotation} ${segment.largeArc ? 1 : 0} ${segment.sweep ? 1 : 0} ${segment.to[0]} ${segment.to[1]} `;
    else if (segment.kind === "close") d += "Z ";
  }
  return d.trim();
}

function xmlText(text: string): string {
  return text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
}

function svgFill(fill: FillStyle, id: string): { readonly defs: string; readonly paint: string } {
  const paint = resolvePaint(fill);
  if ("color" in paint) return { defs: "", paint: rgbaCss(paint.color) };
  const shape = paint.gradient;
  const stops = paint.stops.map((stop) => `<stop offset="${stop.offset}" stop-color="${rgbaCss(stop.color)}"/>`).join("");
  const geometry = shape.kind === "linearGradient" ? `x1="${shape.x1}" y1="${shape.y1}" x2="${shape.x2}" y2="${shape.y2}"` : `cx="${shape.cx}" cy="${shape.cy}" r="${shape.r}"`;
  return { defs: `<${shape.kind} id="${id}" gradientUnits="userSpaceOnUse" ${geometry}>${stops}</${shape.kind}>`, paint: `url(#${id})` };
}

function svgStroke(stroke: StrokeStyle | undefined): string {
  if (!visibleStroke(stroke)) return "";
  const dash = stroke.dash?.length ? ` stroke-dasharray="${stroke.dash.join(" ")}"` : "";
  return ` stroke="${rgbaCss(stroke.color)}" stroke-width="${stroke.width}" stroke-linecap="${stroke.cap}" stroke-linejoin="${stroke.join}" stroke-miterlimit="${DRAWING_MITER_LIMIT}"${dash}`;
}

const SVG_BASELINES = { alphabetic: "alphabetic", middle: "central", top: "text-before-edge", bottom: "text-after-edge" } as const;

function svgSceneNode(entry: SceneNode, index: number): string {
  const node = entry.node;
  const segments = nodePath(node);
  if (segments.length === 0 && node.kind !== "text") return "";
  const fill = entry.fill ? svgFill(entry.fill, `fill${index}`) : { defs: "", paint: "none" };
  const clip = entry.clip ? `<clipPath id="clip${index}"><path d="${pathSegmentsToSvgD(entry.clip)}"/></clipPath>` : "";
  const style = `fill="${fill.paint}"${svgStroke(entry.stroke)}`;
  let shape = "";
  if (node.kind === "text") {
    let line = 0;
    for (const content of drawingTextLines(node.content)) {
      const baseline = node.y + line++ * node.size * DRAWING_TEXT_LINE_HEIGHT;
      if (content) shape += `<text x="${node.x}" y="${baseline}" font-family="${xmlText(node.family ?? "sans-serif")}" font-size="${node.size}" text-anchor="${node.anchor ?? "start"}" dominant-baseline="${SVG_BASELINES[node.baseline ?? "alphabetic"]}" xml:space="preserve" ${style}>${xmlText(content)}</text>`;
    }
  } else shape = `<path d="${pathSegmentsToSvgD(segments)}" ${style}/>`;
  const clipped = entry.clip ? ` clip-path="url(#clip${index})"` : "";
  return `${fill.defs}${clip}<g transform="matrix(${entry.transform.join(" ")})" opacity="${entry.opacity ?? 1}"${clipped}>${shape}</g>`;
}

/** 🖍️ Serializes a {@link DrawingScene} to SVG markup that paints like {@link paintDrawingScene}. */
export function drawingSceneToSvgMarkup(scene: DrawingScene): string {
  const width = Math.max(1, scene.width);
  const height = Math.max(1, scene.height);
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" width="${width}" height="${height}">${scene.nodes.map(svgSceneNode).join("")}</svg>`;
}
// #endregion 🎨️CanvasRaster

// #region 🎬️PreviewPayload
/** 🎬️ Parses a worker preview payload into a {@link DrawingScene}. */
export function drawingSceneFromPreviewPayload(payload: unknown): DrawingScene | undefined {
  if (!payload || typeof payload !== "object" || Array.isArray(payload)) return undefined;
  const record = payload as DrawingScene & { error?: string };
  if (typeof record.error === "string" || !Array.isArray(record.nodes)) return undefined;
  if (typeof record.width !== "number" || typeof record.height !== "number") return undefined;
  return record;
}
// #endregion 🎬️PreviewPayload

// #region 🧪️Tests
if (import.meta.vitest) {
  const { registerTests1 } = await import("./🧪️tests/🧪️semio-tech-framework-2d-js/🟦️.ts");
  await registerTests1(import.meta.vitest, { canvasDrawingPngExportPort, drawingSceneFromPreviewPayload, isDrawingRef }, { directory: import.meta.dirname, url: import.meta.url });
}
// #endregion 🧪️Tests

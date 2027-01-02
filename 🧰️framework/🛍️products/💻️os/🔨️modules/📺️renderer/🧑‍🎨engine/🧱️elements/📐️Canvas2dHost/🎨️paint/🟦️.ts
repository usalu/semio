/** 🎨️ Platform canvas painting for typed scene geometry and authored appearance. */
import { canvasInkCss, type CanvasInk, type CanvasInkPalette } from "../🖋️ink/🟦️.ts";
import { effectOutsets, effectSpread, type CompositeEffect } from "@semio-tech/framework/pixels/compositing";
import { effectFilter, filterSurface, surfaceEffect, type CanvasEffectCache, type EffectBox } from "./✨️effects/🟦️.ts";
export { CanvasEffectCache, effectFilter, surfaceEffect, type EffectBox } from "./✨️effects/🟦️.ts";
import { pathSegmentsToSvgD, drawingTextLines, DRAWING_TEXT_LINE_HEIGHT, constantGradientColor, type PathSegment } from "@semio-tech/framework/2d";
import { includePathExtremaV1 } from "../../../../../../../../🔨️modules/◻️2d/🛤️path/📐️bounds/🟦️.ts";
import { countRuntime } from "../../../../../../../../🔨️modules/🎭️actor/🩺️diagnostics/🟦️.ts";

type CanvasPoint = readonly [x: number, y: number];

type CanvasGradientStop = { readonly offset?: number; readonly color?: readonly number[] };

export type CanvasCompositingGroup = {readonly id:string;readonly opacity:number;readonly blendMode:string;readonly effect?:CompositeEffect};

export type CanvasSceneNode = {
  readonly groups?:readonly CanvasCompositingGroup[];
  readonly x?: number;
  readonly y?: number;
  readonly width?: number;
  readonly height?: number;
  readonly transform?: readonly number[];
  readonly clipRect?: readonly [x: number, y: number, width: number, height: number];
  readonly clipPolygons?: readonly (readonly [CanvasPoint, CanvasPoint, CanvasPoint, CanvasPoint])[];
  readonly clipPaths?: readonly { readonly segments: readonly PathSegment[]; readonly fillRule?: "nonzero" | "evenodd" }[];
  readonly segments?: readonly PathSegment[];
  readonly fill?: {
    readonly kind?: string;
    readonly color?: readonly number[];
    readonly ink?: CanvasInk;
    readonly x1?: number;
    readonly y1?: number;
    readonly x2?: number;
    readonly y2?: number;
    readonly cx?: number;
    readonly cy?: number;
    readonly r?: number;
    readonly angle?: number;
    readonly stops?: readonly CanvasGradientStop[];
    /** 🧱️ Raster source key, tile size and tile-to-layer transform of a `pattern` fill. */
    readonly asset?: string;
    readonly opacity?: number;
    readonly width?: number;
    readonly height?: number;
    readonly transform?: readonly number[];
  };
  readonly stroke?: { readonly paint?: CanvasSceneNode["fill"]; readonly color?: readonly number[]; readonly ink?: CanvasInk; readonly width?: number; readonly dash?: readonly number[]; readonly dashOffset?: number; readonly miterLimit?: number; readonly cap?: string; readonly join?: string; readonly screenSpace?: boolean };
  readonly opacity?: number;
  readonly blendMode?: string;
  readonly fillRule?: string;
  readonly visible?: boolean;
  /** 📌️ `x`/`y` and lengths are CSS px from the viewport's top left corner, whatever the camera shows. */
  readonly viewportAnchored?: boolean;
  readonly text?: { readonly content?: string; readonly size?: number; readonly fontFamily: "Anta"|"Kelly Slab"|"Share Tech Mono"|"Noto Emoji" };
  /** `crop` is the shown part `[left, top, width, height]` of the image as fractions of its pixels; `originalWindow` is the
   * same for the stored original `src` was cut from. */
  readonly image?: { readonly assetId?: string; readonly src?: string; readonly width?: number; readonly height?: number; readonly crop?: readonly [number, number, number, number]; readonly originalWindow?: readonly [number, number, number, number] };
  /** 📷️ The stored original of this picture, and how its preview's pixels were treated. */
  readonly documentOriginal?: { readonly linkId: string; readonly hash: string; readonly grayscale?: boolean; readonly opacity?: number };
};

function rgbaToCss(color: readonly number[] | undefined, opacity = 1): string {
  if (!color || color.length < 3) return `rgba(148, 163, 184, ${opacity})`;
  const alpha = (color[3] ?? 1) * opacity;
  return `rgba(${color[0]! * 255}, ${color[1]! * 255}, ${color[2]! * 255}, ${alpha})`;
}

function inkToCss(inks: CanvasInkPalette | undefined, ink: CanvasInk, opacity: number): string {
  if (!inks) throw new Error("Canvas ink requires a theme ink palette");
  return canvasInkCss(inks, ink, opacity);
}

/** 🎨️ Maps a `draw.document` blend mode to its `GlobalCompositeOperation` equivalent (16 modes, matches `DRAW_BLEND_MODES`). */
const BLEND_MODE_TO_COMPOSITE: Readonly<Record<string, GlobalCompositeOperation>> = {
  normal: "source-over",
  multiply: "multiply",
  screen: "screen",
  overlay: "overlay",
  darken: "darken",
  lighten: "lighten",
  colorDodge: "color-dodge",
  colorBurn: "color-burn",
  hardLight: "hard-light",
  softLight: "soft-light",
  difference: "difference",
  exclusion: "exclusion",
  hue: "hue",
  saturation: "saturation",
  color: "color",
  luminosity: "luminosity",
  maskAlpha: "destination-in",
  maskLuminance: "destination-in",
};

function blendModeToComposite(mode: string | undefined): GlobalCompositeOperation {
  return BLEND_MODE_TO_COMPOSITE[mode ?? "normal"] ?? "source-over";
}

/** 🪣️ Resolves a fill record into a canvas paint — solid color or gradient (linear/radial/conic, in local layer coordinates). */
type PatternReuse = { image?: HTMLImageElement; values?: readonly number[]; pattern?: CanvasPattern };

function sameLinearGradient(a: CanvasSceneNode["fill"], b: CanvasSceneNode["fill"]): boolean {
  if (!a || !b || a.ink || b.ink || a.kind !== "linearGradient" || b.kind !== "linearGradient") return false;
  if (!Object.is(a.x1, b.x1) || !Object.is(a.y1, b.y1) || !Object.is(a.x2, b.x2) || !Object.is(a.y2, b.y2)) return false;
  const left = a.stops, right = b.stops;
  return !!left && !!right && left.length === right.length && left.every((stop, index) => {
    const other = right[index]!;
    return Object.is(stop.offset, other.offset) && (stop.color === other.color || !!stop.color && !!other.color && stop.color.length === other.color.length && stop.color.every((value, i) => Object.is(value, other.color![i])));
  });
}

function fillStyleToPaint(ctx: CanvasRenderingContext2D, fill: CanvasSceneNode["fill"], opacity: number, inks: CanvasInkPalette | undefined, tile: (asset: string) => HTMLImageElement | undefined, reuse?: PatternReuse): string | CanvasGradient | CanvasPattern | null {
  if (!fill) return null;
  if (fill.ink) return inkToCss(inks, fill.ink, opacity);
  if (fill.kind === "pattern") {
    const image = fill.asset === undefined ? undefined : tile(fill.asset);
    if (!image) return null;
    const [a = 1, b = 0, c = 0, d = 1, e = 0, f = 0] = fill.transform ?? [];
    const sx = (fill.width ?? image.naturalWidth) / image.naturalWidth, sy = (fill.height ?? image.naturalHeight) / image.naturalHeight;
    const values = reuse ? [a, b, c, d, e, f, sx, sy] : undefined;
    if (reuse?.image === image && reuse.values?.every((value, index) => Object.is(value, values![index]))) return reuse.pattern ?? null;
    const pattern = ctx.createPattern(image, "repeat");
    if (!pattern) return null;
    pattern.setTransform(new DOMMatrix([a, b, c, d, e, f]).scaleSelf(sx, sy));
    if (reuse) { reuse.image = image; reuse.values = values; reuse.pattern = pattern; }
    return pattern;
  }
  if (fill.kind === "linearGradient" || fill.kind === "radialGradient") {
    const degenerate = fill.kind === "linearGradient" ? (fill.x1 ?? 0) === (fill.x2 ?? 0) && (fill.y1 ?? 0) === (fill.y2 ?? 0) : (fill.r ?? 0) <= 0;
    const constant = constantGradientColor(fill.stops ?? [], degenerate);
    if (constant) return rgbaToCss(constant, opacity);
  }
  if (fill.kind === "linearGradient" && fill.stops?.length) {
    const gradient = ctx.createLinearGradient(fill.x1 ?? 0, fill.y1 ?? 0, fill.x2 ?? 0, fill.y2 ?? 0);
    for (const stop of fill.stops) gradient.addColorStop(Math.min(1, Math.max(0, stop.offset ?? 0)), rgbaToCss(stop.color, opacity));
    return gradient;
  }
  if (fill.kind === "radialGradient" && fill.stops?.length) {
    const gradient = ctx.createRadialGradient(fill.cx ?? 0, fill.cy ?? 0, 0, fill.cx ?? 0, fill.cy ?? 0, Math.max(fill.r ?? 0, 0));
    for (const stop of fill.stops) gradient.addColorStop(Math.min(1, Math.max(0, stop.offset ?? 0)), rgbaToCss(stop.color, opacity));
    return gradient;
  }
  if (fill.kind === "conicGradient" && fill.stops?.length) {
    const gradient = ctx.createConicGradient(fill.angle ?? 0, fill.cx ?? 0, fill.cy ?? 0);
    for (const stop of fill.stops) gradient.addColorStop(Math.min(1, Math.max(0, stop.offset ?? 0)), rgbaToCss(stop.color, opacity));
    return gradient;
  }
  if (fill.color) return rgbaToCss(fill.color, opacity);
  return null;
}

/** 🖊️ Builds a `Path2D` from the full (possibly multi-contour) segment list — evenodd fill handles holes correctly across contours. */
export function buildScenePath(segments: CanvasSceneNode["segments"]): Path2D | null {
  if (!segments?.length) return null;
  countRuntime("canvas.path");
  return new Path2D(pathSegmentsToSvgD(segments));
}

const scenePaths = new WeakMap<readonly PathSegment[], Path2D>();

/** 🖌️ Shares private paint paths while the immutable segment list belongs to a scene. */
function scenePath(segments: CanvasSceneNode["segments"]): Path2D | null {
  if (!segments?.length) return null;
  const cached = scenePaths.get(segments);
  if (cached && cached instanceof Path2D) return cached;
  const path = buildScenePath(segments);
  if (path) scenePaths.set(segments, path);
  return path;
}

function applySceneTransform(ctx: CanvasRenderingContext2D, transform: readonly number[] | undefined): void {
  if (!transform || transform.length < 6) return;
  const [a, b, c, d, e, f] = transform;
  ctx.transform(a ?? 1, b ?? 0, c ?? 0, d ?? 1, e ?? 0, f ?? 0);
}

/** 🖼️ `complete` alone is NOT "this image can be drawn": it turns true for a FAILED load too, and
 * `drawImage` on a broken element throws an uncaught `InvalidStateError` that surfaces as a page
 * error (measured on 🎞️animate, whose demo deck names a source the dev server does not serve — five
 * of its six remaining console faults). A decoded raster always reports a non-zero `naturalWidth`. */
export function isDecodedImage(image: HTMLImageElement | undefined): image is HTMLImageElement {
  return Boolean(image?.complete) && (image?.naturalWidth ?? 0) > 0;
}

/** 📏️ The factor a local stroke length is divided by so it spans `stroke.width` CSS px whatever the camera and node transform: `√|det|` of the current matrix over the pixel ratio. */
function screenSpaceStrokeScale(ctx: CanvasRenderingContext2D, pixelRatio: number): number {
  const { a, b, c, d } = ctx.getTransform();
  const scale = Math.sqrt(Math.abs(a * d - b * c)) / pixelRatio;
  return scale > 0 && Number.isFinite(scale) ? scale : 1;
}

/** 📏️ Conservative local extent of the stroke used to frame painted text. */
export function canvasStrokeExtentV1(stroke: CanvasSceneNode["stroke"]): number {
  if (!stroke) return 0;
  const width = stroke.width ?? 1;
  if (!Number.isFinite(width) || width <= 0) return 0;
  if (stroke.join !== undefined && stroke.join !== "miter") return width / 2;
  const limit = stroke.miterLimit;
  return width * Math.max(1, Number.isFinite(limit) && limit! > 0 ? limit! : 10) / 2;
}

/** 📏️ Resolves the two local dimensions painted by the image node. */
export function canvasImageSizeV1(layer: CanvasSceneNode): readonly [number, number] {
  return [layer.image?.width ?? layer.width ?? 64, layer.image?.height ?? layer.height ?? 64];
}

/** 🖼️ Resolves the current raster source for a scene image. */
export function canvasImageSource(layer: CanvasSceneNode, rasterSources?: ReadonlyMap<string, string>): string | undefined {
  const image = layer.image;
  return image?.assetId === undefined ? image?.src : rasterSources?.get(image.assetId);
}

/** 🔍️ Draws an image node from its stored original in place of its preview: the part the node shows, gray and faded as
 * the preview's pixels are. */
export function drawCanvasOriginalV1(ctx: CanvasRenderingContext2D, layer: CanvasSceneNode, original: HTMLImageElement, imageCache: ReadonlyMap<string, HTMLImageElement>, pixelRatio?: number, rasterSources?: ReadonlyMap<string, string>, inks?: CanvasInkPalette): void {
  const look = layer.documentOriginal;
  const node = { ...layer, image: { ...layer.image, crop: layer.image?.originalWindow ?? layer.image?.crop }, opacity: (layer.opacity ?? 1) * (look?.opacity ?? 1) };
  ctx.save();
  if (look?.grayscale) ctx.filter = "grayscale(1)";
  drawSceneNode(ctx, node, imageCache, pixelRatio, rasterSources, inks, original);
  ctx.restore();
}

export function drawSceneNode(ctx: CanvasRenderingContext2D, layer: CanvasSceneNode, imageCache: ReadonlyMap<string, HTMLImageElement>, pixelRatio = 1, rasterSources?: ReadonlyMap<string, string>, inks?: CanvasInkPalette, original?: HTMLImageElement): void {
  if (layer.viewportAnchored) {
    ctx.save();
    ctx.setTransform(pixelRatio, 0, 0, pixelRatio, 0, 0);
    drawSceneNode(ctx, { ...layer, viewportAnchored: false }, imageCache, pixelRatio, rasterSources, inks, original);
    ctx.restore();
    return;
  }
  if (layer.visible === false) return;
  const clipRect = layer.clipRect;
  if (clipRect && (!clipRect.every(Number.isFinite) || clipRect[2] <= 0 || clipRect[3] <= 0)) return;
  const opacity = layer.opacity ?? 1;
  ctx.save();
  if (clipRect) {
    const clip = new Path2D();
    clip.rect(...clipRect);
    ctx.clip(clip);
  }
  ctx.globalCompositeOperation = blendModeToComposite(layer.blendMode);
  for (const polygon of layer.clipPolygons ?? []) {
    if (polygon.length !== 4 || polygon.some(point => point.length !== 2 || !point.every(Number.isFinite))) {
      ctx.restore();
      return;
    }
    const [first, ...rest] = polygon;
    const clip = new Path2D();
    clip.moveTo(...first);
    for (const point of rest) clip.lineTo(...point);
    clip.closePath();
    ctx.clip(clip);
  }
  for (const shape of layer.clipPaths ?? []) {
    const clip = scenePath(shape.segments);
    if (!clip) {
      ctx.restore();
      return;
    }
    ctx.clip(clip, shape.fillRule === "evenodd" ? "evenodd" : "nonzero");
  }
  applySceneTransform(ctx, layer.transform);
  const tile = (asset: string): HTMLImageElement | undefined => {
    const source = rasterSources?.get(asset);
    const image = source === undefined ? undefined : imageCache.get(source);
    return isDecodedImage(image) ? image : undefined;
  };
  /** 🫧️ Colour paints carry the layer opacity themselves; a pattern takes it from the context and keeps its pixels unsmoothed. */
  const painted = (paint: CanvasSceneNode["fill"], draw: () => void): void => {
    if (paint?.kind !== "pattern" || paint.asset === undefined || !tile(paint.asset)) return draw();
    const alpha = ctx.globalAlpha, smoothing = ctx.imageSmoothingEnabled;
    ctx.globalAlpha = alpha * opacity * (paint.opacity ?? 1);
    ctx.imageSmoothingEnabled = false;
    draw();
    ctx.globalAlpha = alpha;
    ctx.imageSmoothingEnabled = smoothing;
  };
  const normal = layer.blendMode === undefined || layer.blendMode === "normal";
  const zeroColor = (color: readonly number[] | undefined) => !!color && color.length >= 3 && color[3] === 0;
  const transparent = (paint: CanvasSceneNode["fill"]) => normal && !paint?.ink && (paint?.kind === "pattern" && paint.opacity === 0 || (paint?.kind === undefined || paint.kind === "solid") && zeroColor(paint?.color) || (paint?.kind === "linearGradient" || paint?.kind === "radialGradient" || paint?.kind === "conicGradient") && !!paint.stops?.length && paint.stops.every(stop => zeroColor(stop.color)));
  const fill = transparent(layer.fill) ? undefined : layer.fill;
  const patternReuse: PatternReuse | undefined = fill?.kind === "pattern" && layer.stroke?.paint?.kind === "pattern" ? {} : undefined;
  const fillPaint = fillStyleToPaint(ctx, fill, opacity, inks, tile, patternReuse);
  const strokeWidth = layer.stroke?.width ?? 1;
  const hasStroke = Boolean(layer.stroke && Number.isFinite(strokeWidth) && strokeWidth > 0 && (layer.stroke.ink || !transparent(layer.stroke.paint) && !(normal && !layer.stroke.paint && zeroColor(layer.stroke.color))));
  if (fillPaint) ctx.fillStyle = fillPaint;
  if (hasStroke) {
    ctx.strokeStyle = layer.stroke!.ink ? inkToCss(inks, layer.stroke!.ink, opacity) : (fillPaint && sameLinearGradient(fill, layer.stroke!.paint) ? fillPaint : fillStyleToPaint(ctx, layer.stroke!.paint, opacity, inks, tile, patternReuse)) ?? rgbaToCss(layer.stroke!.color, opacity * (layer.stroke!.paint?.kind === "pattern" ? layer.stroke!.paint.opacity ?? 1 : 1));
    const unit = layer.stroke!.screenSpace === true ? 1 / screenSpaceStrokeScale(ctx, pixelRatio) : 1;
    ctx.lineWidth = strokeWidth * unit;
    ctx.lineCap = (layer.stroke!.cap as CanvasLineCap) ?? "butt";
    ctx.lineJoin = (layer.stroke!.join as CanvasLineJoin) ?? "miter";
    ctx.setLineDash(layer.stroke!.dash ? layer.stroke!.dash.map((length) => length * unit) : []);
    ctx.lineDashOffset = (layer.stroke!.dashOffset ?? 0) * unit;
    ctx.miterLimit = layer.stroke!.miterLimit ?? 10;
  }
  const path = fillPaint || hasStroke ? scenePath(layer.segments) : null;
  if (path) {
    if (fillPaint) painted(layer.fill, () => ctx.fill(path, layer.fillRule === "nonzero" ? "nonzero" : "evenodd"));
    if (hasStroke) painted(layer.stroke!.paint, () => ctx.stroke(path));
  }
  if (layer.text?.content) {
    if (!["Anta","Kelly Slab","Share Tech Mono","Noto Emoji"].includes(layer.text.fontFamily)) throw new Error("Canvas text requires an explicit catalog family");
    const size = layer.text.size ?? 14;
    ctx.font = `${size}px "${layer.text.fontFamily}"`;
    ctx.textBaseline = "alphabetic";
    ctx.textAlign = "left";
    let index = 0;
    for (const line of drawingTextLines(layer.text.content)) {
      const baseline = (layer.y ?? 0) + size + index++ * size * DRAWING_TEXT_LINE_HEIGHT;
      if (!line) continue;
      if (fillPaint) painted(layer.fill, () => ctx.fillText(line, layer.x ?? 0, baseline));
      if (hasStroke) painted(layer.stroke!.paint, () => ctx.strokeText(line, layer.x ?? 0, baseline));
    }
  }
  const source = canvasImageSource(layer, rasterSources);
  if (layer.image && (source || original)) {
    const [width, height] = canvasImageSizeV1(layer);
    const image = original ?? (source ? imageCache.get(source) : undefined);
    if (isDecodedImage(image)) {
      ctx.globalAlpha = opacity;
      const crop = layer.image.crop;
      if (crop) ctx.drawImage(image, crop[0] * image.naturalWidth, crop[1] * image.naturalHeight, crop[2] * image.naturalWidth, crop[3] * image.naturalHeight, 0, 0, width, height);
      else ctx.drawImage(image, 0, 0, width, height);
      ctx.globalAlpha = 1;
    }
  }
  ctx.restore();
}


/** 🎭️ Turns a painted matte into the coverage a luminance mask reads: alpha times the sRGB luminance of the CSS masking model. */
function luminanceToAlpha(ctx: CanvasRenderingContext2D): void {
  const image = ctx.getImageData(0, 0, ctx.canvas.width, ctx.canvas.height), data = image.data;
  for (let at = 0; at < data.length; at += 4) data[at + 3] = Math.round(data[at + 3]! * (0.2126 * data[at]! + 0.7152 * data[at + 1]! + 0.0722 * data[at + 2]!) / 255);
  ctx.putImageData(image, 0, 0);
}

type ContentAffine = readonly [a: number, b: number, c: number, d: number, e: number, f: number];
type ContentGeometry = readonly [...ContentAffine, stroke: number, width: number, height: number, miter: number];
type MeasureContent = (segments: readonly PathSegment[] | undefined, geometry: ContentGeometry) => EffectBox;

const measureContent: MeasureContent = (segments, geometry) => {
  const [a, b, c, d, e, f, stroke, width, height, miter] = geometry;
  let left = Infinity, top = Infinity, right = -Infinity, bottom = -Infinity;
  const pad = stroke * Math.max(4, miter / 2) * Math.sqrt(a * a + b * b + c * c + d * d);
  const include = (x: number, y: number) => {
    left = Math.min(left, x - pad);
    top = Math.min(top, y - pad);
    right = Math.max(right, x + pad);
    bottom = Math.max(bottom, y + pad);
  };
  if (width && height) {
    include(e, f);
    include(a * width + e, b * width + f);
    include(c * height + e, d * height + f);
    include(a * width + c * height + e, b * width + d * height + f);
  }
  if (segments?.length) includePathExtremaV1(segments, geometry, include);
  return [left, top, right, bottom];
};

function contentBox(layers: readonly CanvasSceneNode[], measure: MeasureContent, firstNestedGroup?: number): EffectBox | null {
  let left = Infinity, top = Infinity, right = -Infinity, bottom = -Infinity;
  for (const layer of layers) {
    if (layer.visible === false || layer.viewportAnchored) continue;
    const size = layer.image && canvasImageSizeV1(layer);
    const width = size?.[0] ?? 0, height = size?.[1] ?? 0, segments = layer.segments;
    if (layer.text || (!segments?.length && !(width && height))) return null;
    const [a = 1, b = 0, c = 0, d = 1, e = 0, f = 0] = layer.transform ?? [];
    const limit = layer.stroke?.miterLimit;
    const miter = layer.stroke?.join === undefined || layer.stroke.join === "miter" ? (Number.isFinite(limit) && limit! > 0 ? limit! : 10) : 1;
    const box = measure(segments, [a, b, c, d, e, f, layer.stroke?.width ?? 0, width, height, miter]);
    let padLeft = 0, padTop = 0, padRight = 0, padBottom = 0;
    if (firstNestedGroup !== undefined && layer.groups) {
      for (let depth = firstNestedGroup; depth < layer.groups.length; depth++) {
        const effect = layer.groups[depth]!.effect;
        if (!effect) continue;
        const [left, top, right, bottom] = effectOutsets(effect);
        padLeft += left;
        padTop += top;
        padRight += right;
        padBottom += bottom;
      }
    }
    left = Math.min(left, box[0] - padLeft);
    top = Math.min(top, box[1] - padTop);
    right = Math.max(right, box[2] + padRight);
    bottom = Math.max(bottom, box[3] + padBottom);
  }
  return [left, top, right, bottom];
}

/** 📦️ Measures authored scene geometry, returning null when a layer has no computable extent. */
export function canvasContentBox(layers: readonly CanvasSceneNode[], firstNestedGroup?: number): EffectBox | null {
  return contentBox(layers, measureContent, firstNestedGroup);
}

/** 📐️ Reuses bounds for immutable path records owned by one retained scene reader. */
export function createRetainedCanvasContentBox(): typeof canvasContentBox {
  const paths = new WeakMap<readonly PathSegment[], { readonly geometry: ContentGeometry; readonly box: EffectBox }>();
  const measure: MeasureContent = (segments, geometry) => {
    if (!segments?.length) return measureContent(segments, geometry);
    const previous = paths.get(segments);
    if (previous?.geometry.every((value, index) => Object.is(value, geometry[index]))) return previous.box;
    const box = measureContent(segments, geometry);
    paths.set(segments, { geometry, box });
    return box;
  };
  return (layers, firstNestedGroup) => contentBox(layers, measure, firstNestedGroup);
}

/** ✨️ What a repaint shares with the effect cache: whether a gesture is dragging, and what else changes the picture. */
export type CanvasEffectPass={readonly cache:CanvasEffectCache;readonly draft:boolean;readonly stamp:string;readonly level?:number;readonly parentScope?:string;readonly contentBounds?:typeof canvasContentBox};

/** 🧩️ Paints isolated group and leaf scopes with viewport-aligned reusable surfaces. */
export function paintCompositedLayers<T extends CanvasSceneNode>(root:CanvasRenderingContext2D,layers:readonly T[],paint:(ctx:CanvasRenderingContext2D,layer:T,index:number)=>void,allocate:(depth:number,width:number,height:number)=>CanvasRenderingContext2D,effects?:CanvasEffectPass):void {
  let previous:readonly CanvasCompositingGroup[]=[];
  const opened=new Set<string>();
  const activeEffects=effects && !effects.level ? new Set<string>() : undefined;
  const commonDepth=(a:readonly CanvasCompositingGroup[],b:readonly CanvasCompositingGroup[])=>{
    let depth=0;
    while(depth<a.length && depth<b.length && a[depth]!.id===b[depth]!.id && a[depth]!.opacity===b[depth]!.opacity && a[depth]!.blendMode===b[depth]!.blendMode) depth++;
    return depth;
  };
  for(const layer of layers) {
    const groups=layer.groups??[],common=commonDepth(previous,groups);
    for(const group of groups.slice(common)) {
      if(typeof group.id!=="string" || !group.id || opened.has(group.id) || !Number.isFinite(group.opacity) || group.opacity<0 || group.opacity>1 || !Object.hasOwn(BLEND_MODE_TO_COMPOSITE,group.blendMode)) throw new Error("Invalid canvas compositing hierarchy");
      opened.add(group.id);
    }
    if(layer.visible!==false) for(const group of groups) { if(group.opacity===0&&group.blendMode==="normal") break; if(group.effect) activeEffects?.add(group.id); }
    if(!Number.isFinite(layer.opacity??1)) throw new Error("Canvas opacity must be finite");
    previous=groups;
  }
  if(activeEffects) effects?.cache.retain(activeEffects);
  const camera=root.getTransform(),width=root.canvas.width,height=root.canvas.height;
  const cached=effects!==undefined&&camera.b===0&&camera.c===0&&camera.a>0&&camera.d>0;
  const margin=cached?0:Math.min(1024,layers.reduce((most,layer)=>Math.max(most,(layer.groups??[]).reduce((total,group)=>total+(group.effect?effectSpread(surfaceEffect(group.effect,camera)):0),0)),0));
  const scopes:{group:CanvasCompositingGroup;ctx:CanvasRenderingContext2D}[]=[];
  const surface=(depth:number)=>{
    const ctx=allocate(depth,width+2*margin,height+2*margin);
    ctx.setTransform(1,0,0,1,0,0);ctx.globalAlpha=1;ctx.globalCompositeOperation="source-over";ctx.clearRect(0,0,width+2*margin,height+2*margin);
    ctx.setTransform(camera.a,camera.b,camera.c,camera.d,camera.e+margin,camera.f+margin);
    return ctx;
  };
  const draw=(target:CanvasRenderingContext2D,bitmap:HTMLCanvasElement,opacity:number,blendMode:string,filter?:string)=>{
    const at=target===root&&margin?-margin:0;
    target.save();if(filter) target.filter=filter;target.setTransform(1,0,0,1,0,0);target.globalAlpha=Math.min(1,Math.max(0,opacity));target.globalCompositeOperation=blendModeToComposite(blendMode);target.drawImage(bitmap,at,at);target.restore();
  };
  const composite=(target:CanvasRenderingContext2D,source:CanvasRenderingContext2D,opacity:number,blendMode:string,effect?:CompositeEffect)=>{
    if(blendMode==="maskLuminance") luminanceToAlpha(source);
    const scaled=effect&&surfaceEffect(effect,camera),native=!!scaled&&"filter" in target;
    if(scaled&&!native) filterSurface(source,scaled);
    draw(target,source.canvas,opacity,blendMode,scaled&&native?effectFilter(scaled):undefined);
  };
  const close=()=>{
    const scope=scopes.pop()!;
    composite(scopes.at(-1)?.ctx??root,scope.ctx,scope.group.opacity,scope.group.blendMode,scope.group.effect);
  };
  previous=[];
  let skipped=0;
  for(const [index,layer] of layers.entries()) {
    if(index<skipped) continue;
    const groups=layer.groups??[],common=commonDepth(previous,groups);
    while(scopes.length>common) close();
    for(let depth=common;depth<groups.length;depth++) {
      const group=groups[depth]!;
      if(group.opacity===0&&group.blendMode==="normal") {
        let end=index;
        while(end<layers.length&&layers[end]!.groups?.[depth]?.id===group.id) end++;
        skipped=end;previous=groups.slice(0,depth);break;
      }
      if(group.effect&&cached&&group.blendMode!=="maskAlpha"&&group.blendMode!=="maskLuminance") {
        let end=index;
        while(end<layers.length&&layers[end]!.groups?.[depth]?.id===group.id) end++;
        const sources=layers.slice(index,end),level=(effects.level??0)+1;
        if(sources.some(source=>source.visible!==false)) {
          const inner=()=>sources.map(source=>({...source,groups:source.groups?.slice(depth+1)}));
          const shown=effects.cache.show(group.id,{sources,effect:group.effect,scaleX:camera.a,scaleY:camera.d,view:[-camera.e/camera.a,-camera.f/camera.d,(width-camera.e)/camera.a,(height-camera.f)/camera.d],content:(effects.contentBounds??canvasContentBox)(sources,depth+1),draft:effects.draft,stamp:effects.stamp,parentScope:effects.parentScope},
            surface=>paintCompositedLayers(surface,inner(),paint,(nested,columns,rows)=>allocate(level*64+nested,columns,rows),{...effects,level,parentScope:group.id}));
          if(shown) {
            const target=scopes.at(-1)?.ctx??root,[left,top,right,bottom]=shown.region;
            target.save();target.setTransform(1,0,0,1,0,0);target.globalAlpha=Math.min(1,Math.max(0,group.opacity));target.globalCompositeOperation=blendModeToComposite(group.blendMode);
            target.drawImage(shown.bitmap,left*camera.a+camera.e,top*camera.d+camera.f,Math.round((right-left)*camera.a),Math.round((bottom-top)*camera.d));target.restore();
          }
          skipped=end;previous=groups.slice(0,depth);break;
        }
      }
      scopes.push({group,ctx:surface(scopes.length)});
    }
    if(index<skipped) continue;
    if(layer.visible===false) {previous=groups;continue;}
    const target=scopes.at(-1)?.ctx??root,opacity=layer.opacity??1,blendMode=layer.blendMode??"normal";
    if(opacity!==1 || blendMode!=="normal") {
      const ctx=surface(scopes.length);
      paint(ctx,{...layer,opacity:1,blendMode:"normal"},index);
      composite(target,ctx,opacity,blendMode);
    }else paint(target,layer,index);
    previous=groups;
  }
  while(scopes.length) close();
  if(activeEffects) effects?.cache.trimOffscreen();
}

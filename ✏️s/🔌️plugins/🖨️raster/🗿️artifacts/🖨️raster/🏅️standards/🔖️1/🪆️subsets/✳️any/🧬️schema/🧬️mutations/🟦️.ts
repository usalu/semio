/** 🎭️ Canonical document types shared by mutation payloads. */
import type { ChangeLayerContent } from "./🔤️change-layer-content/🟦️.ts";
import type { ChangeLayerStyle } from "./💄️change-layer-style/🟦️.ts";
export type { ChangeLayerStyle };
import {RASTER_EFFECT_FILTERS, effectFromParams} from "./🖌️pixels/🧮️kernel-job/🟦️.ts";
import type {RasterBlendMode, RasterCanvas, RasterGuide, RasterLayerNode, RasterLayerMask, RasterTransform, SemioImageSnapshot} from "../🟦️.ts";
export type {RasterLayerNode, RasterLayerMask, RasterTransform, SemioImageSnapshot} from "../🟦️.ts";
import type {RasterAdjustmentParameterName, RasterAdjustmentParameterValue} from "../🔺️diff/🟦️.ts";
export interface RasterPixelContent { imageKey: string | null; width: number | null; height: number | null }

/** 🧬️ RasterMutation union — closed semantic mutation vocabulary for the raster document. */
export type RasterMutation =
  | {mutation:"changeLayerLocked";layerId:string;expected:boolean;locked:boolean}
  | {mutation:'changeLayerAdjustmentParameter'; layerId:string; parameter:RasterAdjustmentParameterName; expected:RasterAdjustmentParameterValue|null; value:RasterAdjustmentParameterValue|null}
  | { mutation: 'createLayer'; parentId?: string; index: number; layer: RasterLayerNode }
  | { mutation: 'deleteLayer'; layerId: string }
  | { mutation: 'ungroupLayer'; layerId: string }
  | { mutation: 'reorderLayers'; layerId: string; parentId?: string; index: number }
  | { mutation: 'renameLayer'; layerId: string; newName: string }
  | { mutation: 'changeLayerVisible'; layerId: string; newVisible: boolean }
  | { mutation: 'changeLayerOpacity'; layerId: string; newOpacity: number }
  | { mutation: 'changeLayerBlendMode'; layerId: string; newBlendMode: RasterBlendMode }
  | { mutation: 'moveLayer'; layerId: string; newX: number; newY: number }
  | { mutation: 'resizeLayer'; layerId: string; newWidth: number; newHeight: number }
  | { mutation: 'changeLayerAdjustmentKind'; layerId: string; newAdjustmentKind: string; params?: Record<string, RasterAdjustmentParameterValue | null> }
  | { mutation: 'addLayerAsset'; assetId: string; asset: SemioImageSnapshot }
  | { mutation: 'removeLayerAsset'; assetId: string }
  | { mutation: 'changeLayerPixels'; layerId: string; expectedImageKey: string | null; content: RasterPixelContent; transform?: RasterTransform | null }
  | { mutation: 'changeLayerMask'; layerId: string; expected: RasterLayerMask | null; mask: RasterLayerMask | null }
  | ({ mutation: 'paintStroke' } & PaintStroke)
  | ({ mutation: 'fillRegion' } & FillRegion)
  | ({ mutation: 'applyFilter' } & ApplyFilter)
  | ({ mutation: 'transformImage' } & TransformImage)
  | ({ mutation: 'fillSelection' } & FillSelection)
  | ({ mutation: 'writePixelRegion' } & WritePixelRegion)
  | ({ mutation: 'gradientFill' } & GradientFill)
  | ({ mutation: 'retouchStroke' } & RetouchStroke)
  | { mutation: 'changeCanvas'; expected: RasterCanvas; canvas: RasterCanvas }
  | { mutation: 'changeGuides'; expected: RasterGuide[]; guides: RasterGuide[] }
  | { mutation: 'changeLayerClipping'; layerId: string; clipping: boolean }
  | ({ mutation: 'changeLayerContent' } & ChangeLayerContent)
  | ({ mutation: 'eraseSimilar' } & EraseSimilar)
  | ({ mutation: 'changeLayerStyle' } & ChangeLayerStyle)
  | { mutation: 'changeLayerAlphaLocked'; layerId: string; alphaLocked: boolean };

/** 🛑️ One colour stop: its position in 65536ths from start to end and its straight RGBA8 colour. */
export interface RasterGradientStop { at: number; color: [number, number, number, number] }
/** 🌈️ A linear or radial gradient between two points in the target image's pixels. */
export interface RasterGradient { shape: "linear" | "radial"; start: [number, number]; end: [number, number]; stops: RasterGradientStop[]; dither: boolean; opacity: number }
/** 🌈️ One gradient over a layer's pixels or into its mask, optionally clipped to a pixel selection. */
export interface GradientFill { layerId: string; target: "pixels" | "mask"; gradient: RasterGradient; selection: RasterSelectionSpan[] | null }
/** 🪄️ The retouch brush, the source offset of clone and heal and the tonal range of dodge and burn. */
export interface RasterRetouch { kind: "clone" | "heal" | "smudge" | "dodge" | "burn"; offset: [number, number]; range: "shadows" | "midtones" | "highlights" | "all" }
/** ✏️ The brush path: points and diameter in sixteenths of a pixel, hardness and strength out of 255. */
export interface RasterRetouchPath { points: [number, number][]; size: number; hardness: number; strength: number }
/** 🖌️ One retouch stroke on a layer's pixels, optionally clipped to a pixel selection. */
export interface RetouchStroke { layerId: string; retouch: RasterRetouch; stroke: RasterRetouchPath; selection: RasterSelectionSpan[] | null }

/** 📍️ One stroke point in the target image's pixels, on the grid: pixel edges at whole numbers, centres at `+ 0.5`. */
export interface RasterStrokePoint { x: number; y: number; pressure: number }
/** 🖌️ A stroke's brush: diameter in pixels, hard-core fraction, opacity, straight-alpha sRGB colour (four channels 0..1). */
export interface RasterBrush { size: number; hardness: number; opacity: number; color: [number, number, number, number]; pressureSize: boolean; pressureOpacity: boolean }
/** ✂️ One selection run the stroke is clipped to: `length` pixels from row-major index `start`, covered `coverage`/255. */
export interface RasterSelectionSpan { start: number; length: number; coverage: number }
/** 🧵️ What makes a stroke a part of a longer one: the asset keeping the image the longer stroke started on, and whether
 * this part keeps it there. */
export interface RasterStrokeSplit { original: string; opens: boolean }
/** 🖌️ One brush or eraser stroke on a layer's pixels or on its mask, optionally clipped to a pixel selection. */
export interface PaintStroke { layerId: string; target: "pixels" | "mask"; tool: "brush" | "eraser"; brush: RasterBrush; points: RasterStrokePoint[]; selection: RasterSelectionSpan[] | null; split: RasterStrokeSplit | null }
/** 🪣️ The whole pixel a region fill floods from, in the target image's pixels. */
export interface RasterSeed { x: number; y: number }
/** 🪣️ One bucket fill on a layer's pixels or on its mask: the 4-connected region around the seed within the channel
 * tolerance, filled with a straight-alpha sRGB colour (four channels 0..1), optionally clipped to a pixel selection. */
export interface FillRegion { layerId: string; target: "pixels" | "mask"; seed: RasterSeed; tolerance: number; color: [number, number, number, number]; selection: RasterSelectionSpan[] | null }
export interface EraseSimilar { layerId: string; target: "pixels" | "mask"; seed: RasterSeed; tolerance: number; contiguous: boolean; selection: RasterSelectionSpan[] | null }
/** 🌈️ Every filter a layer image takes in place, with the closed range of its one `amount` parameter (`null`: it takes
 * none; the effect filters take the named parameters of their kind). */
export const RASTER_FILTERS = {
  invert: null, grayscale: null, clear: null, flipHorizontal: null, flipVertical: null,
  brightness: [-1, 1], contrast: [-1, 1], saturation: [-1, 1], gamma: [0.01, 10], blur: [0, 16], sharpen: [0, 5],
  gaussianBlur: [0, 100], unsharpMask: null, decontaminate: [1, 16],
  levels: null, curves: null, hueSaturation: null, colorBalance: null, threshold: null, posterize: null, noise: null, exposure: null, vibrance: null, lut: null,
} as const satisfies Record<string, readonly [number, number] | null>;
/** 🔪️ The bounds of the optional `unsharpMask` parameters; only `radius` may be a fraction. */
export const RASTER_UNSHARP_PARAMETERS = { amount: [0, 500], radius: [0.1, 100], threshold: [0, 255] } as const;
/** 🌈️ The name of one in-place image filter. */
export type RasterFilter = keyof typeof RASTER_FILTERS;
/** 🌈️ One image filter on a layer's pixels with its parameters, optionally clipped to a pixel selection (a flip takes none). */
export interface ApplyFilter { layerId: string; filter: RasterFilter; params: Record<string, unknown>; selection: RasterSelectionSpan[] | null }
/** 🔄️ One change of a layer image's pixel grid: a quarter turn (no origin, extent or sampling), a resize to `width ×
 * height` (no origin) or a crop to the `width × height` window at `(x, y)` (no sampling). */
export interface TransformImage { layerId: string; operation: "rotateClockwise" | "rotateCounterclockwise" | "resize" | "crop"; x: number; y: number; width: number; height: number; bilinear: boolean }
/** 🫗️ One fill of a layer's pixels or of its mask over a pixel selection (the whole image without one), with a
 * straight-alpha sRGB colour (four channels 0..1). */
export interface FillSelection { layerId: string; target: "pixels" | "mask"; color: [number, number, number, number]; selection: RasterSelectionSpan[] | null }
/** 🔲 One rectangle of RGBA8 samples (`width × height × 4` bytes, row-major) written at `(x, y)` of a layer's pixels or mask image. */
export interface WritePixelRegion { layerId: string; target: "pixels" | "mask"; x: number; y: number; width: number; height: number; samples: Uint8Array; runs: Uint8Array }
/** 🧮️ The longest side a transformed image may have, as the Rust leaf and the payload schema bound it. */
export const RASTER_IMAGE_MAXIMUM_SIDE = 16384;
/** 🧮️ The most points one dispatch carries and one rasterization walks at once, as the Rust leaf bounds it. */
export const RASTER_STROKE_MAXIMUM_POINTS = 2048;
/** 📚️ The most points one stroke leaf holds, as the Rust leaf and the payload schema bound it. */
export const RASTER_STROKE_MAXIMUM_LEAF_POINTS = 131072;
/** ✂️ The most points one authored leaf holds, so that it fits one sync message; longer strokes are authored in parts. */
export const RASTER_STROKE_PART_POINTS = 12 * (RASTER_STROKE_MAXIMUM_POINTS - 1) + 1;
/** 📐️ The steps per pixel of the grid every stroke point lies on. */
export const RASTER_STROKE_POINT_STEPS = 64;
/** 🧱️ The farthest from the image's origin a stroke point lies, in pixels. */
export const RASTER_STROKE_MAXIMUM_COORDINATE = 262144;

/** 📐️ The grid coordinate nearest a drawn one, half a step away from zero as the Rust leaf rounds, clamped to the bound. */
export function rasterStrokeCoordinate(value: number): number {
  const scaled = Math.min(RASTER_STROKE_MAXIMUM_COORDINATE, Math.max(-RASTER_STROKE_MAXIMUM_COORDINATE, value)) * RASTER_STROKE_POINT_STEPS;
  return (Math.sign(scaled) * Math.round(Math.abs(scaled))) / RASTER_STROKE_POINT_STEPS;
}

/** ✂️ The half-open point ranges a `count`-point stroke is authored in, consecutive ranges sharing one point. */
export function rasterStrokeParts(count: number): [number, number][] {
  const step = RASTER_STROKE_PART_POINTS - 1;
  const parts = Math.max(Math.ceil(Math.max(0, count - 1) / step), count > 0 ? 1 : 0);
  return Array.from({ length: parts }, (_, index) => [index * step, Math.min(count, index * step + RASTER_STROKE_PART_POINTS)]);
}

/** 🖌️ Decodes one `paint-stroke` payload (with or without its `mutation` tag), refusing what its schema refuses: an unknown
 * target or tool, a brush outside its bounds, a colour that is not four unit channels, no or too many points, a
 * coordinate off the grid, selection runs out of order, or any field the schema does not name. */
export function parsePaintStroke(value: unknown): PaintStroke {
  const record = (input: unknown, keys: readonly string[], what: string): Record<string, unknown> => {
    if (!input || typeof input !== "object" || Array.isArray(input)) throw new TypeError(`Invalid ${what}`);
    const row = input as Record<string, unknown>;
    if (Object.keys(row).some((key) => !keys.includes(key))) throw new TypeError(`Invalid ${what}`);
    return row;
  };
  const number = (input: unknown, what: string, min = -Infinity, max = Infinity): number => {
    if (typeof input !== "number" || !Number.isFinite(input) || input < min || input > max) throw new TypeError(`Invalid ${what}`);
    return input;
  };
  const row = record(value, ["mutation", "layerId", "target", "tool", "brush", "points", "selection", "split"], "paint-stroke payload");
  if (row.mutation !== undefined && row.mutation !== "paintStroke") throw new TypeError("Invalid paint-stroke payload");
  if (typeof row.layerId !== "string" || row.layerId.length === 0) throw new TypeError("Invalid stroke layer");
  if (row.target !== "pixels" && row.target !== "mask") throw new TypeError("Invalid paint target");
  if (row.tool !== "brush" && row.tool !== "eraser") throw new TypeError("Invalid paint tool");
  const brush = record(row.brush, ["size", "hardness", "opacity", "color", "pressureSize", "pressureOpacity"], "brush");
  if (typeof brush.pressureSize !== "boolean" || typeof brush.pressureOpacity !== "boolean") throw new TypeError("Invalid brush pressure");
  if (!Array.isArray(brush.color) || brush.color.length !== 4) throw new TypeError("Invalid brush colour");
  const color = brush.color.map((channel) => number(channel, "brush colour", 0, 1)) as [number, number, number, number];
  if (!Array.isArray(row.points) || row.points.length < 1 || row.points.length > RASTER_STROKE_MAXIMUM_LEAF_POINTS) throw new TypeError("A stroke carries 1 to 131072 points");
  const points = row.points.map((point): RasterStrokePoint => {
    const entry = record(point, ["x", "y", "pressure"], "stroke point");
    const at = { x: number(entry.x, "stroke point"), y: number(entry.y, "stroke point"), pressure: number(entry.pressure, "stroke pressure", 0, 255) };
    if (!Number.isInteger(at.pressure)) throw new TypeError("Invalid stroke pressure");
    if (rasterStrokeCoordinate(at.x) !== at.x || rasterStrokeCoordinate(at.y) !== at.y) throw new TypeError("Invalid stroke point");
    return at;
  });
  const part = row.split === undefined || row.split === null ? null : record(row.split, ["original", "opens"], "stroke split");
  if (part && (typeof part.original !== "string" || part.original.length === 0 || typeof part.opens !== "boolean")) throw new TypeError("Invalid stroke split");
  if (row.selection !== null && !Array.isArray(row.selection)) throw new TypeError("Invalid stroke selection");
  let next = 0;
  const selection = row.selection === null ? null : row.selection.map((span): RasterSelectionSpan => {
    const entry = record(span, ["start", "length", "coverage"], "selection run");
    const run = { start: number(entry.start, "selection run", 0, 16777215), length: number(entry.length, "selection run", 1, 16777216), coverage: number(entry.coverage, "selection run", 0, 255) };
    if (![run.start, run.length, run.coverage].every(Number.isInteger) || run.start < next) throw new TypeError("Invalid selection run");
    next = run.start + run.length;
    return run;
  });
  return {
    layerId: row.layerId,
    target: row.target,
    tool: row.tool,
    brush: { size: number(brush.size, "brush size", 0.1, 4096), hardness: number(brush.hardness, "brush hardness", 0, 1), opacity: number(brush.opacity, "brush opacity", 0, 1), color, pressureSize: brush.pressureSize, pressureOpacity: brush.pressureOpacity },
    points,
    selection,
    split: part === null ? null : { original: part.original as string, opens: part.opens as boolean },
  };
}

/** 🔄️ Decodes one `transform-image` payload (with or without its `mutation` tag), refusing what its schema refuses: an
 * unknown operation, a quarter turn with an origin, extent or sampling, a resize with an origin, a crop that samples, an
 * extent outside 1..16384 (0 for a quarter turn), or any field the schema does not name. */
export function parseTransformImage(value: unknown): TransformImage {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new TypeError("Invalid transform-image payload");
  const row = value as Record<string, unknown>;
  if (Object.keys(row).some((key) => !["mutation", "layerId", "operation", "x", "y", "width", "height", "bilinear"].includes(key))) throw new TypeError("Invalid transform-image payload");
  if (row.mutation !== undefined && row.mutation !== "transformImage") throw new TypeError("Invalid transform-image payload");
  if (typeof row.layerId !== "string" || row.layerId.length === 0) throw new TypeError("Invalid transform layer");
  const integer = (input: unknown, min: number, max: number): number => {
    if (typeof input !== "number" || !Number.isInteger(input) || input < min || input > max) throw new TypeError("Invalid transform extent");
    return input;
  };
  const x = integer(row.x, 0, RASTER_IMAGE_MAXIMUM_SIDE - 1), y = integer(row.y, 0, RASTER_IMAGE_MAXIMUM_SIDE - 1);
  const width = integer(row.width, 0, RASTER_IMAGE_MAXIMUM_SIDE), height = integer(row.height, 0, RASTER_IMAGE_MAXIMUM_SIDE);
  if (typeof row.bilinear !== "boolean") throw new TypeError("Invalid transform sampling");
  const bilinear = row.bilinear;
  const operation = row.operation;
  const turn = operation === "rotateClockwise" || operation === "rotateCounterclockwise";
  if (!turn && operation !== "resize" && operation !== "crop") throw new TypeError("Invalid transform operation");
  if (turn && (x !== 0 || y !== 0 || width !== 0 || height !== 0 || bilinear)) throw new TypeError("A quarter turn keeps the image's own extent");
  if (operation === "resize" && (x !== 0 || y !== 0)) throw new TypeError("Only a crop has an origin");
  if (!turn && (width === 0 || height === 0)) throw new TypeError("Invalid transform extent");
  if (operation === "crop" && bilinear) throw new TypeError("Only a resize samples");
  return { layerId: row.layerId, operation, x, y, width, height, bilinear };
}

/** 🫗️ Decodes one `fill-selection` payload (with or without its `mutation` tag), refusing what its schema refuses: an
 * unknown target, a colour that is not four unit channels, selection runs out of order, or any field the schema does not
 * name. */
export function parseFillSelection(value: unknown): FillSelection {
  const record = (input: unknown, keys: readonly string[], what: string): Record<string, unknown> => {
    if (!input || typeof input !== "object" || Array.isArray(input)) throw new TypeError(`Invalid ${what}`);
    const row = input as Record<string, unknown>;
    if (Object.keys(row).some((key) => !keys.includes(key))) throw new TypeError(`Invalid ${what}`);
    return row;
  };
  const integer = (input: unknown, what: string, min: number, max: number): number => {
    if (typeof input !== "number" || !Number.isInteger(input) || input < min || input > max) throw new TypeError(`Invalid ${what}`);
    return input;
  };
  const row = record(value, ["mutation", "layerId", "target", "color", "selection"], "fill-selection payload");
  if (row.mutation !== undefined && row.mutation !== "fillSelection") throw new TypeError("Invalid fill-selection payload");
  if (typeof row.layerId !== "string" || row.layerId.length === 0) throw new TypeError("Invalid fill layer");
  if (row.target !== "pixels" && row.target !== "mask") throw new TypeError("Invalid fill target");
  if (!Array.isArray(row.color) || row.color.length !== 4 || !row.color.every((channel) => typeof channel === "number" && Number.isFinite(channel) && channel >= 0 && channel <= 1)) throw new TypeError("Invalid fill colour");
  if (row.selection !== null && !Array.isArray(row.selection)) throw new TypeError("Invalid fill selection");
  let next = 0;
  const selection = row.selection === null ? null : row.selection.map((span): RasterSelectionSpan => {
    const entry = record(span, ["start", "length", "coverage"], "selection run");
    const run = { start: integer(entry.start, "selection run", 0, 16777215), length: integer(entry.length, "selection run", 1, 16777216), coverage: integer(entry.coverage, "selection run", 0, 255) };
    if (run.start < next) throw new TypeError("Invalid selection run");
    next = run.start + run.length;
    return run;
  });
  return { layerId: row.layerId, target: row.target, color: row.color as [number, number, number, number], selection };
}

/** 🌈️ Decodes one `apply-filter` payload (with or without its `mutation` tag), refusing what its schema refuses: an unknown
 * filter, parameters the filter does not take (an amount outside its range, a whole one for blur; for an effect filter
 * an unknown or out-of-range parameter of its kind), a flip with a selection, selection runs out of order, or any field the schema does not name. */
export function parseApplyFilter(value: unknown): ApplyFilter {
  const record = (input: unknown, keys: readonly string[], what: string): Record<string, unknown> => {
    if (!input || typeof input !== "object" || Array.isArray(input)) throw new TypeError(`Invalid ${what}`);
    const row = input as Record<string, unknown>;
    if (Object.keys(row).some((key) => !keys.includes(key))) throw new TypeError(`Invalid ${what}`);
    return row;
  };
  const integer = (input: unknown, what: string, min: number, max: number): number => {
    if (typeof input !== "number" || !Number.isInteger(input) || input < min || input > max) throw new TypeError(`Invalid ${what}`);
    return input;
  };
  const row = record(value, ["mutation", "layerId", "filter", "params", "selection"], "apply-filter payload");
  if (row.mutation !== undefined && row.mutation !== "applyFilter") throw new TypeError("Invalid apply-filter payload");
  if (typeof row.layerId !== "string" || row.layerId.length === 0) throw new TypeError("Invalid filter layer");
  if (typeof row.filter !== "string" || !Object.hasOwn(RASTER_FILTERS, row.filter)) throw new TypeError("Invalid filter");
  const filter = row.filter as RasterFilter;
  const range: readonly [number, number] | null = RASTER_FILTERS[filter];
  const params = record(row.params, (RASTER_EFFECT_FILTERS as readonly string[]).includes(filter) ? Object.keys((row.params ?? {}) as object) : filter === "unsharpMask" ? Object.keys(RASTER_UNSHARP_PARAMETERS) : range === null ? [] : ["amount"], "filter parameters");
  if ((RASTER_EFFECT_FILTERS as readonly string[]).includes(filter)) effectFromParams(filter, params);
  else if (filter === "unsharpMask") {
    for (const [name, [least, most]] of Object.entries(RASTER_UNSHARP_PARAMETERS)) {
      const stated = params[name];
      if (stated !== undefined && (typeof stated !== "number" || !(stated >= least && stated <= most) || (name !== "radius" && !Number.isInteger(stated)))) throw new TypeError("Invalid filter parameters");
    }
  }
  else if (range !== null) {
    const amount = params.amount;
    if (typeof amount !== "number" || !Number.isFinite(amount) || amount < range[0] || amount > range[1] || ((filter === "blur" || filter === "decontaminate") && !Number.isInteger(amount))) throw new TypeError("Invalid filter amount");
  }
  if (row.selection !== null && !Array.isArray(row.selection)) throw new TypeError("Invalid filter selection");
  if (row.selection !== null && (filter === "flipHorizontal" || filter === "flipVertical")) throw new TypeError("Invalid filter selection");
  let next = 0;
  const selection = row.selection === null ? null : row.selection.map((span): RasterSelectionSpan => {
    const entry = record(span, ["start", "length", "coverage"], "selection run");
    const run = { start: integer(entry.start, "selection run", 0, 16777215), length: integer(entry.length, "selection run", 1, 16777216), coverage: integer(entry.coverage, "selection run", 0, 255) };
    if (run.start < next) throw new TypeError("Invalid selection run");
    next = run.start + run.length;
    return run;
  });
  return { layerId: row.layerId, filter, params, selection };
}

/** 🪣️ Decodes one `fill-region` payload (with or without its `mutation` tag), refusing what its schema refuses: an unknown
 * target, a seed off the 16384² pixel grid, a tolerance outside 0..255, a colour that is not four unit channels, selection
 * runs out of order, or any field the schema does not name. */
export function parseFillRegion(value: unknown): FillRegion {
  const record = (input: unknown, keys: readonly string[], what: string): Record<string, unknown> => {
    if (!input || typeof input !== "object" || Array.isArray(input)) throw new TypeError(`Invalid ${what}`);
    const row = input as Record<string, unknown>;
    if (Object.keys(row).some((key) => !keys.includes(key))) throw new TypeError(`Invalid ${what}`);
    return row;
  };
  const integer = (input: unknown, what: string, min: number, max: number): number => {
    if (typeof input !== "number" || !Number.isInteger(input) || input < min || input > max) throw new TypeError(`Invalid ${what}`);
    return input;
  };
  const row = record(value, ["mutation", "layerId", "target", "seed", "tolerance", "color", "selection"], "fill-region payload");
  if (row.mutation !== undefined && row.mutation !== "fillRegion") throw new TypeError("Invalid fill-region payload");
  if (typeof row.layerId !== "string" || row.layerId.length === 0) throw new TypeError("Invalid fill layer");
  if (row.target !== "pixels" && row.target !== "mask") throw new TypeError("Invalid fill target");
  const seed = record(row.seed, ["x", "y"], "fill seed");
  if (!Array.isArray(row.color) || row.color.length !== 4 || !row.color.every((channel) => typeof channel === "number" && Number.isFinite(channel) && channel >= 0 && channel <= 1)) throw new TypeError("Invalid fill colour");
  if (row.selection !== null && !Array.isArray(row.selection)) throw new TypeError("Invalid fill selection");
  let next = 0;
  const selection = row.selection === null ? null : row.selection.map((span): RasterSelectionSpan => {
    const entry = record(span, ["start", "length", "coverage"], "selection run");
    const run = { start: integer(entry.start, "selection run", 0, 16777215), length: integer(entry.length, "selection run", 1, 16777216), coverage: integer(entry.coverage, "selection run", 0, 255) };
    if (run.start < next) throw new TypeError("Invalid selection run");
    next = run.start + run.length;
    return run;
  });
  return {
    layerId: row.layerId,
    target: row.target,
    seed: { x: integer(seed.x, "fill seed", 0, 16383), y: integer(seed.y, "fill seed", 0, 16383) },
    tolerance: integer(row.tolerance, "fill tolerance", 0, 255),
    color: row.color as [number, number, number, number],
    selection,
  };
}

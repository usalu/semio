/** 🧬️ Raster diff schema — sparse field delta over the artifact. */
import {parseRasterLayerContent, type RasterLayerContent} from "../🔤️content/🟦️.ts";
import {parseRasterLayerStyle, type RasterLayerStyle} from "../🟦️.ts";
import {inverse} from "@semio-tech/framework/pixels/compositing";
import {base64StandardDecode} from "@semio-tech/framework/io/base64";
import {
  parseRasterArtifact,
  parseRasterCanvas,
  parseRasterGuide,
  type RasterCanvas,
  type RasterGuide,
  parseSemioImageSnapshot,
  parseRasterLayerNode,
  parseRasterLayerMask,
  parseRasterTransform,
  rasterTransformNumbers,
  RASTER_BLEND_MODES,
  type RasterBlendMode,
  type RasterTransform,
  type RasterLayerMask,
  type RasterArtifact,
  type SemioImageSnapshot,
  type RasterLayerNode,
} from "../🟦️.ts";

export interface RasterDiff {
  /** 🔄️ @state artifact */
  artifact?: RasterArtifact;
  /** ✏️ @state artifact */
  schema?: string;
  /** 🔺️ @state artifact */
  id?: string;
  /** 📛️ @state artifact */
  title?: string | null;
  /** 🧱️ @state artifact */
  canvas?: RasterCanvas;
  /** 📏️ @state artifact */
  guides?: RasterGuide[];
  /** 🥞️ @state artifact */
  layers?: RasterLayersDelta;
  /** 🎞️ @state artifact */
  assets?: RasterAssetsDelta;
  /** 🖼️ @state artifact */
  pixels?: RasterPixelRegion[];
}

export interface RasterAssetsDelta {
  entries: Record<string, SemioImageSnapshot | null>;
}

export interface RasterLayersDelta {
  removed: RasterLayerRemoval[];
  inserted: RasterLayerInsertion[];
  moved: RasterLayerRelocation[];
  modified: RasterLayerModification[];
}

export interface RasterLayerAddress {
  parentId?: string;
  index: number;
}

export interface RasterLayerRemoval {
  id: string;
  parentId?: string;
  index: number;
}

export interface RasterLayerInsertion {
  parentId?: string;
  index: number;
  layer: RasterLayerNode;
}

export interface RasterLayerRelocation {
  id: string;
  from: RasterLayerAddress;
  to: RasterLayerAddress;
}

export interface RasterPixelRegion {
  layerId: string;
  target: string;
  x: number;
  y: number;
  width: number;
  height: number;
  samples: Uint8Array;
}

export interface RasterLayerModification {
  id: string;
  patch: RasterLayerPatch;
}

export interface RasterPixelContent { imageKey: string | null; width: number | null; height: number | null }

export interface RasterMaskContent { mask: RasterLayerMask | null }

export interface RasterLayerContentChange { content: RasterLayerContent | null }
/** 💄️ Replaces the layer style; `null` removes it. */
export interface RasterLayerStyleChange { style: RasterLayerStyle | null }

export type RasterAdjustmentParameterName = "brightness" | "contrast" | "channel" | "inputBlack" | "inputWhite" | "gamma" | "outputBlack" | "outputWhite" | "points" | "hue" | "saturation" | "lightness" | "shadows" | "midtones" | "highlights" | "preserveLuminosity" | "level" | "levels" | "seed" | "amount" | "distribution" | "monochrome" | "exposure" | "offset" | "vibrance" | "cube";
export type RasterAdjustmentParameterValue = number | string | boolean | number[] | [number, number][];
export interface RasterAdjustmentParameter {parameter: RasterAdjustmentParameterName; value: RasterAdjustmentParameterValue | null}

export interface RasterLayerPatch {
  adjustmentParameters?: RasterAdjustmentParameter[];
  maskContent?: RasterMaskContent;
  pixelContent?: RasterPixelContent;
  layerContent?: RasterLayerContentChange;
  layerStyle?: RasterLayerStyleChange;
  transform?: RasterTransform;
  name?: string;
  visible?: boolean;
  locked?: boolean;
  clipping?: boolean;
  alphaLocked?: boolean;
  opacity?: number;
  blendMode?: RasterBlendMode;
  transformX?: number;
  transformY?: number;
  width?: number;
  height?: number;
  adjustmentKind?: string;
}

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class rasterRasterDiffGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const rasterRasterDiffGuardReject = (at: string, why: string): never => {
  throw new rasterRasterDiffGuardRefusal(at, why);
};

type rasterRasterDiffGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type rasterRasterDiffGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type rasterRasterDiffGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const rasterRasterDiffGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : rasterRasterDiffGuardReject(at, "value is not an object");
export const rasterRasterDiffGuardClosed = (row: Readonly<Record<string, unknown>>, at: string, keys: readonly string[]): Readonly<Record<string, unknown>> => {
  for (const key of Object.keys(row)) if (!keys.includes(key)) rasterRasterDiffGuardReject(`${at}.${key}`, "unknown property");
  return row;
};
export const rasterRasterDiffGuardArray = (value: unknown, at: string, bounds: rasterRasterDiffGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return rasterRasterDiffGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) rasterRasterDiffGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) rasterRasterDiffGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const rasterRasterDiffGuardString = (value: unknown, at: string, bounds: rasterRasterDiffGuardTextBounds = {}): string => {
  if (typeof value !== "string") return rasterRasterDiffGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) rasterRasterDiffGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) rasterRasterDiffGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) rasterRasterDiffGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
/** 🔤️ Octet fields travel as canonical padded base64; in-memory values are already octets. */
export const rasterRasterDiffGuardOctets = (value: unknown, at: string): Uint8Array => {
  if (value instanceof Uint8Array) return value;
  if (typeof value !== "string") return rasterRasterDiffGuardReject(at, "value is not a base64 string");
  try {
    return base64StandardDecode(value);
  } catch {
    return rasterRasterDiffGuardReject(at, "value is not canonical padded base64");
  }
};
export const rasterRasterDiffGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : rasterRasterDiffGuardReject(at, "value is not a boolean"));
export const rasterRasterDiffGuardNumber = (value: unknown, at: string, bounds: rasterRasterDiffGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return rasterRasterDiffGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) rasterRasterDiffGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) rasterRasterDiffGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const rasterRasterDiffGuardInteger = (value: unknown, at: string, bounds: rasterRasterDiffGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? rasterRasterDiffGuardNumber(value, at, bounds) : rasterRasterDiffGuardReject(at, "value is not an integer");
export const rasterRasterDiffGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : rasterRasterDiffGuardReject(at, `value is not one of ${members.join(", ")}`);
export const rasterRasterDiffGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : rasterRasterDiffGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parseRasterDiff(value: unknown, at = "$"): RasterDiff {
  const row = rasterRasterDiffGuardObject(value, at);
  return {
    ...(Object.hasOwn(row, "artifact") ? { artifact: row["artifact"] == null ? undefined : parseRasterArtifact(row["artifact"], `${at}.artifact`) } : {}),
    ...(Object.hasOwn(row, "schema") ? { schema: row["schema"] == null ? undefined : rasterRasterDiffGuardString(row["schema"], `${at}.schema`) } : {}),
    ...(Object.hasOwn(row, "id") ? { id: row["id"] == null ? undefined : rasterRasterDiffGuardString(row["id"], `${at}.id`) } : {}),
    ...(Object.hasOwn(row, "title") ? { title: row["title"] == null ? null : rasterRasterDiffGuardString(row["title"], `${at}.title`) } : {}),
    ...(row["canvas"] == null ? {} : { canvas: parseRasterCanvas(row["canvas"], `${at}.canvas`) }),
    ...(row["guides"] == null ? {} : { guides: rasterRasterDiffGuardArray(row["guides"], `${at}.guides`).map((item, index) => parseRasterGuide(item, `${at}.guides[${index}]`)) }),
    ...(Object.hasOwn(row, "layers") ? { layers: row["layers"] == null ? undefined : parseRasterLayersDelta(row["layers"], `${at}.layers`) } : {}),
    ...(Object.hasOwn(row, "assets") ? { assets: row["assets"] == null ? undefined : parseRasterAssetsDelta(row["assets"], `${at}.assets`) } : {}),
    ...(Object.hasOwn(row, "pixels") ? { pixels: rasterRasterDiffGuardArray(row["pixels"], `${at}.pixels`).map((item, index) => parseRasterPixelRegion(item, `${at}.pixels[${index}]`)) } : {}),
  };
}

export function parseRasterAssetsDelta(value: unknown, at = "$"): RasterAssetsDelta {
  const row = rasterRasterDiffGuardObject(value, at);
  return {
    entries: Object.fromEntries(
      Object.entries(rasterRasterDiffGuardObject(row["entries"], `${at}.entries`))
        .map(([key, item]) => [key, item == null ? null : parseSemioImageSnapshot(item, `${at}.entries.${key}`)]),
    ),
  };
}

export function parseRasterLayersDelta(value: unknown, at = "$"): RasterLayersDelta {
  const row = rasterRasterDiffGuardClosed(rasterRasterDiffGuardObject(value, at), at, ["removed", "inserted", "moved", "modified"]);
  return {
    removed: rasterRasterDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => parseRasterLayerRemoval(item, `${at}.removed[${index}]`)),
    inserted: rasterRasterDiffGuardArray(row["inserted"], `${at}.inserted`).map((item, index) => parseRasterLayerInsertion(item, `${at}.inserted[${index}]`)),
    moved: rasterRasterDiffGuardArray(row["moved"], `${at}.moved`).map((item, index) => parseRasterLayerRelocation(item, `${at}.moved[${index}]`)),
    modified: rasterRasterDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseRasterLayerModification(item, `${at}.modified[${index}]`)),
  };
}

export function parseRasterLayerAddress(value: unknown, at = "$"): RasterLayerAddress {
  const row = rasterRasterDiffGuardObject(value, at);
  return {
    parentId: row["parentId"] == null ? undefined : rasterRasterDiffGuardString(row["parentId"], `${at}.parentId`),
    index: rasterRasterDiffGuardInteger(row["index"], `${at}.index`, { minimum: 0 }),
  };
}

export function parseRasterLayerRemoval(value: unknown, at = "$"): RasterLayerRemoval {
  const row = rasterRasterDiffGuardObject(value, at);
  return {
    id: rasterRasterDiffGuardString(row["id"], `${at}.id`),
    parentId: row["parentId"] == null ? undefined : rasterRasterDiffGuardString(row["parentId"], `${at}.parentId`),
    index: rasterRasterDiffGuardInteger(row["index"], `${at}.index`, { minimum: 0 }),
  };
}

export function parseRasterLayerInsertion(value: unknown, at = "$"): RasterLayerInsertion {
  const row = rasterRasterDiffGuardObject(value, at);
  return {
    parentId: row["parentId"] == null ? undefined : rasterRasterDiffGuardString(row["parentId"], `${at}.parentId`),
    index: rasterRasterDiffGuardInteger(row["index"], `${at}.index`, { minimum: 0 }),
    layer: parseRasterLayerNode(row["layer"], `${at}.layer`),
  };
}

export function parseRasterLayerRelocation(value: unknown, at = "$"): RasterLayerRelocation {
  const row = rasterRasterDiffGuardClosed(rasterRasterDiffGuardObject(value, at), at, ["id", "from", "to"]);
  return {
    id: rasterRasterDiffGuardString(row["id"], `${at}.id`),
    from: parseRasterLayerAddress(row["from"], `${at}.from`),
    to: parseRasterLayerAddress(row["to"], `${at}.to`),
  };
}

export function parseRasterPixelRegion(value: unknown, at = "$"): RasterPixelRegion {
  const row = rasterRasterDiffGuardObject(value, at);
  return {
    layerId: rasterRasterDiffGuardString(row["layerId"], `${at}.layerId`),
    target: rasterRasterDiffGuardString(row["target"], `${at}.target`),
    x: rasterRasterDiffGuardInteger(row["x"], `${at}.x`, { minimum: 0 }),
    y: rasterRasterDiffGuardInteger(row["y"], `${at}.y`, { minimum: 0 }),
    width: rasterRasterDiffGuardInteger(row["width"], `${at}.width`, { minimum: 0 }),
    height: rasterRasterDiffGuardInteger(row["height"], `${at}.height`, { minimum: 0 }),
    samples: rasterRasterDiffGuardOctets(row["samples"], `${at}.samples`),
  };
}

export function parseRasterLayerModification(value: unknown, at = "$"): RasterLayerModification {
  const row = rasterRasterDiffGuardClosed(rasterRasterDiffGuardObject(value, at), at, ["id", "patch"]);
  return {
    id: rasterRasterDiffGuardString(row["id"], `${at}.id`),
    patch: parseRasterLayerPatch(row["patch"], `${at}.patch`),
  };
}

export function parseRasterPixelContent(value: unknown, at = "$"): RasterPixelContent {
  const row = rasterRasterDiffGuardObject(value, at);
  return {
    imageKey: row.imageKey == null ? null : rasterRasterDiffGuardString(row.imageKey, `${at}.imageKey`, {minLength:1}),
    width: row.width == null ? null : rasterRasterDiffGuardInteger(row.width, `${at}.width`, {minimum:1,maximum:16384}),
    height: row.height == null ? null : rasterRasterDiffGuardInteger(row.height, `${at}.height`, {minimum:1,maximum:16384}),
  };
}

export function parseRasterLayerContentChange(value: unknown, at = "$"): RasterLayerContentChange {
  const row = rasterRasterDiffGuardObject(value, at);
  return {content: row.content == null ? null : parseRasterLayerContent(row.content, `${at}.content`)};
}

export function parseRasterLayerStyleChange(value: unknown, at = "$"): RasterLayerStyleChange {
  const row = rasterRasterDiffGuardObject(value, at);
  return {style: row.style == null ? null : parseRasterLayerStyle(row.style, `${at}.style`)};
}

export function parseRasterMaskContent(value: unknown, at = "$"): RasterMaskContent {
  const row = rasterRasterDiffGuardObject(value, at);
  if (!Object.hasOwn(row, "mask")) return rasterRasterDiffGuardReject(`${at}.mask`, "mask replacement is missing");
  return {mask: row.mask === null ? null : parseRasterLayerMask(row.mask, `${at}.mask`)};
}

const RASTER_ADJUSTMENT_PARAMETER_NAMES: readonly string[] = ["brightness", "contrast", "channel", "inputBlack", "inputWhite", "gamma", "outputBlack", "outputWhite", "points", "hue", "saturation", "lightness", "shadows", "midtones", "highlights", "preserveLuminosity", "level", "levels", "seed", "amount", "distribution", "monochrome", "exposure", "offset", "vibrance", "cube"] satisfies RasterAdjustmentParameterName[];

/** 🎚️ Parse one adjustment parameter replacement with an explicit nullable reset. */
export function parseRasterAdjustmentParameter(value: unknown, at = "$"): RasterAdjustmentParameter {
  const row = rasterRasterDiffGuardObject(value, at);
  if (typeof row.parameter !== "string" || !RASTER_ADJUSTMENT_PARAMETER_NAMES.includes(row.parameter)) return rasterRasterDiffGuardReject(at, "unsupported adjustment parameter");
  if (!Object.hasOwn(row, "value")) return rasterRasterDiffGuardReject(at, "parameter value is missing");
  const next = row.value;
  const finite = (item: unknown): boolean => typeof item === "number" && Number.isFinite(item);
  const list = Array.isArray(next) && next.length <= 16 && next.every(item => finite(item) || (Array.isArray(item) && item.length === 2 && item.every(finite)));
  if (next !== null && !finite(next) && typeof next !== "string" && typeof next !== "boolean" && !list) return rasterRasterDiffGuardReject(at, "unsupported adjustment value");
  if ((row.parameter === "brightness" || row.parameter === "contrast") && next !== null && !(typeof next === "number" && next >= -1 && next <= 1)) return rasterRasterDiffGuardReject(at, "adjustment is outside its range");
  return {parameter: row.parameter as RasterAdjustmentParameterName, value: next as RasterAdjustmentParameterValue | null};
}

/** 🎛️ Compose distinct adjustment parameter replacements. */
export function parseRasterAdjustmentParameters(value: unknown, at = "$"): RasterAdjustmentParameter[] {
  if (!Array.isArray(value) || value.length > RASTER_ADJUSTMENT_PARAMETER_NAMES.length) return rasterRasterDiffGuardReject(at, "invalid adjustment parameter list");
  const result = value.map((row, index) => parseRasterAdjustmentParameter(row, at + "[" + index + "]"));
  if (new Set(result.map(row => row.parameter)).size !== result.length) return rasterRasterDiffGuardReject(at, "duplicate adjustment parameter");
  return result;
}

export function parseRasterLayerPatch(value: unknown, at = "$"): RasterLayerPatch {
  const row = rasterRasterDiffGuardObject(value, at);
  if(row.transform!=null&&(row.transformX!=null||row.transformY!=null))return rasterRasterDiffGuardReject(at,"full and partial transforms cannot occur in one patch");
  const transform=row.transform==null?undefined:parseRasterTransform(row.transform,`${at}.transform`);
  if(transform){const t=rasterTransformNumbers(transform);inverse([t.a,t.b,t.c,t.d,t.x,t.y]);}
  return {
    name: row["name"] == null ? undefined : rasterRasterDiffGuardString(row["name"], `${at}.name`),
    visible: row["visible"] == null ? undefined : rasterRasterDiffGuardBoolean(row["visible"], `${at}.visible`),
    locked: row["locked"] == null ? undefined : rasterRasterDiffGuardBoolean(row["locked"], `${at}.locked`),
    ...(row["clipping"] == null ? {} : { clipping: rasterRasterDiffGuardBoolean(row["clipping"], `${at}.clipping`) }),
    ...(row["alphaLocked"] == null ? {} : { alphaLocked: rasterRasterDiffGuardBoolean(row["alphaLocked"], `${at}.alphaLocked`) }),
    opacity: row["opacity"] == null ? undefined : rasterRasterDiffGuardNumber(row["opacity"], `${at}.opacity`),
    blendMode: row["blendMode"] == null ? undefined : rasterRasterDiffGuardMember(row["blendMode"], `${at}.blendMode`, RASTER_BLEND_MODES),
    transformX: row["transformX"] == null ? undefined : rasterRasterDiffGuardNumber(row["transformX"], `${at}.transformX`),
    transformY: row["transformY"] == null ? undefined : rasterRasterDiffGuardNumber(row["transformY"], `${at}.transformY`),
    width: row["width"] == null ? undefined : rasterRasterDiffGuardInteger(row["width"], `${at}.width`, { minimum: 0 }),
    height: row["height"] == null ? undefined : rasterRasterDiffGuardInteger(row["height"], `${at}.height`, { minimum: 0 }),
    ...(row.pixelContent == null ? {} : {pixelContent: parseRasterPixelContent(row.pixelContent, `${at}.pixelContent`)}),
    ...(row.layerContent == null ? {} : {layerContent: parseRasterLayerContentChange(row.layerContent, `${at}.layerContent`)}),
    ...(row.layerStyle == null ? {} : {layerStyle: parseRasterLayerStyleChange(row.layerStyle, `${at}.layerStyle`)}),
    ...(transform === undefined ? {} : {transform}),
    ...(row.adjustmentParameters == null ? {} : {adjustmentParameters: parseRasterAdjustmentParameters(row.adjustmentParameters, `${at}.adjustmentParameters`)}),
    ...(row.maskContent == null ? {} : {maskContent: parseRasterMaskContent(row.maskContent, `${at}.maskContent`)}),
    adjustmentKind: row["adjustmentKind"] == null ? undefined : rasterRasterDiffGuardString(row["adjustmentKind"], `${at}.adjustmentKind`),
  };
}

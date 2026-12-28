/** 🧬️ Raster artifact schema — every field with its state class. */
export type SemioColorspace = "rgb" | "rgba" | "grayscale" | "grayscaleAlpha" | "indexed";
export interface SemioImageFrame { delayMs: number; rgba8: Uint8Array }
export interface SemioImageMetadataEntry { key: string; value: string }
/** 🖼️ Decoded raster asset: the shape parsed below; its conformance to the stored Semio image schema is checked where plugins may meet. */
export interface SemioImageSnapshot { schema: string; width: number; height: number; colorspace: SemioColorspace; bitDepth: number; frames: SemioImageFrame[]; icc: Uint8Array | null; metadata: SemioImageMetadataEntry[] }
import { parseRasterLayerContent, type RasterLayerContent } from "./🔤️content/🟦️.ts";
import { layerStyleFault, type LayerStyle as RasterLayerStyle } from "../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/💄️layer-style/🟦️.ts";
export type { RasterLayerStyle };
import { base64StandardDecode } from "@semio-tech/framework/io/base64";
import { parseIntrinsicValue, type IntrinsicValue } from "@semio-tech/framework/value/schema";
import { parseArtifactChild, type ArtifactChild } from "@semio-tech/framework/schema/artifact-reference";

import { type Binary64, type Binary32, binary64Value } from "@semio-tech/framework/value/ieee754";
import { parseBinary64, parseBinary32 } from "@semio-tech/framework/value/ieee754";

export interface RasterArtifact {
  schema: string;
  id: string;
  title?: string;
  canvas: RasterCanvas;
  guides?: RasterGuide[];
  layers: RasterLayerNode[];
  assets: Record<string, ArtifactChild>;
}

/** 🌓️ The closed set of layer blend modes, in the order pickers offer them. */
export const RASTER_BLEND_MODES = ["normal", "multiply", "screen", "overlay", "darken", "lighten", "colorDodge", "colorBurn", "hardLight", "softLight", "difference", "exclusion", "hue", "saturation", "color", "luminosity"] as const;

/** 🌓️ One of {@link RASTER_BLEND_MODES}. */
export type RasterBlendMode = (typeof RASTER_BLEND_MODES)[number];

/** 🖼️ The rectangle of document space that export and composite cover. */
export interface RasterCanvas {
  x: Binary64;
  y: Binary64;
  width: number;
  height: number;
}

export const RASTER_GUIDE_AXES = ["horizontal", "vertical"] as const;
export type RasterGuideAxis = (typeof RASTER_GUIDE_AXES)[number];

/** 📐️ One guide line: a horizontal guide lies at `y = position`, a vertical one at `x = position`. */
export interface RasterGuide {
  axis: RasterGuideAxis;
  position: Binary64;
}

export type RasterLayerNode = RasterLayerPixel | RasterLayerGroup | RasterLayerAdjustment;

export interface RasterLayerPixel {
  kind: "pixel";
  id: string;
  name: string;
  visible: boolean;
  locked: boolean;
  clipping?: boolean;
  alphaLocked?: boolean;
  opacity: Binary32;
  blendMode: RasterBlendMode;
  transform: RasterTransform;
  mask?: RasterLayerMask;
  width?: number;
  height?: number;
  imageKey?: string;
  content?: RasterLayerContent;
  style?: RasterLayerStyle;
}

export interface RasterLayerGroup {
  kind: "group";
  id: string;
  name: string;
  visible: boolean;
  locked: boolean;
  clipping?: boolean;
  opacity: Binary32;
  blendMode: RasterBlendMode;
  transform: RasterTransform;
  mask?: RasterLayerMask;
  children: RasterLayerNode[];
  style?: RasterLayerStyle;
}

export interface RasterLayerAdjustment {
  kind: "adjustment";
  id: string;
  name: string;
  visible: boolean;
  locked: boolean;
  clipping?: boolean;
  opacity: Binary32;
  blendMode: RasterBlendMode;
  transform: RasterTransform;
  adjustmentKind: string;
  params: Record<string, IntrinsicValue>;
}

export interface RasterTransform {
  x: Binary64;
  y: Binary64;
  a: Binary64;
  b: Binary64;
  c: Binary64;
  d: Binary64;
}

export interface RasterLayerMask {
  enabled: boolean;
  linked: boolean;
  invert: boolean;
  width?: number;
  height?: number;
  imageKey?: string;
  transform: RasterTransform;
}


export interface RasterViewportSize {
  width: number;
  height: number;
}

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class rasterRasterArtifactGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const rasterRasterArtifactGuardReject = (at: string, why: string): never => {
  throw new rasterRasterArtifactGuardRefusal(at, why);
};

type rasterRasterArtifactGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type rasterRasterArtifactGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type rasterRasterArtifactGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

/** 🔤️ Octet fields travel as canonical padded base64; in-memory values are already octets. */
export const rasterRasterArtifactGuardOctets = (value: unknown, at: string): Uint8Array => {
  if (value instanceof Uint8Array) return value;
  if (typeof value !== "string") return rasterRasterArtifactGuardReject(at, "value is not a base64 string");
  try {
    return base64StandardDecode(value);
  } catch {
    return rasterRasterArtifactGuardReject(at, "value is not canonical padded base64");
  }
};
export const rasterRasterArtifactGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : rasterRasterArtifactGuardReject(at, "value is not an object");
export const rasterRasterArtifactGuardClosed = (row: Readonly<Record<string, unknown>>, at: string, keys: readonly string[]): Readonly<Record<string, unknown>> => {
  for (const key of Object.keys(row)) if (!keys.includes(key)) rasterRasterArtifactGuardReject(`${at}.${key}`, "unknown property");
  return row;
};
export const rasterRasterArtifactGuardArray = (value: unknown, at: string, bounds: rasterRasterArtifactGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return rasterRasterArtifactGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) rasterRasterArtifactGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) rasterRasterArtifactGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const rasterRasterArtifactGuardString = (value: unknown, at: string, bounds: rasterRasterArtifactGuardTextBounds = {}): string => {
  if (typeof value !== "string") return rasterRasterArtifactGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) rasterRasterArtifactGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) rasterRasterArtifactGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) rasterRasterArtifactGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const rasterRasterArtifactGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : rasterRasterArtifactGuardReject(at, "value is not a boolean"));
export const rasterRasterArtifactGuardNumber = (value: unknown, at: string, bounds: rasterRasterArtifactGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return rasterRasterArtifactGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) rasterRasterArtifactGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) rasterRasterArtifactGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const rasterRasterArtifactGuardInteger = (value: unknown, at: string, bounds: rasterRasterArtifactGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? rasterRasterArtifactGuardNumber(value, at, bounds) : rasterRasterArtifactGuardReject(at, "value is not an integer");
export const rasterRasterArtifactGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : rasterRasterArtifactGuardReject(at, `value is not one of ${members.join(", ")}`);
export const rasterRasterArtifactGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : rasterRasterArtifactGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parseRasterArtifact(value: unknown, at = "$"): RasterArtifact {
  const row = rasterRasterArtifactGuardObject(value, at);
  return {
    schema: rasterRasterArtifactGuardString(row["schema"], `${at}.schema`),
    id: rasterRasterArtifactGuardString(row["id"], `${at}.id`),
    title: row["title"] === undefined ? undefined : rasterRasterArtifactGuardString(row["title"], `${at}.title`),
    canvas: parseRasterCanvas(row["canvas"], `${at}.canvas`),
    ...(row["guides"] === undefined ? {} : { guides: rasterRasterArtifactGuardArray(row["guides"], `${at}.guides`).map((item, index) => parseRasterGuide(item, `${at}.guides[${index}]`)) }),
    layers: rasterRasterArtifactGuardArray(row["layers"], `${at}.layers`).map((item, index) => parseRasterLayerNode(item, `${at}.layers[${index}]`)),
    assets: Object.fromEntries(
      Object.entries(rasterRasterArtifactGuardObject(row["assets"], `${at}.assets`))
        .map(([key, item]) => [key, parseArtifactChild(item)]),
    ),
  };
}

/** 🖼️ Validates decoded image state without opening any carrier. */
export function parseSemioImageSnapshot(value: unknown, at = "$"): SemioImageSnapshot {
  const row = rasterRasterArtifactGuardObject(value, at);
  return {
    schema: rasterRasterArtifactGuardString(row["schema"], `${at}.schema`),
    width: rasterRasterArtifactGuardInteger(row["width"], `${at}.width`, { minimum: 0, maximum: 4294967295 }),
    height: rasterRasterArtifactGuardInteger(row["height"], `${at}.height`, { minimum: 0, maximum: 4294967295 }),
    colorspace: rasterRasterArtifactGuardMember(row["colorspace"] ?? "rgb", `${at}.colorspace`, ["rgb", "rgba", "grayscale", "grayscaleAlpha", "indexed"] as const),
    bitDepth: rasterRasterArtifactGuardInteger(row["bitDepth"] ?? 0, `${at}.bitDepth`, { minimum: 0, maximum: 255 }),
    frames: rasterRasterArtifactGuardArray(row["frames"] ?? [], `${at}.frames`).map((item, index) => {
      const frame = rasterRasterArtifactGuardObject(item, `${at}.frames[${index}]`);
      return { delayMs: rasterRasterArtifactGuardInteger(frame["delayMs"], `${at}.frames[${index}].delayMs`, { minimum: 0, maximum: 4294967295 }), rgba8: rasterRasterArtifactGuardOctets(frame["rgba8"] ?? "", `${at}.frames[${index}].rgba8`) };
    }),
    icc: row["icc"] == null ? null : rasterRasterArtifactGuardOctets(row["icc"], `${at}.icc`),
    metadata: rasterRasterArtifactGuardArray(row["metadata"] ?? [], `${at}.metadata`).map((item, index) => {
      const entry = rasterRasterArtifactGuardObject(item, `${at}.metadata[${index}]`);
      return { key: rasterRasterArtifactGuardString(entry["key"], `${at}.metadata[${index}].key`), value: rasterRasterArtifactGuardString(entry["value"] ?? "", `${at}.metadata[${index}].value`) };
    }),
  };
}

export function parseRasterCanvas(value: unknown, at = "$"): RasterCanvas {
  const row = rasterRasterArtifactGuardObject(value, at);
  return {
    x: parseBinary64(row["x"]),
    y: parseBinary64(row["y"]),
    width: rasterRasterArtifactGuardInteger(row["width"], `${at}.width`, { minimum: 1, maximum: 16384 }),
    height: rasterRasterArtifactGuardInteger(row["height"], `${at}.height`, { minimum: 1, maximum: 16384 }),
  };
}

export function parseRasterGuide(value: unknown, at = "$"): RasterGuide {
  const row = rasterRasterArtifactGuardObject(value, at);
  return { axis: rasterRasterArtifactGuardMember(row["axis"], `${at}.axis`, RASTER_GUIDE_AXES), position: parseBinary64(row["position"]) };
}

export function parseRasterLayerNode(value: unknown, at = "$"): RasterLayerNode {
  const row = rasterRasterArtifactGuardObject(value, at);
  const kind = rasterRasterArtifactGuardMember(row["kind"], `${at}.kind`, ["pixel", "group", "adjustment"] as const);
  const common = {
    id: rasterRasterArtifactGuardString(row["id"], `${at}.id`),
    name: rasterRasterArtifactGuardString(row["name"], `${at}.name`),
    visible: rasterRasterArtifactGuardBoolean(row["visible"], `${at}.visible`),
    locked: rasterRasterArtifactGuardBoolean(row["locked"], `${at}.locked`),
    ...(row["clipping"] === undefined ? {} : { clipping: rasterRasterArtifactGuardBoolean(row["clipping"], `${at}.clipping`) }),
    opacity: parseBinary32(row["opacity"]),
    blendMode: rasterRasterArtifactGuardMember(row["blendMode"], `${at}.blendMode`, RASTER_BLEND_MODES),
    transform: parseRasterTransform(row["transform"], `${at}.transform`),
  };
  if (kind === "pixel") {
    return {
      kind,
      ...common,
      mask: row["mask"] == null ? undefined : parseRasterLayerMask(row["mask"], `${at}.mask`),
      width: row["width"] == null ? undefined : rasterRasterArtifactGuardInteger(row["width"], `${at}.width`, { minimum: 0, maximum: 4294967295 }),
      height: row["height"] == null ? undefined : rasterRasterArtifactGuardInteger(row["height"], `${at}.height`, { minimum: 0, maximum: 4294967295 }),
      imageKey: row["imageKey"] == null ? undefined : rasterRasterArtifactGuardString(row["imageKey"], `${at}.imageKey`),
      ...(row["content"] == null ? {} : { content: parseRasterLayerContent(row["content"], `${at}.content`) }),
      ...(row["alphaLocked"] === undefined ? {} : { alphaLocked: rasterRasterArtifactGuardBoolean(row["alphaLocked"], `${at}.alphaLocked`) }),
      ...(row["style"] == null ? {} : { style: parseRasterLayerStyle(row["style"], `${at}.style`) }),
    };
  }
  if (kind === "group") {
    return {
      kind,
      ...common,
      mask: row["mask"] == null ? undefined : parseRasterLayerMask(row["mask"], `${at}.mask`),
      children: rasterRasterArtifactGuardArray(row["children"], `${at}.children`).map((item, index) => parseRasterLayerNode(item, `${at}.children[${index}]`)),
      ...(row["style"] == null ? {} : { style: parseRasterLayerStyle(row["style"], `${at}.style`) }),
    };
  }
  return {
    kind,
    ...common,
    adjustmentKind: rasterRasterArtifactGuardString(row["adjustmentKind"], `${at}.adjustmentKind`),
    params: Object.fromEntries(
      Object.entries(rasterRasterArtifactGuardObject(row["params"], `${at}.params`))
        .map(([key, item]) => [key, parseIntrinsicValue(item)]),
    ),
  };
}

const RASTER_LAYER_STYLE_MEMBERS = {
  dropShadow: { color: "string", opacity: "number", offsetX: "number", offsetY: "number", blur: "number" },
  outline: { color: "string", width: "number", position: "string" },
  innerShadow: { color: "string", opacity: "number", offsetX: "number", offsetY: "number", blur: "number" },
  outerGlow: { color: "string", opacity: "number", size: "number" },
  innerGlow: { color: "string", opacity: "number", size: "number" },
  colorOverlay: { color: "string" },
  gradientOverlay: { from: "string", to: "string", angle: "number" },
} as const;

/** 💄️ A stored style: at least one effect, each with exactly its members, inside the kernel's ranges. */
export function parseRasterLayerStyle(value: unknown, at = "$"): RasterLayerStyle {
  const row = rasterRasterArtifactGuardClosed(rasterRasterArtifactGuardObject(value, at), at, Object.keys(RASTER_LAYER_STYLE_MEMBERS));
  const style = Object.fromEntries(Object.entries(RASTER_LAYER_STYLE_MEMBERS).filter(([effect]) => row[effect] != null).map(([effect, members]) => {
    const held = rasterRasterArtifactGuardClosed(rasterRasterArtifactGuardObject(row[effect], `${at}.${effect}`), `${at}.${effect}`, Object.keys(members));
    for (const [member, type] of Object.entries(members)) if (typeof held[member] !== type) rasterRasterArtifactGuardReject(`${at}.${effect}.${member}`, `value is not a ${type}`);
    return [effect, { ...held }];
  })) as RasterLayerStyle;
  if (!Object.keys(style).length) return rasterRasterArtifactGuardReject(at, "style paints nothing");
  const position = style.outline?.position;
  if (position !== undefined && !["outside", "center", "inside"].includes(position)) rasterRasterArtifactGuardReject(`${at}.outline.position`, "value is not a position");
  const fault = layerStyleFault(style);
  return fault ? rasterRasterArtifactGuardReject(at, fault) : style;
}

export function parseRasterTransform(value: unknown, at = "$"): RasterTransform {
  const row = rasterRasterArtifactGuardObject(value, at);
  return {
    x: parseBinary64(row["x"]),
    y: parseBinary64(row["y"]),
    a: parseBinary64(row["a"]),
    b: parseBinary64(row["b"]),
    c: parseBinary64(row["c"]),
    d: parseBinary64(row["d"]),
  };
}

export function parseRasterLayerMask(value: unknown, at = "$"): RasterLayerMask {
  const row = rasterRasterArtifactGuardObject(value, at);
  return {
    enabled: rasterRasterArtifactGuardBoolean(row["enabled"], `${at}.enabled`),
    linked: rasterRasterArtifactGuardBoolean(row["linked"], `${at}.linked`),
    invert: rasterRasterArtifactGuardBoolean(row["invert"], `${at}.invert`),
    width: row["width"] == null ? undefined : rasterRasterArtifactGuardInteger(row["width"], `${at}.width`, { minimum: 1, maximum: 16384 }),
    height: row["height"] == null ? undefined : rasterRasterArtifactGuardInteger(row["height"], `${at}.height`, { minimum: 1, maximum: 16384 }),
    imageKey: row["imageKey"] == null ? undefined : rasterRasterArtifactGuardString(row["imageKey"], `${at}.imageKey`, { minLength: 1 }),
    transform: parseRasterTransform(row["transform"], `${at}.transform`),
  };
}

//#region 🔖️JsonProjection
/** 🔢️ The transform's derived numeric values — what compositing math and the JSON wire read; the exact identity stays the words. */
export function rasterTransformNumbers(transform: RasterTransform): { x: number; y: number; a: number; b: number; c: number; d: number } {
  return { x: binary64Value(transform.x), y: binary64Value(transform.y), a: binary64Value(transform.a), b: binary64Value(transform.b), c: binary64Value(transform.c), d: binary64Value(transform.d) };
}

//#endregion 🔖️JsonProjection

export function parseRasterViewportSize(value: unknown, at = "$"): RasterViewportSize {
  const row = rasterRasterArtifactGuardClosed(rasterRasterArtifactGuardObject(value, at), at, ["width", "height"]);
  return {
    width: rasterRasterArtifactGuardNumber(row["width"], `${at}.width`),
    height: rasterRasterArtifactGuardNumber(row["height"], `${at}.height`),
  };
}

export type LayerProtectionNode={id:string;locked:boolean;children?:readonly LayerProtectionNode[]};
export type LayerProtection={locked:boolean;inherited:boolean;descendant:boolean;editable:boolean;structural:boolean;canChangeLock:boolean};
export function layerProtection(layers:readonly LayerProtectionNode[],id:string):LayerProtection|null {
  const lockedBelow=(nodes:readonly LayerProtectionNode[]):boolean=>nodes.some(node=>node.locked||lockedBelow(node.children??[]));
  const visit=(nodes:readonly LayerProtectionNode[],inherited:boolean):LayerProtection|null=>{
    for(const node of nodes) {
      if(node.id===id) {const descendant=lockedBelow(node.children??[]),editable=!node.locked&&!inherited;return {locked:node.locked,inherited,descendant,editable,structural:editable&&!descendant,canChangeLock:!inherited};}
      const found=visit(node.children??[],inherited||node.locked);if(found)return found;
    }
    return null;
  };
  return visit(layers,false);
}

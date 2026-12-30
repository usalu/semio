/** 🧬️ Shooting artifact schema — every field with its state class. */

import { parseArtifactChild, type ArtifactChild } from "@semio-tech/framework/schema/artifact-reference";

export interface ShootingArtifact {
  /** 📜️ @state artifact */
  schema: string;
  /** 🎞️ @state artifact */
  assets: ShootingAsset[];
  /** 📤️ @state artifact */
  savedCameras: ShootingSavedCamera[];
  /** 🎬️ @state artifact */
  scene: ShootingSceneLighting;
  /** 🎥️ @state artifact */
  shots: ShootingShot[];
  /** 🟢️ @state artifact */
  activeShotId: string;
  /** ⚡️ @state artifact */
  activeAssetId: string;
  /** 🎖️ @state artifact @child kind=s.stdio.semio */
  emblem?: ArtifactChild;
}

export interface ShootingCamera {
  position: [number, number, number];
  target: [number, number, number];
  zoom: number;
  fov: number;
  up?: [number, number, number];
  projection?: string;
}

export interface ShootingSavedCamera {
  id: string;
  label: string;
  camera: ShootingCamera;
}

export interface ShootingAsset {
  id: string;
  name: string;
  url: string;
  format: string;
  origin: [number, number, number];
  orientation?: [number, number, number, number];
  scale?: [number, number, number];
}

/** 🧩️ One ordered asset selected by a shot. */
export interface ShootingShotSource {
  assetId: string;
  opacity?: number;
  role?: "subject" | "cutter";
}

export interface ShootingShot {
  id: string;
  label: string;
  width: number;
  height: number;
  format: string;
  shape: string;
  background?: string;
  cameraId?: string;
  drawing?: ShootingDrawing;
  autoFit?: boolean;
  resolution?: number;
  scale?: number;
  sources?: ShootingShotSource[];
  section?: ShootingSection;
}

/** ✂️ The cut plane of a shot's plan or section drawing; the half space `normal` points to is removed. */
export interface ShootingSection {
  origin: [number, number, number];
  normal: [number, number, number];
  hatch: "none" | "solid" | "lines" | "cross";
  fill?: string;
}

export interface ShootingDrawing {
  background: boolean;
  fill: boolean;
  fillColor?: string;
  fillOpacity: number;
  visibleLines: boolean;
  hiddenLines: boolean;
  outlineLines: boolean;
  visibleColor: string;
  hiddenColor: string;
  outlineColor: string;
  visibleWidth: number;
  hiddenWidth: number;
  outlineWidth: number;
  sectionWidth?: number;
  lineEasing: number;
  creaseAngle: number;
  intersectionLines: boolean;
  fillStyle: ShootingFillStyle;
  fillTones: number;
  layerMappings: ShootingLayerMapping[];
}

export type ShootingFillStyle = "shaded" | "flat" | "tones";

export interface ShootingLayerMapping {
  source: string;
  target?: string;
  color?: string;
  width?: number;
  opacity?: number;
  fillColor?: string;
  visible: boolean;
}

export type ShootingDrawingPatch = Partial<Omit<ShootingDrawing, "fillColor" | "sectionWidth">> & {
  sectionWidth?: { value: number | null };
  fillColor?: { value: string | null };
  restoreAbsent?: boolean;
};

export interface ShootingSun {
  enabled: boolean;
  azimuth: number;
  elevation: number;
  intensity: number;
  color: string;
}

export interface ShootingAmbient {
  intensity: number;
  color: string;
}

export interface ShootingShadow {
  enabled: boolean;
  opacity: number;
  softness: number;
}

export interface ShootingMaterial {
  color: string;
  metalness: number;
  roughness: number;
  emissive: string;
  emissiveIntensity: number;
  stroke: string;
}

export interface ShootingSceneLighting {
  background: string;
  sun: ShootingSun;
  ambient: ShootingAmbient;
  shadow: ShootingShadow;
  material: ShootingMaterial;
}

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class shootingShootingArtifactGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const shootingShootingArtifactGuardReject = (at: string, why: string): never => {
  throw new shootingShootingArtifactGuardRefusal(at, why);
};

type shootingShootingArtifactGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type shootingShootingArtifactGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type shootingShootingArtifactGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const shootingShootingArtifactGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : shootingShootingArtifactGuardReject(at, "value is not an object");
export const shootingShootingArtifactGuardClosed = (row: Readonly<Record<string, unknown>>, at: string, keys: readonly string[]): Readonly<Record<string, unknown>> => {
  for (const key of Object.keys(row)) if (!keys.includes(key)) shootingShootingArtifactGuardReject(`${at}.${key}`, "unknown property");
  return row;
};
export const shootingShootingArtifactGuardArray = (value: unknown, at: string, bounds: shootingShootingArtifactGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return shootingShootingArtifactGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) shootingShootingArtifactGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) shootingShootingArtifactGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const shootingShootingArtifactGuardString = (value: unknown, at: string, bounds: shootingShootingArtifactGuardTextBounds = {}): string => {
  if (typeof value !== "string") return shootingShootingArtifactGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) shootingShootingArtifactGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) shootingShootingArtifactGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) shootingShootingArtifactGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const shootingShootingArtifactGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : shootingShootingArtifactGuardReject(at, "value is not a boolean"));
export const shootingShootingArtifactGuardNumber = (value: unknown, at: string, bounds: shootingShootingArtifactGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return shootingShootingArtifactGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) shootingShootingArtifactGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) shootingShootingArtifactGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const shootingShootingArtifactGuardInteger = (value: unknown, at: string, bounds: shootingShootingArtifactGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? shootingShootingArtifactGuardNumber(value, at, bounds) : shootingShootingArtifactGuardReject(at, "value is not an integer");
export const shootingShootingArtifactGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : shootingShootingArtifactGuardReject(at, `value is not one of ${members.join(", ")}`);
export const shootingShootingArtifactGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : shootingShootingArtifactGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parseShootingArtifact(value: unknown, at = "$"): ShootingArtifact {
  const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(value, at), at, ["schema", "assets", "savedCameras", "scene", "shots", "activeShotId", "activeAssetId", "emblem"]);
  const artifact = {
    schema: shootingShootingArtifactGuardString(row["schema"], `${at}.schema`),
    assets: shootingShootingArtifactGuardArray(row["assets"], `${at}.assets`).map((item, index) => parseShootingAsset(item, `${at}.assets[${index}]`)),
    savedCameras: shootingShootingArtifactGuardArray(row["savedCameras"], `${at}.savedCameras`).map((item, index) => parseShootingSavedCamera(item, `${at}.savedCameras[${index}]`)),
    scene: parseShootingSceneLighting(row["scene"], `${at}.scene`),
    shots: shootingShootingArtifactGuardArray(row["shots"], `${at}.shots`).map((item, index) => parseShootingShot(item, `${at}.shots[${index}]`)),
    activeShotId: shootingShootingArtifactGuardString(row["activeShotId"], `${at}.activeShotId`),
    activeAssetId: shootingShootingArtifactGuardString(row["activeAssetId"], `${at}.activeAssetId`),
    emblem: row["emblem"] === undefined ? undefined : parseArtifactChild(row["emblem"]),
  };
  validateShootingSourceReferences(artifact.assets, artifact.shots, at);
  return artifact;
}

/** 🔗️ Rejects explicit source identities that do not resolve in the owning document. */
export function validateShootingSourceReferences(assets: readonly { id: string }[], shots: readonly { sources?: readonly ShootingShotSource[] }[], at = "$"): void {
  const ids = new Set(assets.map((asset) => asset.id));
  shots.forEach((shot, shotIndex) => shot.sources?.forEach((source, sourceIndex) => {
    if (!ids.has(source.assetId)) shootingShootingArtifactGuardReject(`${at}.shots[${shotIndex}].sources[${sourceIndex}].assetId`, "asset does not exist");
  }));
}

/** 📐️ Validates all three persisted coordinates before constructing their fixed tuple. */
function parseShootingVector3(value: unknown, at: string): [number, number, number] {
  const row = shootingShootingArtifactGuardArray(value, at, {minItems: 3, maxItems: 3});
  return [0, 1, 2].map(index => shootingShootingArtifactGuardNumber(row[index], `${at}[${index}]`)) as [number, number, number];
}

/** 🧭️ Validates the four persisted quaternion components before constructing their fixed tuple. */
function parseShootingQuaternion(value: unknown, at: string): [number, number, number, number] {
  const row = shootingShootingArtifactGuardArray(value, at, {minItems: 4, maxItems: 4});
  return [0, 1, 2, 3].map(index => shootingShootingArtifactGuardNumber(row[index], `${at}[${index}]`)) as [number, number, number, number];
}

export function parseShootingCamera(value: unknown, at = "$"): ShootingCamera {
  const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(value, at), at, ["position", "target", "zoom", "fov", "up", "projection"]);
  return {
    position: ((items0) => [shootingShootingArtifactGuardNumber(items0[0], `${at}.position[0]`), shootingShootingArtifactGuardNumber(items0[1], `${at}.position[1]`), shootingShootingArtifactGuardNumber(items0[2], `${at}.position[2]`)])(shootingShootingArtifactGuardArray(row["position"], `${at}.position`, {"minItems": 3, "maxItems": 3})),
    target: ((items0) => [shootingShootingArtifactGuardNumber(items0[0], `${at}.target[0]`), shootingShootingArtifactGuardNumber(items0[1], `${at}.target[1]`), shootingShootingArtifactGuardNumber(items0[2], `${at}.target[2]`)])(shootingShootingArtifactGuardArray(row["target"], `${at}.target`, {"minItems": 3, "maxItems": 3})),
    zoom: shootingShootingArtifactGuardNumber(row["zoom"], `${at}.zoom`),
    fov: shootingShootingArtifactGuardNumber(row["fov"], `${at}.fov`),
    up: row["up"] === undefined ? undefined : ((items0) => [shootingShootingArtifactGuardNumber(items0[0], `${at}.up[0]`), shootingShootingArtifactGuardNumber(items0[1], `${at}.up[1]`), shootingShootingArtifactGuardNumber(items0[2], `${at}.up[2]`)])(shootingShootingArtifactGuardArray(row["up"], `${at}.up`, {"minItems": 3, "maxItems": 3})),
    projection: row["projection"] === undefined ? undefined : shootingShootingArtifactGuardString(row["projection"], `${at}.projection`),
  };
}

export function parseShootingSavedCamera(value: unknown, at = "$"): ShootingSavedCamera {
  const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(value, at), at, ["id", "label", "camera"]);
  return {
    id: shootingShootingArtifactGuardString(row["id"], `${at}.id`),
    label: shootingShootingArtifactGuardString(row["label"], `${at}.label`),
    camera: parseShootingCamera(row["camera"], `${at}.camera`),
  };
}

export function parseShootingAsset(value: unknown, at = "$"): ShootingAsset {
  const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(value, at), at, ["id", "name", "url", "format", "origin", "orientation", "scale"]);
  return {
    id: shootingShootingArtifactGuardString(row["id"], `${at}.id`),
    name: shootingShootingArtifactGuardString(row["name"], `${at}.name`),
    url: shootingShootingArtifactGuardString(row["url"], `${at}.url`),
    format: shootingShootingArtifactGuardString(row["format"], `${at}.format`),
    origin: ((items0) => [shootingShootingArtifactGuardNumber(items0[0], `${at}.origin[0]`), shootingShootingArtifactGuardNumber(items0[1], `${at}.origin[1]`), shootingShootingArtifactGuardNumber(items0[2], `${at}.origin[2]`)])(shootingShootingArtifactGuardArray(row["origin"], `${at}.origin`, {"minItems": 3, "maxItems": 3})),
    orientation: row["orientation"] === undefined ? undefined : ((items0) => [shootingShootingArtifactGuardNumber(items0[0], `${at}.orientation[0]`), shootingShootingArtifactGuardNumber(items0[1], `${at}.orientation[1]`), shootingShootingArtifactGuardNumber(items0[2], `${at}.orientation[2]`), shootingShootingArtifactGuardNumber(items0[3], `${at}.orientation[3]`)])(shootingShootingArtifactGuardArray(row["orientation"], `${at}.orientation`, {"minItems": 4, "maxItems": 4})),
    scale: row["scale"] === undefined ? undefined : ((items0) => [shootingShootingArtifactGuardNumber(items0[0], `${at}.scale[0]`), shootingShootingArtifactGuardNumber(items0[1], `${at}.scale[1]`), shootingShootingArtifactGuardNumber(items0[2], `${at}.scale[2]`)])(shootingShootingArtifactGuardArray(row["scale"], `${at}.scale`, {"minItems": 3, "maxItems": 3})),
  };
}

export function parseShootingShot(value: unknown, at = "$"): ShootingShot {
  const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(value, at), at, ["id", "label", "width", "height", "format", "shape", "background", "cameraId", "drawing", "autoFit", "resolution", "scale", "sources", "section"]);
  return {
    id: shootingShootingArtifactGuardString(row["id"], `${at}.id`),
    label: shootingShootingArtifactGuardString(row["label"], `${at}.label`),
    width: shootingShootingArtifactGuardInteger(row["width"], `${at}.width`, {"minimum": 0, "maximum": 4294967295}),
    height: shootingShootingArtifactGuardInteger(row["height"], `${at}.height`, {"minimum": 0, "maximum": 4294967295}),
    format: shootingShootingArtifactGuardString(row["format"], `${at}.format`),
    shape: shootingShootingArtifactGuardString(row["shape"], `${at}.shape`),
    background: row["background"] === undefined ? undefined : shootingShootingArtifactGuardString(row["background"], `${at}.background`),
    cameraId: row["cameraId"] === undefined ? undefined : shootingShootingArtifactGuardString(row["cameraId"], `${at}.cameraId`),
    ...(row.drawing === undefined ? {} : { drawing: parseShootingDrawing(row.drawing, `${at}.drawing`) }),
    ...(row.autoFit === undefined ? {} : { autoFit: shootingShootingArtifactGuardBoolean(row.autoFit, `${at}.autoFit`) }),
    ...(row.resolution === undefined ? {} : { resolution: shootingShootingArtifactGuardNumber(row.resolution, `${at}.resolution`, {"minimum": 1, "maximum": 2400}) }),
    ...(row.scale === undefined ? {} : { scale: shootingShootingArtifactGuardNumber(row.scale, `${at}.scale`, {"minimum": Number.MIN_VALUE, "maximum": 1000000}) }),
    ...(row.sources === undefined ? {} : { sources: parseShootingShotSources(row.sources, `${at}.sources`) }),
    ...(row.section === undefined ? {} : { section: parseShootingSection(row.section, `${at}.section`) }),
  };
}

/** 🧩️ Parses the ordered selection of distinct stable asset identities. */
export function parseShootingShotSources(value: unknown, at = "$"): ShootingShotSource[] {
  const ids = new Set<string>();
  return shootingShootingArtifactGuardArray(value, at, { maxItems: 256 }).map((item, index) => {
    const path = `${at}[${index}]`;
    const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(item, path), path, ["assetId", "opacity", "role"]);
    const assetId = shootingShootingArtifactGuardString(row.assetId, `${path}.assetId`, { minLength: 1 });
    if (ids.has(assetId)) shootingShootingArtifactGuardReject(`${path}.assetId`, "asset is selected twice");
    ids.add(assetId);
    return { assetId, ...(row.opacity === undefined ? {} : { opacity: shootingShootingArtifactGuardNumber(row.opacity, `${path}.opacity`, { minimum: 0, maximum: 1 }) }), ...(row.role === undefined ? {} : { role: shootingShootingArtifactGuardMember<"subject" | "cutter">(row.role, `${path}.role`, ["subject", "cutter"]) }) };
  });
}

/** ✂️ Parses the cut plane of a shot and checks that its normal has a length. */
export function parseShootingSection(value: unknown, at = "$"): ShootingSection {
  const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(value, at), at, ["origin", "normal", "hatch", "fill"]);
  const vector = (key: string): [number, number, number] => {
    const items = shootingShootingArtifactGuardArray(row[key], `${at}.${key}`, { minItems: 3, maxItems: 3 });
    return [shootingShootingArtifactGuardNumber(items[0], `${at}.${key}[0]`), shootingShootingArtifactGuardNumber(items[1], `${at}.${key}[1]`), shootingShootingArtifactGuardNumber(items[2], `${at}.${key}[2]`)];
  };
  const normal = vector("normal");
  return {
    origin: vector("origin"),
    normal: normal.some((component) => component !== 0) ? normal : shootingShootingArtifactGuardReject(`${at}.normal`, "normal must have a length"),
    hatch: shootingShootingArtifactGuardMember<ShootingSection["hatch"]>(row.hatch, `${at}.hatch`, ["none", "solid", "lines", "cross"]),
    ...(row.fill === undefined ? {} : { fill: shootingShootingArtifactGuardString(row.fill, `${at}.fill`, { pattern: "^#(?:[0-9A-Fa-f]{3}|[0-9A-Fa-f]{6})$" }) }),
  };
}

/** ✒️ Parses the persisted drawing controls and their numeric domains. */
export function parseShootingDrawing(value: unknown, at = "$"): ShootingDrawing {
  const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(value, at), at, [
    "background", "fill", "fillColor", "fillOpacity", "visibleLines", "hiddenLines", "outlineLines",
    "visibleColor", "hiddenColor", "outlineColor", "visibleWidth", "hiddenWidth", "outlineWidth", "sectionWidth", "lineEasing", "creaseAngle", "intersectionLines",
    "fillStyle", "fillTones", "layerMappings",
  ]);
  const flag = (key: string) => shootingShootingArtifactGuardBoolean(row[key], `${at}.${key}`);
  const color = (key: string) => shootingShootingArtifactGuardString(row[key], `${at}.${key}`, { pattern: "^#(?:[0-9A-Fa-f]{3}|[0-9A-Fa-f]{6})$" });
  const number = (key: string, maximum: number) => shootingShootingArtifactGuardNumber(row[key], `${at}.${key}`, { minimum: 0, maximum });
  const width = (key: string) => {
    const result = number(key, 64);
    return result > 0 ? result : shootingShootingArtifactGuardReject(`${at}.${key}`, "width must be positive");
  };
  return {
    background: flag("background"),
    fill: flag("fill"),
    ...(row.fillColor === undefined ? {} : { fillColor: color("fillColor") }),
    ...(row.opacity === undefined ? {} : { opacity: shootingShootingArtifactGuardNumber(row.opacity, `${at}.opacity`, { minimum: 0, maximum: 1 }) }),
    fillOpacity: number("fillOpacity", 1),
    visibleLines: flag("visibleLines"),
    hiddenLines: flag("hiddenLines"),
    outlineLines: flag("outlineLines"),
    visibleColor: color("visibleColor"),
    hiddenColor: color("hiddenColor"),
    outlineColor: color("outlineColor"),
    visibleWidth: width("visibleWidth"),
    hiddenWidth: width("hiddenWidth"),
    outlineWidth: width("outlineWidth"),
    ...(row.sectionWidth === undefined ? {} : { sectionWidth: width("sectionWidth") }),
    lineEasing: number("lineEasing", 10),
    creaseAngle: number("creaseAngle", 180),
    intersectionLines: flag("intersectionLines"),
    fillStyle: parseShootingFillStyle(row.fillStyle, `${at}.fillStyle`),
    fillTones: parseShootingFillTones(row.fillTones, `${at}.fillTones`),
    layerMappings: parseShootingLayerMappings(row.layerMappings, `${at}.layerMappings`),
  };
}

/** 🖌️ Parses one of the persisted fill styles. */
function parseShootingFillStyle(value: unknown, at: string): ShootingFillStyle {
  return shootingShootingArtifactGuardMember<ShootingFillStyle>(value, at, ["shaded", "flat", "tones"]);
}

/** 🪜️ Parses the number of light steps of the `tones` fill style. */
function parseShootingFillTones(value: unknown, at: string): number {
  return shootingShootingArtifactGuardInteger(value, at, { minimum: 2, maximum: 16 });
}

/** 🗂️ Parses a whole layer mapping list, whose entries select distinct source layers. */
export function parseShootingLayerMappings(value: unknown, at = "$"): ShootingLayerMapping[] {
  const sources = new Set<string>();
  return shootingShootingArtifactGuardArray(value, at, { maxItems: 256 }).map((item, index) => {
    const mapping = parseShootingLayerMapping(item, `${at}[${index}]`);
    if (sources.has(mapping.source)) shootingShootingArtifactGuardReject(`${at}[${index}].source`, "source layer is mapped twice");
    sources.add(mapping.source);
    return mapping;
  });
}

/** 🏷️ Parses one layer mapping; `visible` defaults to true and absent optional values stay absent. */
export function parseShootingLayerMapping(value: unknown, at = "$"): ShootingLayerMapping {
  const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(value, at), at, ["source", "target", "color", "width", "fillColor", "opacity", "visible"]);
  const name = (key: string) => shootingShootingArtifactGuardString(row[key], `${at}.${key}`, { minLength: 1, maxLength: 256 });
  const color = (key: string) => shootingShootingArtifactGuardString(row[key], `${at}.${key}`, { pattern: "^#(?:[0-9A-Fa-f]{3}|[0-9A-Fa-f]{6})$" });
  return {
    source: name("source"),
    ...(row.target === undefined ? {} : { target: name("target") }),
    ...(row.color === undefined ? {} : { color: color("color") }),
    ...(row.width === undefined ? {} : { width: shootingShootingArtifactGuardNumber(row.width, `${at}.width`, { minimum: 0, maximum: 64 }) }),
    ...(row.fillColor === undefined ? {} : { fillColor: color("fillColor") }),
    ...(row.opacity === undefined ? {} : { opacity: shootingShootingArtifactGuardNumber(row.opacity, `${at}.opacity`, { minimum: 0, maximum: 1 }) }),
    visible: row.visible === undefined ? true : shootingShootingArtifactGuardBoolean(row.visible, `${at}.visible`),
  };
}

/** 🖌️ Parses sparse drawing edits, including an explicitly cleared fill color. */
export function parseShootingDrawingPatch(value: unknown, at = "$"): ShootingDrawingPatch {
  const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(value, at), at, [
    "background", "fill", "fillColor", "fillOpacity", "visibleLines", "hiddenLines", "outlineLines", "visibleColor",
    "hiddenColor", "outlineColor", "visibleWidth", "hiddenWidth", "outlineWidth", "sectionWidth", "lineEasing", "creaseAngle", "intersectionLines",
    "fillStyle", "fillTones", "layerMappings", "restoreAbsent",
  ]);
  const flag = (key: string) => row[key] === undefined ? undefined : shootingShootingArtifactGuardBoolean(row[key], `${at}.${key}`);
  const color = (value: unknown, where: string) => shootingShootingArtifactGuardString(value, where, { pattern: "^#(?:[0-9A-Fa-f]{3}|[0-9A-Fa-f]{6})$" });
  const optionalColor = (key: string) => row[key] === undefined ? undefined : color(row[key], `${at}.${key}`);
  const number = (key: string, maximum: number) => row[key] === undefined ? undefined : shootingShootingArtifactGuardNumber(row[key], `${at}.${key}`, { minimum: 0, maximum });
  const width = (key: string) => {
    const result = number(key, 64);
    return result === 0 ? shootingShootingArtifactGuardReject(`${at}.${key}`, "width must be positive") : result;
  };
  const fill = row.fillColor === undefined ? undefined : shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(row.fillColor, `${at}.fillColor`), `${at}.fillColor`, ["value"]);
  const sectionWidth = row.sectionWidth === undefined ? undefined : shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(row.sectionWidth, `${at}.sectionWidth`), `${at}.sectionWidth`, ["value"]);
  return {
    background: flag("background"),
    fill: flag("fill"),
    sectionWidth: sectionWidth === undefined ? undefined : { value: sectionWidth.value === null ? null : shootingShootingArtifactGuardNumber(sectionWidth.value, `${at}.sectionWidth.value`, { minimum: Number.MIN_VALUE, maximum: 64 }) },
    fillColor: fill === undefined ? undefined : { value: fill.value === null ? null : color(fill.value, `${at}.fillColor.value`) },
    fillOpacity: number("fillOpacity", 1),
    visibleLines: flag("visibleLines"),
    hiddenLines: flag("hiddenLines"),
    outlineLines: flag("outlineLines"),
    visibleColor: optionalColor("visibleColor"),
    hiddenColor: optionalColor("hiddenColor"),
    outlineColor: optionalColor("outlineColor"),
    visibleWidth: width("visibleWidth"),
    hiddenWidth: width("hiddenWidth"),
    outlineWidth: width("outlineWidth"),
    lineEasing: number("lineEasing", 10),
    creaseAngle: number("creaseAngle", 180),
    intersectionLines: flag("intersectionLines"),
    fillStyle: row.fillStyle === undefined ? undefined : parseShootingFillStyle(row.fillStyle, `${at}.fillStyle`),
    fillTones: row.fillTones === undefined ? undefined : parseShootingFillTones(row.fillTones, `${at}.fillTones`),
    layerMappings: row.layerMappings === undefined ? undefined : parseShootingLayerMappings(row.layerMappings, `${at}.layerMappings`),
    restoreAbsent: flag("restoreAbsent"),
  };
}

export function parseShootingSun(value: unknown, at = "$"): ShootingSun {
  const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(value, at), at, ["enabled", "azimuth", "elevation", "intensity", "color"]);
  return {
    enabled: shootingShootingArtifactGuardBoolean(row["enabled"], `${at}.enabled`),
    azimuth: shootingShootingArtifactGuardNumber(row["azimuth"], `${at}.azimuth`),
    elevation: shootingShootingArtifactGuardNumber(row["elevation"], `${at}.elevation`),
    intensity: shootingShootingArtifactGuardNumber(row["intensity"], `${at}.intensity`),
    color: shootingShootingArtifactGuardString(row["color"], `${at}.color`),
  };
}

export function parseShootingAmbient(value: unknown, at = "$"): ShootingAmbient {
  const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(value, at), at, ["intensity", "color"]);
  return {
    intensity: shootingShootingArtifactGuardNumber(row["intensity"], `${at}.intensity`),
    color: shootingShootingArtifactGuardString(row["color"], `${at}.color`),
  };
}

export function parseShootingShadow(value: unknown, at = "$"): ShootingShadow {
  const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(value, at), at, ["enabled", "opacity", "softness"]);
  return {
    enabled: shootingShootingArtifactGuardBoolean(row["enabled"], `${at}.enabled`),
    opacity: shootingShootingArtifactGuardNumber(row["opacity"], `${at}.opacity`),
    softness: shootingShootingArtifactGuardNumber(row["softness"], `${at}.softness`),
  };
}

export function parseShootingMaterial(value: unknown, at = "$"): ShootingMaterial {
  const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(value, at), at, ["color", "metalness", "roughness", "emissive", "emissiveIntensity", "stroke"]);
  return {
    color: shootingShootingArtifactGuardString(row["color"], `${at}.color`),
    metalness: shootingShootingArtifactGuardNumber(row["metalness"], `${at}.metalness`),
    roughness: shootingShootingArtifactGuardNumber(row["roughness"], `${at}.roughness`),
    emissive: shootingShootingArtifactGuardString(row["emissive"], `${at}.emissive`),
    emissiveIntensity: shootingShootingArtifactGuardNumber(row["emissiveIntensity"], `${at}.emissiveIntensity`),
    stroke: row["stroke"] === undefined ? "#000000" : shootingShootingArtifactGuardString(row["stroke"], `${at}.stroke`),
  };
}

export function parseShootingSceneLighting(value: unknown, at = "$"): ShootingSceneLighting {
  const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(value, at), at, ["background", "sun", "ambient", "shadow", "material"]);
  return {
    background: shootingShootingArtifactGuardString(row["background"], `${at}.background`),
    sun: parseShootingSun(row["sun"], `${at}.sun`),
    ambient: parseShootingAmbient(row["ambient"], `${at}.ambient`),
    shadow: parseShootingShadow(row["shadow"], `${at}.shadow`),
    material: parseShootingMaterial(row["material"], `${at}.material`),
  };
}

export interface ShootingRetainedCommandStepContract {
  readonly maxRawBytes: number;
  readonly maxDecodedItems: number;
  readonly maxWorkUnitsPerStep: number;
  readonly maxOutputBytes: number;
  readonly maxStepMicros: number;
  readonly maxCheckpointBytes?: number;
  readonly maxInFlightPages?: number;
}

export function parseShootingRetainedCommandStepContract(value: unknown, at = "$"): ShootingRetainedCommandStepContract {
  const row = shootingShootingArtifactGuardClosed(shootingShootingArtifactGuardObject(value, at), at, ["maxRawBytes", "maxDecodedItems", "maxWorkUnitsPerStep", "maxOutputBytes", "maxStepMicros", "maxCheckpointBytes", "maxInFlightPages"]);
  return {
    maxRawBytes: shootingShootingArtifactGuardInteger(row["maxRawBytes"], `${at}.maxRawBytes`, {"minimum": 1}),
    maxDecodedItems: shootingShootingArtifactGuardInteger(row["maxDecodedItems"], `${at}.maxDecodedItems`, {"minimum": 1}),
    maxWorkUnitsPerStep: shootingShootingArtifactGuardInteger(row["maxWorkUnitsPerStep"], `${at}.maxWorkUnitsPerStep`, {"minimum": 1}),
    maxOutputBytes: shootingShootingArtifactGuardInteger(row["maxOutputBytes"], `${at}.maxOutputBytes`, {"minimum": 1}),
    maxStepMicros: shootingShootingArtifactGuardInteger(row["maxStepMicros"], `${at}.maxStepMicros`, {"minimum": 1, "maximum": 7999}),
    maxCheckpointBytes: row["maxCheckpointBytes"] === undefined ? undefined : shootingShootingArtifactGuardInteger(row["maxCheckpointBytes"], `${at}.maxCheckpointBytes`, {"minimum": 1}),
    maxInFlightPages: row["maxInFlightPages"] === undefined ? undefined : shootingShootingArtifactGuardInteger(row["maxInFlightPages"], `${at}.maxInFlightPages`, {"minimum": 1}),
  };
}

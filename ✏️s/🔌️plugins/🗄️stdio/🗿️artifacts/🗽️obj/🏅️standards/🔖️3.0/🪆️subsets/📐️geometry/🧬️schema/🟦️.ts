import { type Binary64 } from "@semio-tech/framework/value/ieee754";
import { binary64Value, parseBinary64 } from "@semio-tech/framework/value/ieee754";
/** 🧬️ ObjArtifact schema facet — mirrors 🦀️.rs field-for-field (same shape as
 * ObjSnapshot; see 📸️snapshot/🟦️.ts for the per-field doc comments). */
export interface ObjVertex { x: Binary64; y: Binary64; z: Binary64; w?: Binary64; color?: [Binary64, Binary64, Binary64]; }
export interface ObjTexCoord { u: Binary64; v: Binary64; w?: Binary64; }
export interface ObjNormal { x: Binary64; y: Binary64; z: Binary64; }
export interface ObjFaceVertex { vertex: number; texcoord?: number; normal?: number; }
export interface ObjFace { vertices: ObjFaceVertex[]; }
export interface ObjGroup { name: string; faces: bigint[]; }
export interface ObjObject { name: string; faces: bigint[]; }
export interface ObjUsemtlRange { faceIndexFrom: bigint; material: string; }
export interface ObjSmoothingRange { faceIndexFrom: bigint; group?: number; }
export interface ObjUnknownStatement { lineIndex: bigint; raw: string; }

export interface ObjArtifact {
  /** 🧊️ @state artifact */ schema: string;
  /** 🕸️ @state artifact */ vertices: ObjVertex[];
  /** 🔷️ @state artifact */ texcoords: ObjTexCoord[];
  /** 📐️ @state artifact */ normals: ObjNormal[];
  /** 🔲️ @state artifact */ faces: ObjFace[];
  /** 🪣️ @state artifact */ groups: ObjGroup[];
  /** 🧱️ @state artifact */ objects: ObjObject[];
  /** 🗿️ @state artifact */ mtllib?: string;
  /** 📦️ @state artifact */ usemtl: ObjUsemtlRange[];
  /** 🌊️ @state artifact */ smoothingGroups: ObjSmoothingRange[];
  /** 📜️ @state artifact */ unknownStatements: ObjUnknownStatement[];
}

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class stdioObj30GeometryArtifactGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const stdioObj30GeometryArtifactGuardReject = (at: string, why: string): never => {
  throw new stdioObj30GeometryArtifactGuardRefusal(at, why);
};

type stdioObj30GeometryArtifactGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type stdioObj30GeometryArtifactGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type stdioObj30GeometryArtifactGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const stdioObj30GeometryArtifactGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : stdioObj30GeometryArtifactGuardReject(at, "value is not an object");
export const stdioObj30GeometryArtifactGuardClosed = (row: Readonly<Record<string, unknown>>, at: string, keys: readonly string[]): Readonly<Record<string, unknown>> => {
  for (const key of Object.keys(row)) if (!keys.includes(key)) stdioObj30GeometryArtifactGuardReject(`${at}.${key}`, "unknown property");
  return row;
};
export const stdioObj30GeometryArtifactGuardArray = (value: unknown, at: string, bounds: stdioObj30GeometryArtifactGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return stdioObj30GeometryArtifactGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) stdioObj30GeometryArtifactGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) stdioObj30GeometryArtifactGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const stdioObj30GeometryArtifactGuardString = (value: unknown, at: string, bounds: stdioObj30GeometryArtifactGuardTextBounds = {}): string => {
  if (typeof value !== "string") return stdioObj30GeometryArtifactGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) stdioObj30GeometryArtifactGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) stdioObj30GeometryArtifactGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) stdioObj30GeometryArtifactGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const stdioObj30GeometryArtifactGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : stdioObj30GeometryArtifactGuardReject(at, "value is not a boolean"));
export const stdioObj30GeometryArtifactGuardNumber = (value: unknown, at: string, bounds: stdioObj30GeometryArtifactGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return stdioObj30GeometryArtifactGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) stdioObj30GeometryArtifactGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) stdioObj30GeometryArtifactGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const stdioObj30GeometryArtifactGuardInteger = (value: unknown, at: string, bounds: stdioObj30GeometryArtifactGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? stdioObj30GeometryArtifactGuardNumber(value, at, bounds) : stdioObj30GeometryArtifactGuardReject(at, "value is not an integer");
export const stdioObj30GeometryArtifactGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : stdioObj30GeometryArtifactGuardReject(at, `value is not one of ${members.join(", ")}`);
export const stdioObj30GeometryArtifactGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : stdioObj30GeometryArtifactGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parseObjArtifact(value: unknown, at = "$"): ObjArtifact {
  const row = stdioObj30GeometryArtifactGuardClosed(stdioObj30GeometryArtifactGuardObject(value, at), at, ["schema", "vertices", "texcoords", "normals", "faces", "groups", "objects", "mtllib", "usemtl", "smoothingGroups", "unknownStatements"]);
  return {
    schema: stdioObj30GeometryArtifactGuardString(row["schema"], `${at}.schema`),
    vertices: stdioObj30GeometryArtifactGuardArray(row["vertices"], `${at}.vertices`).map((item, index) => parseObjVertex(item, `${at}.vertices[${index}]`)),
    texcoords: stdioObj30GeometryArtifactGuardArray(row["texcoords"], `${at}.texcoords`).map((item, index) => parseObjTexCoord(item, `${at}.texcoords[${index}]`)),
    normals: stdioObj30GeometryArtifactGuardArray(row["normals"], `${at}.normals`).map((item, index) => parseObjNormal(item, `${at}.normals[${index}]`)),
    faces: stdioObj30GeometryArtifactGuardArray(row["faces"], `${at}.faces`).map((item, index) => parseObjFace(item, `${at}.faces[${index}]`)),
    groups: stdioObj30GeometryArtifactGuardArray(row["groups"], `${at}.groups`).map((item, index) => parseObjGroup(item, `${at}.groups[${index}]`)),
    objects: stdioObj30GeometryArtifactGuardArray(row["objects"], `${at}.objects`).map((item, index) => parseObjObject(item, `${at}.objects[${index}]`)),
    mtllib: row["mtllib"] === undefined ? undefined : stdioObj30GeometryArtifactGuardString(row["mtllib"], `${at}.mtllib`),
    usemtl: stdioObj30GeometryArtifactGuardArray(row["usemtl"], `${at}.usemtl`).map((item, index) => parseObjUsemtlRange(item, `${at}.usemtl[${index}]`)),
    smoothingGroups: stdioObj30GeometryArtifactGuardArray(row["smoothingGroups"], `${at}.smoothingGroups`).map((item, index) => parseObjSmoothingRange(item, `${at}.smoothingGroups[${index}]`)),
    unknownStatements: stdioObj30GeometryArtifactGuardArray(row["unknownStatements"], `${at}.unknownStatements`).map((item, index) => parseObjUnknownStatement(item, `${at}.unknownStatements[${index}]`)),
  };
}

export function parseObjColor(value: unknown, at = "$"): [Binary64, Binary64, Binary64] {
  const color = stdioObj30GeometryArtifactGuardArray(value, at);
  if (color.length !== 3) throw new Error(`${at} needs three color components`);
  const result: [Binary64, Binary64, Binary64] = [parseBinary64(color[0]), parseBinary64(color[1]), parseBinary64(color[2])];
  if (result.some((component) => { const n = binary64Value(component); return !Number.isFinite(n) || n < 0 || n > 1; })) throw new Error(`${at} needs finite components in [0,1]`);
  return result;
}

export function parseObjVertex(value: unknown, at = "$"): ObjVertex {
  const row = stdioObj30GeometryArtifactGuardObject(value, at);
  if (row["w"] !== undefined && row["color"] !== undefined) throw new Error(`${at} cannot combine weight and color`);
  return {
    x: parseBinary64(row["x"]),
    y: parseBinary64(row["y"]),
    z: parseBinary64(row["z"]),
    w: row["w"] === undefined ? undefined : parseBinary64(row["w"]),
    color: row["color"] === undefined ? undefined : parseObjColor(row["color"], `${at}.color`),
  };
}

export function parseObjTexCoord(value: unknown, at = "$"): ObjTexCoord {
  const row = stdioObj30GeometryArtifactGuardObject(value, at);
  return {
    u: parseBinary64(row["u"]),
    v: parseBinary64(row["v"]),
    w: row["w"] === undefined ? undefined : parseBinary64(row["w"]),
  };
}

export function parseObjNormal(value: unknown, at = "$"): ObjNormal {
  const row = stdioObj30GeometryArtifactGuardObject(value, at);
  return {
    x: parseBinary64(row["x"]),
    y: parseBinary64(row["y"]),
    z: parseBinary64(row["z"]),
  };
}

export function parseObjFaceVertex(value: unknown, at = "$"): ObjFaceVertex {
  const row = stdioObj30GeometryArtifactGuardClosed(stdioObj30GeometryArtifactGuardObject(value, at), at, ["vertex", "texcoord", "normal"]);
  return {
    vertex: stdioObj30GeometryArtifactGuardInteger(row["vertex"], `${at}.vertex`, {"minimum": 0, "maximum": 4294967295}),
    texcoord: row["texcoord"] === undefined ? undefined : stdioObj30GeometryArtifactGuardInteger(row["texcoord"], `${at}.texcoord`, {"minimum": 0, "maximum": 4294967295}),
    normal: row["normal"] === undefined ? undefined : stdioObj30GeometryArtifactGuardInteger(row["normal"], `${at}.normal`, {"minimum": 0, "maximum": 4294967295}),
  };
}

export function parseObjFace(value: unknown, at = "$"): ObjFace {
  const row = stdioObj30GeometryArtifactGuardClosed(stdioObj30GeometryArtifactGuardObject(value, at), at, ["vertices"]);
  return {
    vertices: stdioObj30GeometryArtifactGuardArray(row["vertices"], `${at}.vertices`).map((item, index) => parseObjFaceVertex(item, `${at}.vertices[${index}]`)),
  };
}

export function parseObjGroup(value: unknown, at = "$"): ObjGroup {
  const row = stdioObj30GeometryArtifactGuardObject(value, at);
  return {
    name: stdioObj30GeometryArtifactGuardString(row["name"], `${at}.name`),
    faces: stdioObj30GeometryArtifactGuardArray(row["faces"], `${at}.faces`).map((item, index) => parseObjSourceIndex(item, `${at}.faces[${index}]`)),
  };
}

export function parseObjObject(value: unknown, at = "$"): ObjObject {
  const row = stdioObj30GeometryArtifactGuardObject(value, at);
  return {
    name: stdioObj30GeometryArtifactGuardString(row["name"], `${at}.name`),
    faces: stdioObj30GeometryArtifactGuardArray(row["faces"], `${at}.faces`).map((item, index) => parseObjSourceIndex(item, `${at}.faces[${index}]`)),
  };
}

export function parseObjUsemtlRange(value: unknown, at = "$"): ObjUsemtlRange {
  const row = stdioObj30GeometryArtifactGuardObject(value, at);
  return {
    faceIndexFrom: parseObjSourceIndex(row["faceIndexFrom"], `${at}.faceIndexFrom`),
    material: stdioObj30GeometryArtifactGuardString(row["material"], `${at}.material`),
  };
}

export function parseObjSmoothingRange(value: unknown, at = "$"): ObjSmoothingRange {
  const row = stdioObj30GeometryArtifactGuardObject(value, at);
  return {
    faceIndexFrom: parseObjSourceIndex(row["faceIndexFrom"], `${at}.faceIndexFrom`),
    group: row["group"] === undefined ? undefined : stdioObj30GeometryArtifactGuardInteger(row["group"], `${at}.group`, {"minimum": 0,"maximum":4294967295}),
  };
}

export function parseObjUnknownStatement(value: unknown, at = "$"): ObjUnknownStatement {
  const row = stdioObj30GeometryArtifactGuardObject(value, at);
  const lineIndex = row["lineIndex"];
  if (typeof lineIndex !== "bigint" || lineIndex < 0n || lineIndex > 18446744073709551615n) stdioObj30GeometryArtifactGuardReject(`${at}.lineIndex`, "value is not an unsigned 64-bit integer");
  return {
    lineIndex: lineIndex as bigint,
    raw: stdioObj30GeometryArtifactGuardString(row["raw"], `${at}.raw`),
  };
}

/** 🔢️ Own exact unsigned source indices independently from occurrence availability. */
export function parseObjSourceIndex(value:unknown,at="$"):bigint{
  if(typeof value!=="bigint"||value<0n||value>18446744073709551615n)stdioObj30GeometryArtifactGuardReject(at,"value is not an unsigned 64-bit integer");
  return value as bigint;
}

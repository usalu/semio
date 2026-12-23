/** 🧬️ DxfSnapshot schema facet — complete per DXF R12 ASCII spec. Mirrors
 * `📸️snapshot/🦀️.rs` field-for-field (camelCase). */

/** 🧮 Typed union over DXF group-code value kinds (string/integer/double/point-component). */
export type DxfValue =
  | { kind: 'str'; value: string }
  | { kind: 'int'; value: number }
  | { kind: 'double'; value: number }
  | { kind: 'point'; value: [number, number, number] };

export type DxfGroupCode = [number, DxfValue];

/** 🏷️ One raw DXF group-code/value pair — raw-retention unit only. */
export interface DxfTag {
  code: number;
  value: string;
}

/** 🏷️ One `$VAR` header entry. */
export interface DxfHeaderVar {
  name: string;
  groupCode: number;
  value: DxfValue;
  extraGroupCodes?: DxfGroupCode[];
}

/** 🗂️ `LAYER` table entry. */
export interface DxfLayer {
  name: string;
  color: number;
  linetype: string;
  flags: number;
  unknownGroupCodes?: DxfGroupCode[];
}

/** 🗂️ `STYLE` table entry. */
export interface DxfStyle {
  name: string;
  flags: number;
  fontName: string;
  unknownGroupCodes?: DxfGroupCode[];
}

/** 🗂️ `LTYPE` table entry. */
export interface DxfLinetype {
  name: string;
  flags: number;
  description: string;
  unknownGroupCodes?: DxfGroupCode[];
}

/** 🗂️ The three name-keyed table kinds this codec typed-models. */
export interface DxfTables {
  layers: DxfLayer[];
  styles: DxfStyle[];
  linetypes: DxfLinetype[];
}

/** 🕳️ Raw retention for any table kind other than LAYER/STYLE/LTYPE. */
export interface DxfOtherTable {
  name: string;
  tags: DxfTag[];
}

/** 📍 One `POLYLINE` vertex record. */
export interface DxfVertex {
  x: number;
  y: number;
  z: number;
  bulge: number;
  unknownGroupCodes?: DxfGroupCode[];
}

type Vec3 = [number, number, number];

/** 📐️ The R12 entity set this codec types directly; `other` retains any unmodeled kind. */
export interface DxfLwVertex {
  x: number;
  y: number;
  bulge: number;
  unknownGroupCodes?: DxfGroupCode[];
}

export type DxfEntity =
  | { line: { start: Vec3; end: Vec3; layer: string; unknownGroupCodes?: DxfGroupCode[] } }
  | { circle: { center: Vec3; radius: number; layer: string; unknownGroupCodes?: DxfGroupCode[] } }
  | { arc: { center: Vec3; radius: number; startAngle: number; endAngle: number; layer: string; unknownGroupCodes?: DxfGroupCode[] } }
  | { polyline: { vertices: DxfVertex[]; closed: boolean; layer: string; unknownGroupCodes?: DxfGroupCode[] } }
  | { text: { position: Vec3; height: number; value: string; layer: string; unknownGroupCodes?: DxfGroupCode[] } }
  | { solid: { points: [Vec3, Vec3, Vec3, Vec3]; layer: string; unknownGroupCodes?: DxfGroupCode[] } }
  | { insert: { blockName: string; position: Vec3; scale: Vec3; rotation: number; layer: string; unknownGroupCodes?: DxfGroupCode[] } }
  | { lwPolyline: { vertices: DxfLwVertex[]; closed: boolean; elevation: number; layer: string; unknownGroupCodes?: DxfGroupCode[] } }
  | { ellipse: { center: Vec3; majorAxis: Vec3; ratio: number; startParam: number; endParam: number; normal: Vec3; layer: string; unknownGroupCodes?: DxfGroupCode[] } }
  | { spline: { degree: number; flags: number; knots: number[]; controlPoints: Vec3[]; weights: number[]; fitPoints: Vec3[]; layer: string; unknownGroupCodes?: DxfGroupCode[] } }
  | { mText: { position: Vec3; height: number; width: number; rotation: number; value: string; layer: string; unknownGroupCodes?: DxfGroupCode[] } }
  | { face3d: { points: [Vec3, Vec3, Vec3, Vec3]; invisibleEdges: number; layer: string; unknownGroupCodes?: DxfGroupCode[] } }
  | { point: { position: Vec3; layer: string; unknownGroupCodes?: DxfGroupCode[] } }
  | { mesh: { vertices: Vec3[]; faces: number[][]; edges: [number, number][]; creases: number[]; subdivisionLevel: number; layer: string; unknownGroupCodes?: DxfGroupCode[] } }
  | { polyfaceMesh: { vertices: Vec3[]; faces: number[][]; hiddenEdges?: number[]; layer: string; unknownGroupCodes?: DxfGroupCode[] } }
  | { other: { kind: string; groupCodes?: DxfGroupCode[] } };

/** 🧱 One `BLOCK` — name, base point, its own nested entity list. */
export interface DxfBlock {
  name: string;
  basePoint: Vec3;
  entities: DxfEntity[];
  unknownGroupCodes?: DxfGroupCode[];
}

/** 🧬️ Complete `stdio.dxf` (r12) document snapshot. */
export interface DxfSnapshot {
  schema: string;
  headerVars: DxfHeaderVar[];
  tables: DxfTables;
  otherTables: DxfOtherTable[];
  blocks: DxfBlock[];
  entities: DxfEntity[];
}

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class stdioDxfR12HeaderSnapshotGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const stdioDxfR12HeaderSnapshotGuardReject = (at: string, why: string): never => {
  throw new stdioDxfR12HeaderSnapshotGuardRefusal(at, why);
};

type stdioDxfR12HeaderSnapshotGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type stdioDxfR12HeaderSnapshotGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type stdioDxfR12HeaderSnapshotGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const stdioDxfR12HeaderSnapshotGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : stdioDxfR12HeaderSnapshotGuardReject(at, "value is not an object");
export const stdioDxfR12HeaderSnapshotGuardArray = (value: unknown, at: string, bounds: stdioDxfR12HeaderSnapshotGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return stdioDxfR12HeaderSnapshotGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) stdioDxfR12HeaderSnapshotGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) stdioDxfR12HeaderSnapshotGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const stdioDxfR12HeaderSnapshotGuardString = (value: unknown, at: string, bounds: stdioDxfR12HeaderSnapshotGuardTextBounds = {}): string => {
  if (typeof value !== "string") return stdioDxfR12HeaderSnapshotGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) stdioDxfR12HeaderSnapshotGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) stdioDxfR12HeaderSnapshotGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) stdioDxfR12HeaderSnapshotGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const stdioDxfR12HeaderSnapshotGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : stdioDxfR12HeaderSnapshotGuardReject(at, "value is not a boolean"));
export const stdioDxfR12HeaderSnapshotGuardNumber = (value: unknown, at: string, bounds: stdioDxfR12HeaderSnapshotGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return stdioDxfR12HeaderSnapshotGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) stdioDxfR12HeaderSnapshotGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) stdioDxfR12HeaderSnapshotGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const stdioDxfR12HeaderSnapshotGuardInteger = (value: unknown, at: string, bounds: stdioDxfR12HeaderSnapshotGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? stdioDxfR12HeaderSnapshotGuardNumber(value, at, bounds) : stdioDxfR12HeaderSnapshotGuardReject(at, "value is not an integer");
export const stdioDxfR12HeaderSnapshotGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : stdioDxfR12HeaderSnapshotGuardReject(at, `value is not one of ${members.join(", ")}`);
export const stdioDxfR12HeaderSnapshotGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : stdioDxfR12HeaderSnapshotGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parseDxfSnapshot(value: unknown, at = "$"): DxfSnapshot {
  const row = stdioDxfR12HeaderSnapshotGuardObject(value, at);
  return {
    schema: stdioDxfR12HeaderSnapshotGuardString(row["schema"], `${at}.schema`),
    headerVars: stdioDxfR12HeaderSnapshotGuardArray(row["headerVars"], `${at}.headerVars`).map((item, index) => parseDxfHeaderVar(item, `${at}.headerVars[${index}]`)),
    tables: parseDxfTables(row["tables"], `${at}.tables`),
    otherTables: stdioDxfR12HeaderSnapshotGuardArray(row["otherTables"], `${at}.otherTables`).map((item, index) => parseDxfOtherTable(item, `${at}.otherTables[${index}]`)),
    blocks: stdioDxfR12HeaderSnapshotGuardArray(row["blocks"], `${at}.blocks`).map((item, index) => parseDxfBlock(item, `${at}.blocks[${index}]`)),
    entities: stdioDxfR12HeaderSnapshotGuardArray(row["entities"], `${at}.entities`).map((item, index) => parseDxfEntity(item, `${at}.entities[${index}]`)),
  };
}

export function parseDxfTag(value: unknown, at = "$"): DxfTag {
  const row = stdioDxfR12HeaderSnapshotGuardObject(value, at);
  return {
    code: stdioDxfR12HeaderSnapshotGuardInteger(row["code"], `${at}.code`),
    value: stdioDxfR12HeaderSnapshotGuardString(row["value"], `${at}.value`),
  };
}

export function parseDxfHeaderVar(value: unknown, at = "$"): DxfHeaderVar {
  const row = stdioDxfR12HeaderSnapshotGuardObject(value, at);
  return {
    name: stdioDxfR12HeaderSnapshotGuardString(row["name"], `${at}.name`),
    groupCode: stdioDxfR12HeaderSnapshotGuardInteger(row["groupCode"], `${at}.groupCode`),
    value: parseDxfValue(row["value"], `${at}.value`),
    extraGroupCodes: row["extraGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row["extraGroupCodes"], `${at}.extraGroupCodes`).map((item, index) => parseDxfGroupCode(item, `${at}.extraGroupCodes[${index}]`)),
  };
}

export function parseDxfLayer(value: unknown, at = "$"): DxfLayer {
  const row = stdioDxfR12HeaderSnapshotGuardObject(value, at);
  return {
    name: stdioDxfR12HeaderSnapshotGuardString(row["name"], `${at}.name`),
    color: stdioDxfR12HeaderSnapshotGuardInteger(row["color"], `${at}.color`),
    linetype: stdioDxfR12HeaderSnapshotGuardString(row["linetype"], `${at}.linetype`),
    flags: stdioDxfR12HeaderSnapshotGuardInteger(row["flags"], `${at}.flags`),
    unknownGroupCodes: row["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row["unknownGroupCodes"], `${at}.unknownGroupCodes`).map((item, index) => parseDxfGroupCode(item, `${at}.unknownGroupCodes[${index}]`)),
  };
}

export function parseDxfStyle(value: unknown, at = "$"): DxfStyle {
  const row = stdioDxfR12HeaderSnapshotGuardObject(value, at);
  return {
    name: stdioDxfR12HeaderSnapshotGuardString(row["name"], `${at}.name`),
    flags: stdioDxfR12HeaderSnapshotGuardInteger(row["flags"], `${at}.flags`),
    fontName: stdioDxfR12HeaderSnapshotGuardString(row["fontName"], `${at}.fontName`),
    unknownGroupCodes: row["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row["unknownGroupCodes"], `${at}.unknownGroupCodes`).map((item, index) => parseDxfGroupCode(item, `${at}.unknownGroupCodes[${index}]`)),
  };
}

export function parseDxfLinetype(value: unknown, at = "$"): DxfLinetype {
  const row = stdioDxfR12HeaderSnapshotGuardObject(value, at);
  return {
    name: stdioDxfR12HeaderSnapshotGuardString(row["name"], `${at}.name`),
    flags: stdioDxfR12HeaderSnapshotGuardInteger(row["flags"], `${at}.flags`),
    description: stdioDxfR12HeaderSnapshotGuardString(row["description"], `${at}.description`),
    unknownGroupCodes: row["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row["unknownGroupCodes"], `${at}.unknownGroupCodes`).map((item, index) => parseDxfGroupCode(item, `${at}.unknownGroupCodes[${index}]`)),
  };
}

export function parseDxfTables(value: unknown, at = "$"): DxfTables {
  const row = stdioDxfR12HeaderSnapshotGuardObject(value, at);
  return {
    layers: stdioDxfR12HeaderSnapshotGuardArray(row["layers"], `${at}.layers`).map((item, index) => parseDxfLayer(item, `${at}.layers[${index}]`)),
    styles: stdioDxfR12HeaderSnapshotGuardArray(row["styles"], `${at}.styles`).map((item, index) => parseDxfStyle(item, `${at}.styles[${index}]`)),
    linetypes: stdioDxfR12HeaderSnapshotGuardArray(row["linetypes"], `${at}.linetypes`).map((item, index) => parseDxfLinetype(item, `${at}.linetypes[${index}]`)),
  };
}

export function parseDxfOtherTable(value: unknown, at = "$"): DxfOtherTable {
  const row = stdioDxfR12HeaderSnapshotGuardObject(value, at);
  return {
    name: stdioDxfR12HeaderSnapshotGuardString(row["name"], `${at}.name`),
    tags: stdioDxfR12HeaderSnapshotGuardArray(row["tags"], `${at}.tags`).map((item, index) => parseDxfTag(item, `${at}.tags[${index}]`)),
  };
}

export function parseDxfVertex(value: unknown, at = "$"): DxfVertex {
  const row = stdioDxfR12HeaderSnapshotGuardObject(value, at);
  return {
    x: stdioDxfR12HeaderSnapshotGuardNumber(row["x"], `${at}.x`),
    y: stdioDxfR12HeaderSnapshotGuardNumber(row["y"], `${at}.y`),
    z: stdioDxfR12HeaderSnapshotGuardNumber(row["z"], `${at}.z`),
    bulge: stdioDxfR12HeaderSnapshotGuardNumber(row["bulge"], `${at}.bulge`),
    unknownGroupCodes: row["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row["unknownGroupCodes"], `${at}.unknownGroupCodes`).map((item, index) => parseDxfGroupCode(item, `${at}.unknownGroupCodes[${index}]`)),
  };
}

export function parseDxfBlock(value: unknown, at = "$"): DxfBlock {
  const row = stdioDxfR12HeaderSnapshotGuardObject(value, at);
  return {
    name: stdioDxfR12HeaderSnapshotGuardString(row["name"], `${at}.name`),
    basePoint: parseVec3(row["basePoint"], `${at}.basePoint`),
    entities: stdioDxfR12HeaderSnapshotGuardArray(row["entities"], `${at}.entities`).map((item, index) => parseDxfEntity(item, `${at}.entities[${index}]`)),
    unknownGroupCodes: row["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row["unknownGroupCodes"], `${at}.unknownGroupCodes`).map((item, index) => parseDxfGroupCode(item, `${at}.unknownGroupCodes[${index}]`)),
  };
}

export function parseDxfLwVertex(value: unknown, at = "$"): DxfLwVertex {
  const row = stdioDxfR12HeaderSnapshotGuardObject(value, at);
  return {
    x: stdioDxfR12HeaderSnapshotGuardNumber(row["x"], `${at}.x`),
    y: stdioDxfR12HeaderSnapshotGuardNumber(row["y"], `${at}.y`),
    bulge: stdioDxfR12HeaderSnapshotGuardNumber(row["bulge"], `${at}.bulge`),
    unknownGroupCodes: row["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row["unknownGroupCodes"], `${at}.unknownGroupCodes`).map((item, index) => parseDxfGroupCode(item, `${at}.unknownGroupCodes`)),
  };
}

export function parseDxfEntity(value: unknown, at = "$"): DxfEntity {
  return ((row0) => { if (row0["line"] !== undefined) return { line: ((row1) => ({ start: parseVec3(row1["start"], `${at}.line.start`), end: parseVec3(row1["end"], `${at}.line.end`), layer: stdioDxfR12HeaderSnapshotGuardString(row1["layer"], `${at}.line.layer`), unknownGroupCodes: row1["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["unknownGroupCodes"], `${at}.line.unknownGroupCodes`).map((item2, index2) => parseDxfGroupCode(item2, `${at}.line.unknownGroupCodes[${index2}]`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["line"], `${at}.line`)) }; if (row0["circle"] !== undefined) return { circle: ((row1) => ({ center: parseVec3(row1["center"], `${at}.circle.center`), radius: stdioDxfR12HeaderSnapshotGuardNumber(row1["radius"], `${at}.circle.radius`), layer: stdioDxfR12HeaderSnapshotGuardString(row1["layer"], `${at}.circle.layer`), unknownGroupCodes: row1["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["unknownGroupCodes"], `${at}.circle.unknownGroupCodes`).map((item2, index2) => parseDxfGroupCode(item2, `${at}.circle.unknownGroupCodes[${index2}]`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["circle"], `${at}.circle`)) }; if (row0["arc"] !== undefined) return { arc: ((row1) => ({ center: parseVec3(row1["center"], `${at}.arc.center`), radius: stdioDxfR12HeaderSnapshotGuardNumber(row1["radius"], `${at}.arc.radius`), startAngle: stdioDxfR12HeaderSnapshotGuardNumber(row1["startAngle"], `${at}.arc.startAngle`), endAngle: stdioDxfR12HeaderSnapshotGuardNumber(row1["endAngle"], `${at}.arc.endAngle`), layer: stdioDxfR12HeaderSnapshotGuardString(row1["layer"], `${at}.arc.layer`), unknownGroupCodes: row1["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["unknownGroupCodes"], `${at}.arc.unknownGroupCodes`).map((item2, index2) => parseDxfGroupCode(item2, `${at}.arc.unknownGroupCodes[${index2}]`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["arc"], `${at}.arc`)) }; if (row0["polyline"] !== undefined) return { polyline: ((row1) => ({ vertices: stdioDxfR12HeaderSnapshotGuardArray(row1["vertices"], `${at}.polyline.vertices`).map((item2, index2) => parseDxfVertex(item2, `${at}.polyline.vertices[${index2}]`)), closed: stdioDxfR12HeaderSnapshotGuardBoolean(row1["closed"], `${at}.polyline.closed`), layer: stdioDxfR12HeaderSnapshotGuardString(row1["layer"], `${at}.polyline.layer`), unknownGroupCodes: row1["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["unknownGroupCodes"], `${at}.polyline.unknownGroupCodes`).map((item2, index2) => parseDxfGroupCode(item2, `${at}.polyline.unknownGroupCodes[${index2}]`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["polyline"], `${at}.polyline`)) }; if (row0["text"] !== undefined) return { text: ((row1) => ({ position: parseVec3(row1["position"], `${at}.text.position`), height: stdioDxfR12HeaderSnapshotGuardNumber(row1["height"], `${at}.text.height`), value: stdioDxfR12HeaderSnapshotGuardString(row1["value"], `${at}.text.value`), layer: stdioDxfR12HeaderSnapshotGuardString(row1["layer"], `${at}.text.layer`), unknownGroupCodes: row1["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["unknownGroupCodes"], `${at}.text.unknownGroupCodes`).map((item2, index2) => parseDxfGroupCode(item2, `${at}.text.unknownGroupCodes[${index2}]`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["text"], `${at}.text`)) }; if (row0["solid"] !== undefined) return { solid: ((row1) => ({ points: ((items2) => [parseVec3(items2[0], `${at}.solid.points[0]`), parseVec3(items2[1], `${at}.solid.points[1]`), parseVec3(items2[2], `${at}.solid.points[2]`), parseVec3(items2[3], `${at}.solid.points[3]`)])(stdioDxfR12HeaderSnapshotGuardArray(row1["points"], `${at}.solid.points`, {"minItems": 4, "maxItems": 4})), layer: stdioDxfR12HeaderSnapshotGuardString(row1["layer"], `${at}.solid.layer`), unknownGroupCodes: row1["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["unknownGroupCodes"], `${at}.solid.unknownGroupCodes`).map((item2, index2) => parseDxfGroupCode(item2, `${at}.solid.unknownGroupCodes[${index2}]`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["solid"], `${at}.solid`)) }; if (row0["insert"] !== undefined) return { insert: ((row1) => ({ blockName: stdioDxfR12HeaderSnapshotGuardString(row1["blockName"], `${at}.insert.blockName`), position: parseVec3(row1["position"], `${at}.insert.position`), scale: parseVec3(row1["scale"], `${at}.insert.scale`), rotation: stdioDxfR12HeaderSnapshotGuardNumber(row1["rotation"], `${at}.insert.rotation`), layer: stdioDxfR12HeaderSnapshotGuardString(row1["layer"], `${at}.insert.layer`), unknownGroupCodes: row1["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["unknownGroupCodes"], `${at}.insert.unknownGroupCodes`).map((item2, index2) => parseDxfGroupCode(item2, `${at}.insert.unknownGroupCodes[${index2}]`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["insert"], `${at}.insert`)) }; if (row0["lwPolyline"] !== undefined) return { lwPolyline: ((row1) => ({ vertices: stdioDxfR12HeaderSnapshotGuardArray(row1["vertices"], `${at}.lwPolyline.vertices`).map((item) => parseDxfLwVertex(item, `${at}.lwPolyline.vertices`)), closed: stdioDxfR12HeaderSnapshotGuardBoolean(row1["closed"], `${at}.lwPolyline.closed`), elevation: stdioDxfR12HeaderSnapshotGuardNumber(row1["elevation"], `${at}.lwPolyline.elevation`), layer: stdioDxfR12HeaderSnapshotGuardString(row1["layer"], `${at}.lwPolyline.layer`), unknownGroupCodes: row1["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["unknownGroupCodes"], `${at}.lwPolyline.unknownGroupCodes`).map((item, index) => parseDxfGroupCode(item, `${at}.lwPolyline.unknownGroupCodes`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["lwPolyline"], `${at}.lwPolyline`)) }; if (row0["ellipse"] !== undefined) return { ellipse: ((row1) => ({ center: parseVec3(row1["center"], `${at}.ellipse.center`), majorAxis: parseVec3(row1["majorAxis"], `${at}.ellipse.majorAxis`), ratio: stdioDxfR12HeaderSnapshotGuardNumber(row1["ratio"], `${at}.ellipse.ratio`), startParam: stdioDxfR12HeaderSnapshotGuardNumber(row1["startParam"], `${at}.ellipse.startParam`), endParam: stdioDxfR12HeaderSnapshotGuardNumber(row1["endParam"], `${at}.ellipse.endParam`), normal: parseVec3(row1["normal"], `${at}.ellipse.normal`), layer: stdioDxfR12HeaderSnapshotGuardString(row1["layer"], `${at}.ellipse.layer`), unknownGroupCodes: row1["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["unknownGroupCodes"], `${at}.ellipse.unknownGroupCodes`).map((item, index) => parseDxfGroupCode(item, `${at}.ellipse.unknownGroupCodes`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["ellipse"], `${at}.ellipse`)) }; if (row0["spline"] !== undefined) return { spline: ((row1) => ({ degree: stdioDxfR12HeaderSnapshotGuardNumber(row1["degree"], `${at}.spline.degree`), flags: stdioDxfR12HeaderSnapshotGuardNumber(row1["flags"], `${at}.spline.flags`), knots: stdioDxfR12HeaderSnapshotGuardArray(row1["knots"], `${at}.spline.knots`).map((item) => stdioDxfR12HeaderSnapshotGuardNumber(item, `${at}.spline.knots`)), controlPoints: stdioDxfR12HeaderSnapshotGuardArray(row1["controlPoints"], `${at}.spline.controlPoints`).map((item) => parseVec3(item, `${at}.spline.controlPoints`)), weights: stdioDxfR12HeaderSnapshotGuardArray(row1["weights"], `${at}.spline.weights`).map((item) => stdioDxfR12HeaderSnapshotGuardNumber(item, `${at}.spline.weights`)), fitPoints: stdioDxfR12HeaderSnapshotGuardArray(row1["fitPoints"], `${at}.spline.fitPoints`).map((item) => parseVec3(item, `${at}.spline.fitPoints`)), layer: stdioDxfR12HeaderSnapshotGuardString(row1["layer"], `${at}.spline.layer`), unknownGroupCodes: row1["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["unknownGroupCodes"], `${at}.spline.unknownGroupCodes`).map((item, index) => parseDxfGroupCode(item, `${at}.spline.unknownGroupCodes`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["spline"], `${at}.spline`)) }; if (row0["mText"] !== undefined) return { mText: ((row1) => ({ position: parseVec3(row1["position"], `${at}.mText.position`), height: stdioDxfR12HeaderSnapshotGuardNumber(row1["height"], `${at}.mText.height`), width: stdioDxfR12HeaderSnapshotGuardNumber(row1["width"], `${at}.mText.width`), rotation: stdioDxfR12HeaderSnapshotGuardNumber(row1["rotation"], `${at}.mText.rotation`), value: stdioDxfR12HeaderSnapshotGuardString(row1["value"], `${at}.mText.value`), layer: stdioDxfR12HeaderSnapshotGuardString(row1["layer"], `${at}.mText.layer`), unknownGroupCodes: row1["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["unknownGroupCodes"], `${at}.mText.unknownGroupCodes`).map((item, index) => parseDxfGroupCode(item, `${at}.mText.unknownGroupCodes`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["mText"], `${at}.mText`)) }; if (row0["face3d"] !== undefined) return { face3d: ((row1) => ({ points: ((items) => [0, 1, 2, 3].map((index) => parseVec3(items[index], `${at}.face3d.points`)) as [Vec3, Vec3, Vec3, Vec3])(stdioDxfR12HeaderSnapshotGuardArray(row1["points"], `${at}.face3d.points`, {"minItems": 4, "maxItems": 4})), invisibleEdges: stdioDxfR12HeaderSnapshotGuardNumber(row1["invisibleEdges"], `${at}.face3d.invisibleEdges`), layer: stdioDxfR12HeaderSnapshotGuardString(row1["layer"], `${at}.face3d.layer`), unknownGroupCodes: row1["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["unknownGroupCodes"], `${at}.face3d.unknownGroupCodes`).map((item, index) => parseDxfGroupCode(item, `${at}.face3d.unknownGroupCodes`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["face3d"], `${at}.face3d`)) }; if (row0["point"] !== undefined) return { point: ((row1) => ({ position: parseVec3(row1["position"], `${at}.point.position`), layer: stdioDxfR12HeaderSnapshotGuardString(row1["layer"], `${at}.point.layer`), unknownGroupCodes: row1["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["unknownGroupCodes"], `${at}.point.unknownGroupCodes`).map((item, index) => parseDxfGroupCode(item, `${at}.point.unknownGroupCodes`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["point"], `${at}.point`)) }; if (row0["mesh"] !== undefined) return { mesh: ((row1) => ({ vertices: stdioDxfR12HeaderSnapshotGuardArray(row1["vertices"], `${at}.mesh.vertices`).map((item) => parseVec3(item, `${at}.mesh.vertices`)), faces: stdioDxfR12HeaderSnapshotGuardArray(row1["faces"], `${at}.mesh.faces`).map((item) => stdioDxfR12HeaderSnapshotGuardArray(item, `${at}.mesh.faces`).map((item) => stdioDxfR12HeaderSnapshotGuardNumber(item, `${at}.mesh.faces`))), edges: stdioDxfR12HeaderSnapshotGuardArray(row1["edges"], `${at}.mesh.edges`).map((item) => stdioDxfR12HeaderSnapshotGuardArray(item, `${at}.mesh.edges`, {"minItems": 2, "maxItems": 2}).map((index) => stdioDxfR12HeaderSnapshotGuardNumber(index, `${at}.mesh.edges`)) as [number, number]), creases: stdioDxfR12HeaderSnapshotGuardArray(row1["creases"], `${at}.mesh.creases`).map((item) => stdioDxfR12HeaderSnapshotGuardNumber(item, `${at}.mesh.creases`)), subdivisionLevel: stdioDxfR12HeaderSnapshotGuardNumber(row1["subdivisionLevel"], `${at}.mesh.subdivisionLevel`), layer: stdioDxfR12HeaderSnapshotGuardString(row1["layer"], `${at}.mesh.layer`), unknownGroupCodes: row1["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["unknownGroupCodes"], `${at}.mesh.unknownGroupCodes`).map((item, index) => parseDxfGroupCode(item, `${at}.mesh.unknownGroupCodes`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["mesh"], `${at}.mesh`)) }; if (row0["polyfaceMesh"] !== undefined) return { polyfaceMesh: ((row1) => ({ vertices: stdioDxfR12HeaderSnapshotGuardArray(row1["vertices"], `${at}.polyfaceMesh.vertices`).map((item) => parseVec3(item, `${at}.polyfaceMesh.vertices`)), faces: stdioDxfR12HeaderSnapshotGuardArray(row1["faces"], `${at}.polyfaceMesh.faces`).map((item) => stdioDxfR12HeaderSnapshotGuardArray(item, `${at}.polyfaceMesh.faces`).map((item) => stdioDxfR12HeaderSnapshotGuardNumber(item, `${at}.polyfaceMesh.faces`))), hiddenEdges: row1["hiddenEdges"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["hiddenEdges"], `${at}.polyfaceMesh.hiddenEdges`).map((item) => stdioDxfR12HeaderSnapshotGuardNumber(item, `${at}.polyfaceMesh.hiddenEdges`)), layer: stdioDxfR12HeaderSnapshotGuardString(row1["layer"], `${at}.polyfaceMesh.layer`), unknownGroupCodes: row1["unknownGroupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["unknownGroupCodes"], `${at}.polyfaceMesh.unknownGroupCodes`).map((item, index) => parseDxfGroupCode(item, `${at}.polyfaceMesh.unknownGroupCodes`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["polyfaceMesh"], `${at}.polyfaceMesh`)) }; if (row0["other"] !== undefined) return { other: ((row1) => ({ kind: stdioDxfR12HeaderSnapshotGuardString(row1["kind"], `${at}.other.kind`), groupCodes: row1["groupCodes"] === undefined ? undefined : stdioDxfR12HeaderSnapshotGuardArray(row1["groupCodes"], `${at}.other.groupCodes`).map((item2, index2) => parseDxfGroupCode(item2, `${at}.other.groupCodes[${index2}]`)) }))(stdioDxfR12HeaderSnapshotGuardObject(row0["other"], `${at}.other`)) }; return stdioDxfR12HeaderSnapshotGuardReject(`${at}`, "value matches no variant"); })(stdioDxfR12HeaderSnapshotGuardObject(value, `${at}`));
}

export function parseDxfGroupCode(value: unknown, at = "$"): DxfGroupCode {
  return ((items0) => [stdioDxfR12HeaderSnapshotGuardInteger(items0[0], `${at}[0]`), parseDxfValue(items0[1], `${at}[1]`)])(stdioDxfR12HeaderSnapshotGuardArray(value, `${at}`, {"minItems": 2, "maxItems": 2}));
}

export function parseDxfValue(value: unknown, at = "$"): DxfValue {
  return ((row0) => { switch (stdioDxfR12HeaderSnapshotGuardMember(row0["kind"], `${at}.kind`, ["str", "int", "double", "point"] as const)) { case "str": return { kind: "str", value: stdioDxfR12HeaderSnapshotGuardString(row0["value"], `${at}.value`) }; case "int": return { kind: "int", value: stdioDxfR12HeaderSnapshotGuardInteger(row0["value"], `${at}.value`) }; case "double": return { kind: "double", value: stdioDxfR12HeaderSnapshotGuardNumber(row0["value"], `${at}.value`) }; case "point": return { kind: "point", value: ((items1) => [stdioDxfR12HeaderSnapshotGuardNumber(items1[0], `${at}.value[0]`), stdioDxfR12HeaderSnapshotGuardNumber(items1[1], `${at}.value[1]`), stdioDxfR12HeaderSnapshotGuardNumber(items1[2], `${at}.value[2]`)])(stdioDxfR12HeaderSnapshotGuardArray(row0["value"], `${at}.value`, {"minItems": 3, "maxItems": 3})) }; } })(stdioDxfR12HeaderSnapshotGuardObject(value, `${at}`));
}

export function parseVec3(value: unknown, at = "$"): Vec3 {
  return ((items0) => [stdioDxfR12HeaderSnapshotGuardNumber(items0[0], `${at}[0]`), stdioDxfR12HeaderSnapshotGuardNumber(items0[1], `${at}[1]`), stdioDxfR12HeaderSnapshotGuardNumber(items0[2], `${at}[2]`)])(stdioDxfR12HeaderSnapshotGuardArray(value, `${at}`, {"minItems": 3, "maxItems": 3}));
}

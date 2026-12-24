/** 🧬️ CAD document composed from four model slots and ordered drawing/topology children. */
import { parseArtifactChild, type ArtifactChild } from "@semio-tech/framework/schema/artifact-reference";
export type { ArtifactChild } from "@semio-tech/framework/schema/artifact-reference";

export type CadChild<S extends "model" | "drawing" | "brep"> = ArtifactChild & { target: ArtifactChild["target"] & { dialect: { artifactKind: "s.stdio.semio"; standard: "v1"; subset: S } } };
export type CadBrepChild = CadChild<"brep">;

export interface CadReference {
  id: string;
  sourceUrl: string;
  mediaKind: string;
  origin: [number, number, number];
  orientation: [number, number, number, number] | null;
  scale: number | null;
  widthWorld: number;
  hidden: boolean;
  locked: boolean;
  opacity: number | null;
}

export type CadReferenceList = CadReference[];
export interface CadNode { id: string; label: string; kind: string }
export interface CadLayer { id: string; name: string; color?: string; material?: string; hidden: boolean; locked: boolean }
export interface CadAnnotationAnchor { objectId: string; fraction: [number, number, number]; point: [number, number, number] }
export interface CadAnnotation { id: string; modelDefinitionId: string; kind: "linear" | "aligned" | "angular" | "radial" | "note"; anchors: CadAnnotationAnchor[]; offset: [number, number, number]; axis: [number, number, number]; text: string; layer?: string }
export interface CadConstructionPlane { id: string; label: string; origin: [number, number, number]; xAxis: [number, number, number]; yAxis: [number, number, number]; layer?: string }

export interface CadArtifact {
  /** 📐️ @state artifact */ schema: string;
  /** 🆔️ @state artifact */ id: string;
  /** 🧊️ @state artifact @child kind=s.stdio.semio */ shapeModel?: ArtifactChild;
  /** 🏢️ @state artifact @child kind=s.stdio.semio */ buildingModel?: ArtifactChild;
  /** 🏋️ @state artifact @child kind=s.stdio.semio */ energyModel?: ArtifactChild;
  /** 🏗️ @state artifact @child kind=s.stdio.semio */ structureClassicModel?: ArtifactChild;
  /** ✏️ @state artifact @child kind=s.stdio.semio many */ drawings: ArtifactChild[];
  /** 🔷️ @state artifact @child kind=s.stdio.semio many */ breps: CadBrepChild[];
  /** 🔗️ @state artifact */ referencesByModelDefinitionId: Record<string, CadReferenceList>;
  /** 🔘️ @state artifact */ nodes: CadNode[];
  /** 🔘️ @state artifact */ annotations?: CadAnnotation[];
  /** 🔘️ @state artifact */ constructionPlanes?: CadConstructionPlane[];
  /** 🔘️ @state artifact */ layers?: CadLayer[];
}

function object(value: unknown, at: string): Record<string, unknown> {
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new Error(`${at}: value must be an object`);
  return value as Record<string, unknown>;
}

function exact(row: Record<string, unknown>, allowed: readonly string[], required: readonly string[], at: string): void {
  const keys = Object.keys(row);
  const foreign = keys.find((key) => !allowed.includes(key));
  if (foreign !== undefined) throw new Error(`${at}: unknown field ${foreign}`);
  const missing = required.find((key) => !Object.hasOwn(row, key));
  if (missing !== undefined) throw new Error(`${at}: missing field ${missing}`);
}

function string(value: unknown, at: string): string {
  if (typeof value !== "string") throw new Error(`${at}: value must be a string`);
  return value;
}

function number(value: unknown, at: string): number {
  if (typeof value !== "number" || !Number.isFinite(value)) throw new Error(`${at}: value must be a finite number`);
  return value;
}

function boolean(value: unknown, at: string): boolean {
  if (typeof value !== "boolean") throw new Error(`${at}: value must be a boolean`);
  return value;
}

function array(value: unknown, at: string): unknown[] {
  if (!Array.isArray(value)) throw new Error(`${at}: value must be an array`);
  return value;
}

function fixedNumbers<T extends number>(value: unknown, size: T, at: string): number[] {
  const values = array(value, at).map((item, index) => number(item, `${at}[${index}]`));
  if (values.length !== size) throw new Error(`${at}: expected ${size} numbers`);
  return values;
}

/** 🪪️ Parses one exact model, drawing or topology identity, including CAD's identity and subtype laws. */
export function parseCadChild<S extends "model" | "drawing" | "brep">(value: unknown, subset: S, at = "$"): CadChild<S> {
  const child = parseArtifactChild(value);
  const dialect = child.target.dialect;
  if (dialect.artifactKind !== "s.stdio.semio" || dialect.standard !== "v1" || dialect.subset !== subset) throw new Error(`${at}: expected s.stdio.semio@v1/${subset}`);
  return { childId: child.childId, target: { artifactId: child.target.artifactId, dialect: { artifactKind: "s.stdio.semio", standard: "v1", subset } } };
}

export function parseCadNode(value: unknown, at = "$"): CadNode {
  const row = object(value, at);
  exact(row, ["id", "label", "kind"], ["id", "label", "kind"], at);
  return { id: string(row.id, `${at}.id`), label: string(row.label, `${at}.label`), kind: string(row.kind, `${at}.kind`) };
}

/** 🗂️ Parses one named layer. */
export function parseCadLayer(value: unknown, at = "$"): CadLayer {
  const row = object(value, at);
  exact(row, ["id", "name", "color", "material", "hidden", "locked"], ["id", "name", "hidden", "locked"], at);
  const result: CadLayer = { id: string(row.id, `${at}.id`), name: string(row.name, `${at}.name`), hidden: boolean(row.hidden, `${at}.hidden`), locked: boolean(row.locked, `${at}.locked`) };
  if (Object.hasOwn(row, "color")) result.color = string(row.color, `${at}.color`);
  if (Object.hasOwn(row, "material")) result.material = string(row.material, `${at}.material`);
  return result;
}

export function parseCadReference(value: unknown, at = "$"): CadReference {
  const row = object(value, at);
  const keys = ["id", "sourceUrl", "mediaKind", "origin", "orientation", "scale", "widthWorld", "hidden", "locked", "opacity"];
  exact(row, keys, keys, at);
  const nullableNumber = (input: unknown, path: string): number | null => input === null ? null : number(input, path);
  return {
    id: string(row.id, `${at}.id`),
    sourceUrl: string(row.sourceUrl, `${at}.sourceUrl`),
    mediaKind: string(row.mediaKind, `${at}.mediaKind`),
    origin: fixedNumbers(row.origin, 3, `${at}.origin`) as [number, number, number],
    orientation: row.orientation === null ? null : fixedNumbers(row.orientation, 4, `${at}.orientation`) as [number, number, number, number],
    scale: nullableNumber(row.scale, `${at}.scale`),
    widthWorld: number(row.widthWorld, `${at}.widthWorld`),
    hidden: boolean(row.hidden, `${at}.hidden`),
    locked: boolean(row.locked, `${at}.locked`),
    opacity: nullableNumber(row.opacity, `${at}.opacity`),
  };
}

export function parseCadReferences(value: unknown, at = "$"): Record<string, CadReferenceList> {
  const row = object(value, at);
  return Object.fromEntries(Object.entries(row).map(([key, list]) => [key, array(list, `${at}.${key}`).map((item, index) => parseCadReference(item, `${at}.${key}[${index}]`))]));
}

/** 🪪️ Parses only persisted CAD fields and rejects former flat geometry and UI selection state. */
export function parseCadArtifact(value: unknown, at = "$"): CadArtifact {
  const row = object(value, at);
  const allowed = ["schema", "id", "shapeModel", "buildingModel", "energyModel", "structureClassicModel", "drawings", "breps", "referencesByModelDefinitionId", "nodes", "annotations", "constructionPlanes", "layers"];
  exact(row, allowed, ["schema", "id", "drawings", "breps", "referencesByModelDefinitionId", "nodes"], at);
  const result: CadArtifact = {
    schema: string(row.schema, `${at}.schema`),
    id: string(row.id, `${at}.id`),
    drawings: array(row.drawings, `${at}.drawings`).map((item, index) => parseCadChild(item, "drawing", `${at}.drawings[${index}]`)),
    breps: array(row.breps, `${at}.breps`).map((item, index) => parseCadChild(item, "brep", `${at}.breps[${index}]`)),
    referencesByModelDefinitionId: parseCadReferences(row.referencesByModelDefinitionId, `${at}.referencesByModelDefinitionId`),
    nodes: array(row.nodes, `${at}.nodes`).map((item, index) => parseCadNode(item, `${at}.nodes[${index}]`)),
  };
  for (const key of ["shapeModel", "buildingModel", "energyModel", "structureClassicModel"] as const) {
    if (Object.hasOwn(row, key)) result[key] = parseCadChild(row[key], "model", `${at}.${key}`);
  }
  if (Object.hasOwn(row, "annotations")) result.annotations = array(row.annotations, `${at}.annotations`).map((item, index) => parseCadAnnotation(item, `${at}.annotations[${index}]`));
  if (Object.hasOwn(row, "constructionPlanes")) result.constructionPlanes = array(row.constructionPlanes, `${at}.constructionPlanes`).map((item, index) => parseCadConstructionPlane(item, `${at}.constructionPlanes[${index}]`));
  if (Object.hasOwn(row, "layers")) result.layers = array(row.layers, `${at}.layers`).map((item, index) => parseCadLayer(item, `${at}.layers[${index}]`));
  return result;
}

const point3 = (value: unknown, at: string) => fixedNumbers(value, 3, at) as [number, number, number];

/** 🗒️ Parses one persistent dimension or note. */
export function parseCadAnnotation(value: unknown, at = "$"): CadAnnotation {
  const row = object(value, at);
  exact(row, ["id", "modelDefinitionId", "kind", "anchors", "offset", "axis", "text", "layer"], ["id", "modelDefinitionId", "kind", "anchors"], at);
  const kind = string(row.kind, `${at}.kind`);
  if (!["linear", "aligned", "angular", "radial", "note"].includes(kind)) throw new Error(`${at}.kind: unknown annotation kind`);
  return {
    id: string(row.id, `${at}.id`),
    modelDefinitionId: string(row.modelDefinitionId, `${at}.modelDefinitionId`),
    kind: kind as CadAnnotation["kind"],
    anchors: array(row.anchors, `${at}.anchors`).map((item, index) => {
      const path = `${at}.anchors[${index}]`, anchor = object(item, path);
      exact(anchor, ["objectId", "fraction", "point"], ["point"], path);
      return { objectId: anchor.objectId === undefined ? "" : string(anchor.objectId, `${path}.objectId`), fraction: anchor.fraction === undefined ? [0, 0, 0] : point3(anchor.fraction, `${path}.fraction`), point: point3(anchor.point, `${path}.point`) };
    }),
    offset: row.offset === undefined ? [0, 0, 0] : point3(row.offset, `${at}.offset`),
    axis: row.axis === undefined ? [0, 0, 0] : point3(row.axis, `${at}.axis`),
    text: row.text === undefined ? "" : string(row.text, `${at}.text`),
    ...(row.layer === undefined ? {} : { layer: string(row.layer, `${at}.layer`) }),
  };
}

/** 📐️ Parses one named construction plane. */
export function parseCadConstructionPlane(value: unknown, at = "$"): CadConstructionPlane {
  const row = object(value, at);
  const keys = ["id", "label", "origin", "xAxis", "yAxis"];
  exact(row, [...keys, "layer"], keys, at);
  return { ...(row.layer === undefined ? {} : { layer: string(row.layer, `${at}.layer`) }), id: string(row.id, `${at}.id`), label: string(row.label, `${at}.label`), origin: point3(row.origin, `${at}.origin`), xAxis: point3(row.xAxis, `${at}.xAxis`), yAxis: point3(row.yAxis, `${at}.yAxis`) };
}

export const cadContractObject = object;
export const cadContractExact = exact;
export const cadContractString = string;
export const cadContractArray = array;
export const cadContractNumber = number;
export const cadContractBoolean = boolean;
export const cadContractFixedNumbers = fixedNumbers;

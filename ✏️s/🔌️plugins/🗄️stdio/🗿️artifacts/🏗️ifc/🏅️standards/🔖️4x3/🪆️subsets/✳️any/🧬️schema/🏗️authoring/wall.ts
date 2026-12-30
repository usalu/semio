/** 🧱️ Create positioned IFC4.3 walls through sparse, reversible graph transactions. */
import type { IfcEntity, IfcSnapshot, IfcValue } from "../📸️snapshot/🟦️.ts";
import type { IfcDiff } from "../🔺️diff/🟦️.ts";
import { ifcAttributeDeclarations, ifcIsSubtype } from "../📚️catalog/🟦️.ts";
import { ifcReal, ifcNumber } from "../../🚪️io/step.ts";
import type { IfcIoSteps } from "../../🚪️io/control.ts";
import { LengthUnitWork } from "../../../../../../📐️geometry/📏️units/🟦️.ts";
import { Ifc4GeometryGraph } from "../../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/📖️reader/🟦️.ts";
import { IfcGeometryGraph } from "../../🚪️io/geometry.ts";

export type Ifc4x3PrismKind = "wall" | "slab" | "column" | "beam" | "round-column";
type RectangularDimensions = { name: string; length: number; thickness: number; height: number; kind?: Exclude<Ifc4x3PrismKind,"round-column"> };
type RoundColumnDimensions = { name: string; radius: number; height: number; kind: "round-column" };
type WallDimensions = RectangularDimensions | RoundColumnDimensions;
interface WallPosition { x: number; y: number }
type SpatialNames = { project: string; site: string; building: string; storey: string };
const guidKeys = ["project", "site", "building", "storey", "wall", "projectSite", "siteBuilding", "buildingStorey", "containment"] as const;
export type Ifc4x3WallAuthoring = WallDimensions & {
  firstId: bigint;
  position?: WallPosition;
  spatialNames?: SpatialNames;
  guids: Record<typeof guidKeys[number], string>;
}
export type Ifc4x3WallInsertion = WallDimensions & {
  position: WallPosition;
  guid: string;
  containmentGuid?: string;
  storeyId?: bigint;
}

const lastId = 18446744073709551615n;
const guidShape = /^[0-3][0-9A-Za-z_$]{21}$/;
const unset: IfcValue = { kind: "unset" };
const txt = (value: string): IfcValue => ({ kind: "string", value });
const en = (value: string): IfcValue => ({ kind: "enum", value });
const agg = (value: IfcValue[]): IfcValue => ({ kind: "aggregate", value });
const ref = (value: bigint): IfcValue => ({ kind: "reference", value });
const origin: WallPosition = { x: 0, y: 0 };
const defaults: SpatialNames = { project: "Project", site: "Site", building: "Building", storey: "Storey" };

function isIfc4x3(snapshot: IfcSnapshot): boolean {
  const schema = snapshot.header.fileSchema;
  return schema.length === 1 && schema[0]?.kind === "aggregate" && schema[0].value.length === 1 &&
    schema[0].value[0]?.kind === "string" && schema[0].value[0].value === "IFC4X3_ADD2";
}

function plain(value: unknown, keys: readonly string[]): boolean {
  if (value === null || typeof value !== "object" || Object.getPrototypeOf(value) !== Object.prototype ||
      Reflect.ownKeys(value).length !== keys.length) return false;
  return keys.every(key => {
    const descriptor = Object.getOwnPropertyDescriptor(value, key);
    return !!descriptor && "value" in descriptor;
  });
}

function label(value: unknown): value is string {
  if (typeof value !== "string") return false;
  let chars = 0;
  for (const char of value) {
    const code = char.codePointAt(0)!;
    if (++chars > 255 || code >= 0xd800 && code <= 0xdfff) return false;
  }
  return true;
}

function checkDimensions(value: WallDimensions, position: WallPosition): void {
  if (Object.hasOwn(value, "kind") && value.kind !== "wall" && value.kind !== "slab" && value.kind !== "column" && value.kind !== "beam" && value.kind !== "round-column") throw Error("wall.kind");
  if (!label(value.name)) throw Error("wall.name");
  const dimensions=value.kind==="round-column"?[value.radius,value.height]:[value.length,value.thickness,value.height];
  if (dimensions.some(number => !Number.isFinite(number) || number <= 0)) throw Error("wall.input");
  if (!plain(position, ["x", "y"]) || !Number.isFinite(position.x) || !Number.isFinite(position.y)) throw Error("wall.position");
}

function entityBuilder(start: bigint, baseSize: number) {
  const added: NonNullable<NonNullable<IfcDiff["entities"]>["added"]> = [];
  let next = start;
  const add = (name: string, fields: Record<string, IfcValue>): IfcValue => {
    if (next > lastId) throw Error("wall.id-overflow");
    const attrs = ifcAttributeDeclarations(name);
    if (!attrs) throw Error("wall.declaration");
    const args = attrs.map(attribute => {
      const value = fields[attribute.name];
      if (value !== undefined) return value;
      if (attribute.derived) return { kind: "derived" } as IfcValue;
      if (attribute.optional) return unset;
      throw Error("wall.required-attribute");
    });
    for (const key of Object.keys(fields)) if (!attrs.some(attribute => attribute.name === key)) throw Error("wall.unknown-attribute");
    const id = next++;
    added.push({ index: baseSize + added.length, entity: { id, name, args, complex: [] } });
    return ref(id);
  };
  return { add, added };
}

type AddEntity = ReturnType<typeof entityBuilder>["add"];

function positionedAxis(add: AddEntity, position: WallPosition): IfcValue {
  const point = add("IFCCARTESIANPOINT", { Coordinates: agg([ifcReal(position.x), ifcReal(position.y), ifcReal(0)]) });
  return add("IFCAXIS2PLACEMENT3D", { Location: point });
}

function positionedBeamAxis(add: AddEntity, value: RectangularDimensions, position: WallPosition): IfcValue {
  const start = position.x - value.length / 2, end = position.x + value.length / 2, centreZ = value.height / 2;
  const left = position.y - value.thickness / 2, right = position.y + value.thickness / 2;
  if (![start, end, centreZ, left, right].every(Number.isFinite) || !(start < position.x && end > position.x && left < position.y && right > position.y && centreZ > 0 && start + value.length > start)) throw Error("wall.input");
  const point = add("IFCCARTESIANPOINT", { Coordinates: agg([ifcReal(start), ifcReal(position.y), ifcReal(centreZ)]) });
  const axis = add("IFCDIRECTION", { DirectionRatios: agg([ifcReal(1), ifcReal(0), ifcReal(0)]) });
  const refDirection = add("IFCDIRECTION", { DirectionRatios: agg([ifcReal(0), ifcReal(1), ifcReal(0)]) });
  return add("IFCAXIS2PLACEMENT3D", { Location: point, Axis: axis, RefDirection: refDirection });
}
function verticalDirection(add: AddEntity): IfcValue {
  return add("IFCDIRECTION", { DirectionRatios: agg([ifcReal(0), ifcReal(0), ifcReal(1)]) });
}

function addWall(add: AddEntity, value: WallDimensions, guid: string, context: IfcValue, placement: IfcValue, direction: IfcValue, axis?: IfcValue): IfcValue {
  const point = add("IFCCARTESIANPOINT", { Coordinates: agg([ifcReal(0), ifcReal(0)]) });
  const profileAxis = add("IFCAXIS2PLACEMENT2D", { Location: point });
  const profile = value.kind === "round-column"
    ? add("IFCCIRCLEPROFILEDEF", { ProfileType: en("AREA"), Position: profileAxis, Radius: ifcReal(value.radius) })
    : add("IFCRECTANGLEPROFILEDEF", { ProfileType: en("AREA"), Position: profileAxis, XDim: ifcReal(value.kind === "beam" ? value.thickness : value.length), YDim: ifcReal(value.kind === "beam" ? value.height : value.thickness) });
  const solid = add("IFCEXTRUDEDAREASOLID", { SweptArea: profile, ...(axis && value.kind !== "round-column" ? { Position: axis } : {}), ExtrudedDirection: direction, Depth: ifcReal(value.kind === "beam" ? value.length : value.height) });
  const representation = add("IFCSHAPEREPRESENTATION", { ContextOfItems: context, RepresentationIdentifier: txt("Body"), RepresentationType: txt("SweptSolid"), Items: agg([solid]) });
  const shape = add("IFCPRODUCTDEFINITIONSHAPE", { Representations: agg([representation]) });
  const entity = value.kind === "slab" ? "IFCSLAB" : (value.kind === "column" || value.kind === "round-column") ? "IFCCOLUMN" : value.kind === "beam" ? "IFCBEAM" : "IFCWALL";
  return add(entity, { GlobalId: txt(guid), Name: txt(value.name), ObjectPlacement: placement, Representation: shape, PredefinedType: en("NOTDEFINED") });
}

/** 🏗️ Initialize a metre project and storey together with its first wall. */
export function createIfc4x3WallDiff(snapshot: IfcSnapshot, input: Ifc4x3WallAuthoring): IfcDiff {
  if (snapshot.entities.length || !isIfc4x3(snapshot)) throw Error("wall.empty-ifc4x3-required");
  const round = !!input && Object.getOwnPropertyDescriptor(input,"kind")?.value === "round-column";
  if (!plain(input, ["firstId", "name", ...(round ? ["radius"] : ["length","thickness"]), "height", "guids", ...(Object.hasOwn(input, "spatialNames") ? ["spatialNames"] : []),
      ...(Object.hasOwn(input, "position") ? ["position"] : []), ...(Object.hasOwn(input, "kind") ? ["kind"] : [])]) || typeof input.firstId !== "bigint" || input.firstId < 1n) throw Error("wall.input");
  if (Object.hasOwn(input, "position") && input.position === undefined) throw Error("wall.position");
  const position = input.position ?? origin;
  checkDimensions(input, position);
  if (Object.hasOwn(input, "spatialNames") && input.spatialNames === undefined) throw Error("wall.spatial-names");
  const spatial = input.spatialNames ?? defaults;
  if (!plain(spatial, ["project", "site", "building", "storey"]) || Object.values(spatial).some(value => !label(value))) throw Error("wall.spatial-names");
  if (!plain(input.guids, guidKeys)) throw Error("wall.guid");
  const ids = guidKeys.map(key => input.guids[key]);
  if (ids.some(id => typeof id !== "string" || !guidShape.test(id)) || new Set(ids).size !== guidKeys.length) throw Error("wall.guid");

  const { add, added } = entityBuilder(input.firstId, 0);
  const axis = positionedAxis(add, origin);
  const direction = verticalDirection(add);
  const context = add("IFCGEOMETRICREPRESENTATIONCONTEXT", { ContextType: txt("Model"), CoordinateSpaceDimension: { kind: "integer", value: 3n }, Precision: ifcReal(0.00001), WorldCoordinateSystem: axis });
  const unit = add("IFCSIUNIT", { UnitType: en("LENGTHUNIT"), Name: en("METRE") });
  const units = add("IFCUNITASSIGNMENT", { Units: agg([unit]) });
  const project = add("IFCPROJECT", { GlobalId: txt(input.guids.project), Name: txt(spatial.project), RepresentationContexts: agg([context]), UnitsInContext: units });
  const sitePlacement = add("IFCLOCALPLACEMENT", { RelativePlacement: axis });
  const buildingPlacement = add("IFCLOCALPLACEMENT", { PlacementRelTo: sitePlacement, RelativePlacement: axis });
  const storeyPlacement = add("IFCLOCALPLACEMENT", { PlacementRelTo: buildingPlacement, RelativePlacement: axis });
  const wallAxis = input.kind === "beam" ? positionedBeamAxis(add, input, position) : position.x === 0 && position.y === 0 ? axis : positionedAxis(add, position);
  const wallPlacement = add("IFCLOCALPLACEMENT", { PlacementRelTo: storeyPlacement, RelativePlacement: wallAxis });
  const site = add("IFCSITE", { GlobalId: txt(input.guids.site), Name: txt(spatial.site), ObjectPlacement: sitePlacement, CompositionType: en("ELEMENT") });
  const building = add("IFCBUILDING", { GlobalId: txt(input.guids.building), Name: txt(spatial.building), ObjectPlacement: buildingPlacement, CompositionType: en("ELEMENT") });
  const storey = add("IFCBUILDINGSTOREY", { GlobalId: txt(input.guids.storey), Name: txt(spatial.storey), ObjectPlacement: storeyPlacement, CompositionType: en("ELEMENT") });
  const wall = addWall(add, input, input.guids.wall, context, wallPlacement, direction, axis);
  add("IFCRELAGGREGATES", { GlobalId: txt(input.guids.projectSite), RelatingObject: project, RelatedObjects: agg([site]) });
  add("IFCRELAGGREGATES", { GlobalId: txt(input.guids.siteBuilding), RelatingObject: site, RelatedObjects: agg([building]) });
  add("IFCRELAGGREGATES", { GlobalId: txt(input.guids.buildingStorey), RelatingObject: building, RelatedObjects: agg([storey]) });
  add("IFCRELCONTAINEDINSPATIALSTRUCTURE", { GlobalId: txt(input.guids.containment), RelatedElements: agg([wall]), RelatingStructure: storey });
  return { entities: { added } };
}

function attributeIndex(entity: IfcEntity, name: string): number {
  return ifcAttributeDeclarations(entity.name)?.findIndex(attribute => attribute.name === name) ?? -1;
}

function attribute(entity: IfcEntity, name: string): IfcValue | undefined {
  return entity.args[attributeIndex(entity, name)];
}

function reference(value: IfcValue | undefined): bigint | undefined {
  return value?.kind === "reference" ? value.value : undefined;
}


type WallTarget = { placement: bigint; context: bigint; storey: bigint; name: string | undefined; containment?: IfcEntity; nextId: bigint; metresPerUnit: number };

function* wallTargets(snapshot: IfcSnapshot, newGuids?: ReadonlySet<string>): IfcIoSteps<WallTarget[]> {
  if (!isIfc4x3(snapshot) || !snapshot.entities.length) return [];
  const records = new Map<bigint, IfcEntity>();
  const aggregates: IfcEntity[] = [], containments: IfcEntity[] = [];
  let project: IfcEntity | undefined, maximum = 0n;
  const storeys: IfcEntity[] = [];
  for (const entity of snapshot.entities) {
    yield;
    if (entity.id > maximum) maximum = entity.id;
    if (newGuids && entity.args[0]?.kind === "string" && newGuids.has(entity.args[0].value) && ifcIsSubtype(entity.name, "IFCROOT")) throw Error("wall.duplicate-guid");
    if (entity.name === "IFCPROJECT") {
      if (project) return [];
      project = entity;
    }
    if (entity.name === "IFCBUILDINGSTOREY") {
      storeys.push(entity);
    }
    if (entity.name === "IFCRELAGGREGATES") aggregates.push(entity);
    if (entity.name === "IFCRELCONTAINEDINSPATIALSTRUCTURE") containments.push(entity);
    records.set(entity.id, entity);
  }
  if (!project || !storeys.length) return [];
  const linked = (value: IfcValue | undefined) => {
    const id = reference(value);
    return id === undefined ? undefined : records.get(id);
  };
  const contexts = attribute(project, "RepresentationContexts");
  if (contexts?.kind !== "aggregate") return [];
  let context: IfcEntity | undefined;
  for (const candidate of contexts.value) {
    yield;
    const entity = linked(candidate);
    if (entity?.name !== "IFCGEOMETRICREPRESENTATIONCONTEXT") continue;
    const type = attribute(entity, "ContextType"), dimension = attribute(entity, "CoordinateSpaceDimension");
    if (type?.kind !== "string" || type.value !== "Model" || dimension?.kind !== "integer" || dimension.value !== 3n) continue;
    if (context) return [];
    context = entity;
  }
  if (!context) return [];
  const graph = new Ifc4GeometryGraph(snapshot), unitWork = new LengthUnitWork(project.id, 0n);
  let result = unitWork.advance(graph, 0n, 1);
  while (result.status === "pending") { yield; result = unitWork.advance(graph, 0n, 1); }
  while (!unitWork.close(1)) yield;
  if (result.status !== "resolved") return [];
  const metresPerUnit = result.metresPerUnit;

  const parents = new Map<bigint, bigint | null>();
  for (const relation of aggregates) {
    yield;
    const parent = reference(attribute(relation, "RelatingObject"));
    const children = attribute(relation, "RelatedObjects");
    if (parent === undefined || children?.kind !== "aggregate") continue;
    for (const member of children.value) {
      yield;
      const child = linked(member);
      if (child && (child.name === "IFCBUILDINGSTOREY" || child.name === "IFCBUILDING" || child.name === "IFCSITE")) {
        parents.set(child.id, parents.has(child.id) ? null : parent);
      }
    }
  }
  const byStorey = new Map<bigint, IfcEntity[]>();
  for (const relation of containments) {
    yield;
    const id = reference(attribute(relation, "RelatingStructure"));
    if (id === undefined) continue;
    const rows = byStorey.get(id);
    if (rows) rows.push(relation); else byStorey.set(id, [relation]);
  }
  const placements = yield* IfcGeometryGraph.placementValiditySteps(snapshot, storeys.map(storey => attribute(storey, "ObjectPlacement")));
  const targets: WallTarget[] = [];
  for (const [ordinal, storey] of storeys.entries()) {
    yield;
    if (!placements[ordinal]) continue;
    const placement = linked(attribute(storey, "ObjectPlacement"));
    if (placement?.name !== "IFCLOCALPLACEMENT") continue;
    let parent = parents.get(storey.id);
    const visited = new Set<bigint>([storey.id]);
    while (parent != null && parent !== project.id) {
      yield;
      if (visited.has(parent)) { parent = null; break; }
      visited.add(parent);
      parent = parents.get(parent);
    }
    if (parent !== project.id) continue;
    const relations = byStorey.get(storey.id) ?? [];
    if (relations.length > 1) continue;
    const containment = relations[0];
    if (containment) {
      const members = attribute(containment, "RelatedElements");
      if (members?.kind !== "aggregate" || !members.value.length) continue;
      const seen = new Set<bigint>();
      let valid = true;
      for (const member of members.value) {
        yield;
        const id = reference(member), entity = id === undefined ? undefined : records.get(id);
        if (id === undefined || seen.has(id) || !entity || !ifcIsSubtype(entity.name, "IFCPRODUCT")) { valid = false; break; }
        seen.add(id);
      }
      if (!valid) continue;
    }
    if (maximum + (containment ? 11n : 12n) > lastId) continue;
    const nameValue = attribute(storey, "Name");
    targets.push({ placement: placement.id, context: context.id, storey: storey.id, name: nameValue?.kind === "string" ? nameValue.value : undefined, containment, nextId: maximum + 1n, metresPerUnit });
  }
  return targets;
}

/** 🗺️ List eligible storeys without inventing a default destination. */
export function* listIfc4x3PrismStoreysSteps(snapshot: IfcSnapshot): IfcIoSteps<readonly { id: bigint; name: string | undefined }[]> {
  return (yield* wallTargets(snapshot)).map(target => ({ id: target.storey, name: target.name }));
}

/** 🗺️ Find whether the document can receive authored prisms. */
export function* canAuthorIfc4x3WallSteps(snapshot: IfcSnapshot): IfcIoSteps<boolean> {
  if (snapshot.entities.length === 0) return isIfc4x3(snapshot);
  return (yield* wallTargets(snapshot)).length > 0;
}

/** ➕️ Append a wall and put it in its storey in the same revision. */
export function insertIfc4x3WallSteps(snapshot: IfcSnapshot, input: Ifc4x3WallInsertion): IfcIoSteps<IfcDiff> {
  if (input && ["beam","round-column"].includes(Object.getOwnPropertyDescriptor(input, "kind")?.value)) {
    try {
      const round = Object.getOwnPropertyDescriptor(input,"kind")?.value === "round-column";
      const keys = ["name", ...(round ? ["radius"] : ["length","thickness"]), "height", "position", "guid", "kind", ...(Object.hasOwn(input, "containmentGuid") ? ["containmentGuid"] : []), ...(Object.hasOwn(input, "storeyId") ? ["storeyId"] : [])];
      if (!plain(input, keys)) throw Error("wall.input");
      checkDimensions(input, input.position);
      return insertIfc4x3WallCapturedSteps(snapshot, { ...input, position: { ...input.position } });
    } catch (error) { return beamInputFailure(error); }
  }
  return insertIfc4x3WallCapturedSteps(snapshot, input);
}
function* beamInputFailure(error: unknown): IfcIoSteps<IfcDiff> { throw error; }
function* insertIfc4x3WallCapturedSteps(snapshot: IfcSnapshot, input: Ifc4x3WallInsertion): IfcIoSteps<IfcDiff> {
  const hasContainmentGuid = Object.hasOwn(input, "containmentGuid"), hasStoreyId = Object.hasOwn(input, "storeyId");
  const round = !!input && Object.getOwnPropertyDescriptor(input,"kind")?.value === "round-column";
  if (!plain(input, ["name", ...(round ? ["radius"] : ["length","thickness"]), "height", "position", "guid", ...(hasContainmentGuid ? ["containmentGuid"] : []), ...(hasStoreyId ? ["storeyId"] : []), ...(Object.hasOwn(input, "kind") ? ["kind"] : [])]) ||
      (hasStoreyId && (typeof input.storeyId !== "bigint" || input.storeyId < 1n)) ||
      typeof input.guid !== "string" || !guidShape.test(input.guid)) throw Error("wall.input");
  const containmentGuid = input.containmentGuid;
  if (hasContainmentGuid && (typeof containmentGuid !== "string" || !guidShape.test(containmentGuid) || containmentGuid === input.guid)) throw Error("wall.guid");
  checkDimensions(input, input.position);
  const targets = yield* wallTargets(snapshot, new Set(containmentGuid ? [input.guid, containmentGuid] : [input.guid]));
  const target = hasStoreyId ? targets.find(candidate => candidate.storey === input.storeyId) : targets.length === 1 ? targets[0] : undefined;
  if (!target) throw Error("wall.unsupported-storey");
  const sourceUnit = (value: number) => {
    const converted = value / target.metresPerUnit;
    if (!Number.isFinite(converted) || (value !== 0 && converted === 0)) throw Error("wall.unit-conversion");
    return converted;
  };
  const position = { x: sourceUnit(input.position.x), y: sourceUnit(input.position.y) };
  const wallInput = input.kind === "round-column"
    ? { ...input, radius: sourceUnit(input.radius), height: sourceUnit(input.height), position }
    : { ...input, length: sourceUnit(input.length), thickness: sourceUnit(input.thickness), height: sourceUnit(input.height), position };

  const { add, added } = entityBuilder(target.nextId, snapshot.entities.length);
  const axis = wallInput.kind === "beam" ? positionedBeamAxis(add, wallInput, wallInput.position) : positionedAxis(add, wallInput.position);
  const direction = verticalDirection(add);
  const placement = add("IFCLOCALPLACEMENT", { PlacementRelTo: ref(target.placement), RelativePlacement: axis });
  const wall = addWall(add, wallInput, wallInput.guid, ref(target.context), placement, direction);
  if (!target.containment) {
    if (!containmentGuid) throw Error("wall.guid");
    add("IFCRELCONTAINEDINSPATIALSTRUCTURE", { GlobalId: txt(containmentGuid), RelatedElements: agg([wall]), RelatingStructure: ref(target.storey) });
    return { entities: { added } };
  }

  const index = attributeIndex(target.containment, "RelatedElements");
  const elements = target.containment.args[index];
  if (elements?.kind !== "aggregate" || elements.value.length === 0) throw Error("wall.containment");
  const related: IfcValue[] = [];
  const existing = new Set<bigint>();
  for (const element of elements.value) {
    yield;
    if (element.kind !== "reference" || existing.has(element.value)) throw Error("wall.containment");
    existing.add(element.value);
    related.push(element);
  }
  related.push(wall);
  return { entities: { added, modified: [{ id: target.containment.id, diff: { args: { modified: [{ index, value: agg(related) }] } } }] } };
}

export interface Ifc4x3WallOpening {
  hostId: bigint;
  position: { x: number; y: number; z: number };
  length: number;
  thickness: number;
  height: number;
  openingGuid: string;
  relationGuid: string;
}

export interface Ifc4x3WallOpeningEdit { hostId: bigint; openingId: bigint; position: {x:number;y:number;z:number}; length:number; thickness:number; height:number; }
type OpeningSelected = {point: IfcEntity; profile: IfcEntity; solid: IfcEntity; axis: IfcEntity; body: IfcEntity; placement: IfcEntity; shape: IfcEntity; opening: IfcEntity; x:number; y:number; z:number; length:number; thickness:number; height:number};
type OpeningAdmissionResult = {selected: OpeningSelected | undefined; target:{context:bigint;metresPerUnit:number;nextId:bigint}; placement:IfcEntity; x:number;y:number;z:number;length:number;thickness:number;height:number;hostId:bigint;relationId:bigint | undefined; fillingContainment?: IfcEntity; filling?: { id:bigint; relationId:bigint; kind:"door"|"window" }; fillingPanel?: {profile:IfcEntity;depth:number}};
type OpeningInspection = {hostId:bigint; relationId:bigint; position:{x:number;y:number;z:number};length:number;thickness:number;height:number};
type OpeningAdmissionInput = {hostId?:bigint; openingId?:bigint; position?:{x:number;y:number;z:number}; length?:number; thickness?:number; height?:number};
function* admitWallOpeningSteps(snapshot: IfcSnapshot, command: OpeningAdmissionInput, mode: "insert" | "edit" | "inspect" | "inspect-filling", guid?: {openingGuid:string;relationGuid:string}): IfcIoSteps<OpeningAdmissionResult> {
  if (!isIfc4x3(snapshot)) throw Error("opening.unsupported-host");
  const records = new Map<bigint, IfcEntity>(), allContainments: IfcEntity[] = [], voidRelations: IfcEntity[] = [], fillRelations: IfcEntity[] = [], voidUses = new Map<bigint, number>();
  let project: IfcEntity | undefined, maximum = 0n;
  for (const row of snapshot.entities) {
    yield;
    if (records.has(row.id)) throw Error("opening.unsupported-host");
    records.set(row.id, row); if (row.id > maximum) maximum = row.id;
    if (row.name === "IFCPROJECT") { if (project) throw Error("opening.unsupported-host"); project = row; }
    if (guid && row.args[0]?.kind === "string" && (row.args[0].value === guid.openingGuid || row.args[0].value === guid.relationGuid) && ifcIsSubtype(row.name, "IFCROOT")) throw Error("opening.duplicate-guid");
    if (row.name === "IFCRELCONTAINEDINSPATIALSTRUCTURE") allContainments.push(row);
    if (row.name === "IFCRELFILLSELEMENT" && mode === "inspect-filling") fillRelations.push(row);
    if (row.name === "IFCRELVOIDSELEMENT") { voidRelations.push(row); const id=reference(attribute(row,"RelatedOpeningElement")); if (id !== undefined) voidUses.set(id,(voidUses.get(id) ?? 0)+1); }
  }
  const selectedRelations: IfcEntity[] = [];
  for (const row of voidRelations) { yield; if (command.openingId !== undefined && reference(attribute(row,"RelatedOpeningElement")) === command.openingId) selectedRelations.push(row); }
  if (mode !== "insert" && selectedRelations.length !== 1) throw Error("opening.unsupported-host");
  const foundHost = selectedRelations[0] && reference(attribute(selectedRelations[0],"RelatingBuildingElement"));
  const hostId = command.hostId ?? foundHost;
  if (hostId === undefined || (foundHost !== undefined && hostId !== foundHost)) throw Error("opening.unsupported-host");
  const containments: IfcEntity[] = [];
  for (const row of allContainments) { yield; const members=attribute(row,"RelatedElements"); if (guid && mode === "inspect" && members?.kind !== "aggregate") throw Error("door.containment"); if (members?.kind === "aggregate") { let found=false; for (const member of members.value) { yield; if (reference(member) === hostId) found=true; } if (found) containments.push(row); } }
  let hostVoidCount=0; for (const row of voidRelations) { yield; if (reference(attribute(row,"RelatingBuildingElement")) === hostId) hostVoidCount++; }
  if (hostVoidCount > 255 || (mode === "insert" && hostVoidCount === 255)) throw Error("opening.limit");
  if (!project || (mode === "insert" && maximum + 12n > lastId) || containments.length > 1) throw Error("opening.unsupported-host");
  for (const relation of containments) {
    const members = attribute(relation, "RelatedElements"), structure = records.get(reference(attribute(relation, "RelatingStructure")) ?? 0n);
    if (members?.kind !== "aggregate" || !members.value.length || !structure || !ifcIsSubtype(structure.name, "IFCSPATIALELEMENT")) throw Error("opening.unsupported-host");
    if (guid && mode === "inspect" && (relation.complex?.length || relation.args.length !== ifcAttributeDeclarations(relation.name)?.length || structure.name !== "IFCBUILDINGSTOREY" || structure.complex?.length)) throw Error("door.containment");
    const seen = new Set<bigint>();
    for (const member of members.value) {
      yield;
      const id = reference(member), row = id === undefined ? undefined : records.get(id);
      if (id === undefined || seen.has(id) || !row || !ifcIsSubtype(row.name, "IFCPRODUCT") || (guid && mode === "inspect" && row.complex?.length)) throw Error("opening.unsupported-host");
      seen.add(id);
    }
  }
  const contexts = attribute(project, "RepresentationContexts");
  if (contexts?.kind !== "aggregate") throw Error("opening.unsupported-host");
  const modelContexts: IfcEntity[] = [];
  for (const value of contexts.value) {
    yield;
    const row = records.get(reference(value) ?? 0n);
    if (!row || row.name !== "IFCGEOMETRICREPRESENTATIONCONTEXT") continue;
    const type = attribute(row, "ContextType"), dimension = attribute(row, "CoordinateSpaceDimension");
    if (type?.kind === "string" && type.value === "Model" && dimension?.kind === "integer" && dimension.value === 3n) modelContexts.push(row);
  }
  if (modelContexts.length !== 1) throw Error("opening.unsupported-host");
  const unitGraph = new Ifc4GeometryGraph(snapshot), unitWork = new LengthUnitWork(project.id, 0n);
  let unit = unitWork.advance(unitGraph, 0n, 1);
  while (unit.status === "pending") { yield; unit = unitWork.advance(unitGraph, 0n, 1); }
  while (!unitWork.close(1)) yield;
  if (unit.status !== "resolved") throw Error("opening.unsupported-host");
  const target = {context: modelContexts[0]!.id, metresPerUnit: unit.metresPerUnit, nextId: maximum + 1n};
  const host = records.get(hostId);
  const entity = (value: IfcValue | undefined, name: string) => {
    const id = reference(value), row = id === undefined ? undefined : records.get(id);
    return row?.name === name && !row.complex?.length && row.args.length === ifcAttributeDeclarations(name)?.length ? row : undefined;
  };
  if (!host || host.name !== "IFCWALL" || host.complex?.length || host.args.length !== ifcAttributeDeclarations("IFCWALL")?.length) throw Error("opening.unsupported-host");
  const placement = entity(attribute(host, "ObjectPlacement"), "IFCLOCALPLACEMENT");
  if (!placement || !(yield* IfcGeometryGraph.placementValiditySteps(snapshot, [ref(placement.id)]))[0]) throw Error("opening.unsupported-host");
  const shape = entity(attribute(host, "Representation"), "IFCPRODUCTDEFINITIONSHAPE");
  const representations = shape && attribute(shape, "Representations");
  if (representations?.kind !== "aggregate" || representations.value.length !== 1) throw Error("opening.unsupported-host");
  const body = entity(representations.value[0], "IFCSHAPEREPRESENTATION"), items = body && attribute(body, "Items");
  const identifier = body && attribute(body, "RepresentationIdentifier"), representationType = body && attribute(body, "RepresentationType");
  if (!body || reference(attribute(body, "ContextOfItems")) !== target.context ||
      identifier?.kind !== "string" || identifier.value !== "Body" ||
      representationType?.kind !== "string" || representationType.value !== "SweptSolid" ||
      items?.kind !== "aggregate" || items.value.length !== 1) throw Error("opening.unsupported-host");
  const solid = entity(items.value[0], "IFCEXTRUDEDAREASOLID");
  const profile = solid && entity(attribute(solid, "SweptArea"), "IFCRECTANGLEPROFILEDEF");
  const vector = (value: IfcValue | undefined, name: string, field: string, values: number[]) => {
    const row = entity(value, name), parts = row && attribute(row, field);
    if (parts?.kind !== "aggregate" || parts.value.length !== values.length) return false;
    try { return parts.value.every((part, index) => ifcNumber(part) === values[index]); } catch { return false; }
  };
  const identity = (value: IfcValue | undefined, dimension: 2 | 3) => {
    if (value?.kind === "unset") return true;
    const axis = entity(value, dimension === 3 ? "IFCAXIS2PLACEMENT3D" : "IFCAXIS2PLACEMENT2D");
    if (!axis || !vector(attribute(axis, "Location"), "IFCCARTESIANPOINT", "Coordinates", dimension === 3 ? [0,0,0] : [0,0])) return false;
    const referenceDirection = attribute(axis, "RefDirection");
    if (dimension === 3) {
      const direction = attribute(axis, "Axis");
      if ((direction?.kind === "unset") !== (referenceDirection?.kind === "unset")) return false;
      if (direction?.kind !== "unset" && !vector(direction, "IFCDIRECTION", "DirectionRatios", [0,0,1])) return false;
    }
    return referenceDirection?.kind === "unset" || vector(referenceDirection, "IFCDIRECTION", "DirectionRatios", dimension === 3 ? [1,0,0] : [1,0]);
  };
  const profileType = profile && attribute(profile, "ProfileType");
  if (!solid || !profile || profileType?.kind !== "enum" || profileType.value !== "AREA" ||
      !identity(attribute(profile, "Position"), 2) || !identity(attribute(solid, "Position"), 3) ||
      !vector(attribute(solid, "ExtrudedDirection"), "IFCDIRECTION", "DirectionRatios", [0,0,1])) throw Error("opening.unsupported-host");
  let hostLength: number, hostThickness: number, hostHeight: number;
  try { hostLength = ifcNumber(attribute(profile, "XDim")); hostThickness = ifcNumber(attribute(profile, "YDim")); hostHeight = ifcNumber(attribute(solid, "Depth")); }
  catch { throw Error("opening.unsupported-host"); }
  if ([hostLength, hostThickness, hostHeight].some(value => !Number.isFinite(value) || value <= 0)) throw Error("opening.unsupported-host");
  const scale = (value: number) => {
    const result = value / target.metresPerUnit;
    if (!Number.isFinite(result) || (value !== 0 && result === 0)) throw Error("opening.unit-conversion");
    return result;
  };
  let selected: OpeningSelected | undefined;
  const existingOpenings = new Set<bigint>();
  const boxes: {x:number;z:number;length:number;height:number}[] = [];
  for (const relation of voidRelations) {
    yield;
    if (reference(attribute(relation, "RelatingBuildingElement")) !== hostId) continue;
    if (entity(ref(relation.id), "IFCRELVOIDSELEMENT") !== relation) throw Error("opening.unsupported-host");
    const openingId = reference(attribute(relation, "RelatedOpeningElement"));
    if (openingId === undefined || existingOpenings.has(openingId) || voidUses.get(openingId) !== 1) throw Error("opening.unsupported-host");
    existingOpenings.add(openingId);
    const opening = entity(ref(openingId), "IFCOPENINGELEMENT"), openingType = opening && attribute(opening, "PredefinedType");
    if (!opening || openingType?.kind !== "enum" || openingType.value !== "OPENING") throw Error("opening.unsupported-host");
    const existingPlacement = entity(attribute(opening, "ObjectPlacement"), "IFCLOCALPLACEMENT");
    if (!existingPlacement || reference(attribute(existingPlacement, "PlacementRelTo")) !== placement.id) throw Error("opening.unsupported-host");
    const existingAxis = entity(attribute(existingPlacement, "RelativePlacement"), "IFCAXIS2PLACEMENT3D");
    const dir = existingAxis && attribute(existingAxis, "Axis"), refDir = existingAxis && attribute(existingAxis, "RefDirection");
    if (!existingAxis || (dir?.kind === "unset") !== (refDir?.kind === "unset") ||
        (dir?.kind !== "unset" && !vector(dir, "IFCDIRECTION", "DirectionRatios", [0,0,1])) ||
        (refDir?.kind !== "unset" && !vector(refDir, "IFCDIRECTION", "DirectionRatios", [1,0,0]))) throw Error("opening.unsupported-host");
    const origin = entity(attribute(existingAxis, "Location"), "IFCCARTESIANPOINT"), coordinates = origin && attribute(origin, "Coordinates");
    if (coordinates?.kind !== "aggregate" || coordinates.value.length !== 3) throw Error("opening.unsupported-host");
    let ox: number, oy: number, oz: number;
    try { [ox, oy, oz] = coordinates.value.map(value => ifcNumber(value)) as [number, number, number]; } catch { throw Error("opening.unsupported-host"); }
    const existingShape = entity(attribute(opening, "Representation"), "IFCPRODUCTDEFINITIONSHAPE");
    const reps = existingShape && attribute(existingShape, "Representations");
    if (reps?.kind !== "aggregate" || reps.value.length !== 1) throw Error("opening.unsupported-host");
    const existingBody = entity(reps.value[0], "IFCSHAPEREPRESENTATION"), existingItems = existingBody && attribute(existingBody, "Items");
    const existingIdentifier = existingBody && attribute(existingBody, "RepresentationIdentifier"), existingType = existingBody && attribute(existingBody, "RepresentationType");
    if (!existingBody || reference(attribute(existingBody, "ContextOfItems")) !== target.context ||
        existingIdentifier?.kind !== "string" || existingIdentifier.value !== "Body" || existingType?.kind !== "string" || existingType.value !== "SweptSolid" ||
        existingItems?.kind !== "aggregate" || existingItems.value.length !== 1) throw Error("opening.unsupported-host");
    const existingSolid = entity(existingItems.value[0], "IFCEXTRUDEDAREASOLID"), existingProfile = existingSolid && entity(attribute(existingSolid, "SweptArea"), "IFCRECTANGLEPROFILEDEF");
    const existingProfileType = existingProfile && attribute(existingProfile, "ProfileType");
    if (!existingSolid || !existingProfile || existingProfileType?.kind !== "enum" || existingProfileType.value !== "AREA" ||
        !identity(attribute(existingProfile, "Position"), 2) || !identity(attribute(existingSolid, "Position"), 3) ||
        !vector(attribute(existingSolid, "ExtrudedDirection"), "IFCDIRECTION", "DirectionRatios", [0,0,1])) throw Error("opening.unsupported-host");
    let ol: number, ot: number, oh: number;
    try { ol = ifcNumber(attribute(existingProfile, "XDim")); ot = ifcNumber(attribute(existingProfile, "YDim")); oh = ifcNumber(attribute(existingSolid, "Depth")); }
    catch { throw Error("opening.unsupported-host"); }
    if ([ox,oy,oz,ol,ot,oh].some(value => !Number.isFinite(value)) || ol <= 0 || ot <= 0 || oh <= 0 ||
        !(ox-ol/2 > -hostLength/2 && ox+ol/2 < hostLength/2 && oz >= 0 && oz+oh < hostHeight &&
          oy-ot/2 < -hostThickness/2 && oy+ot/2 > hostThickness/2)) throw Error("opening.unsupported-host");
    if (openingId === command.openingId) {
      if (!origin) throw Error("opening.unsupported-host");
      if (!existingShape) throw Error("opening.unsupported-host");
      selected = {point: origin, profile: existingProfile, solid: existingSolid, axis: existingAxis, body: existingBody, placement: existingPlacement, shape: existingShape, opening, x:ox, y:oy, z:oz, length:ol, thickness:ot, height:oh};
      continue;
    }
    for (const box of boxes) {
      yield;
      const margin = 16 * Number.EPSILON * Math.max(1, Math.abs(box.x), Math.abs(ox), box.length, ol, Math.abs(box.z), Math.abs(oz), box.height, oh);
      if (!(box.x+box.length/2+margin < ox-ol/2 || ox+ol/2+margin < box.x-box.length/2 ||
            box.z+box.height+margin < oz || oz+oh+margin < box.z)) throw Error("opening.overlap");
    }
    boxes.push({x: ox, z: oz, length: ol, height: oh});
  }

  if (mode !== "insert" && !selected) throw Error("opening.unsupported-host");
  if (mode === "inspect" && selected) for (const value of [selected.x,selected.y,selected.z,selected.length,selected.thickness,selected.height]) { const metres=value * target.metresPerUnit; if (!Number.isFinite(metres) || (value !== 0 && metres === 0)) throw Error("opening.unit-conversion"); }
  const requested = mode === "inspect" || mode === "inspect-filling" ? {position: mode === "inspect-filling" && command.position ? command.position : {x:selected!.x * target.metresPerUnit, y:selected!.y * target.metresPerUnit, z:selected!.z * target.metresPerUnit}, length:selected!.length * target.metresPerUnit, thickness:selected!.thickness * target.metresPerUnit, height:selected!.height * target.metresPerUnit} : command;
  if (!requested.position || [requested.position.x, requested.position.y, requested.position.z, requested.length, requested.thickness, requested.height].some(value => typeof value !== "number" || !Number.isFinite(value)) || requested.length! <= 0 || requested.thickness! <= 0 || requested.height! <= 0) throw Error("opening.input");
  const x = scale(requested.position!.x), y = scale(requested.position!.y), z = scale(requested.position!.z);
  const length = scale(requested.length!), thickness = scale(requested.thickness!), height = scale(requested.height!);
  if (!(x-length/2 > -hostLength/2 && x+length/2 < hostLength/2 && z >= 0 && z+height < hostHeight && y-thickness/2 < -hostThickness/2 && y+thickness/2 > hostThickness/2)) throw Error("opening.outside-host");
  for (const box of boxes) { yield; const margin = 16 * Number.EPSILON * Math.max(1, Math.abs(box.x), Math.abs(x), box.length, length, Math.abs(box.z), Math.abs(z), box.height, height); if (!(box.x+box.length/2+margin < x-length/2 || x+length/2+margin < box.x-box.length/2 || box.z+box.height+margin < z || z+height+margin < box.z)) throw Error("opening.overlap"); }
  let filling: OpeningAdmissionResult["filling"];
  let fillingPanel: OpeningAdmissionResult["fillingPanel"];
  let fillingSolidId: bigint | undefined;
  if (selected) {
  const selectedIds = new Map([[selected.point.id, selected.axis.id], [selected.axis.id, selected.placement.id], [selected.placement.id, selected.opening.id], [selected.profile.id, selected.solid.id], [selected.solid.id, selected.body.id], [selected.body.id, selected.shape.id], [selected.shape.id, selected.opening.id]]);
  const openingRelation = selectedRelations[0]!;
  const expected = new Map([...selectedIds, [command.openingId!, openingRelation.id]]);
  const additional = new Map<bigint,bigint>();
  if (mode === "inspect-filling") {
    const matches: IfcEntity[] = [];
    for (const row of fillRelations) { yield; if (reference(attribute(row,"RelatingOpeningElement")) === command.openingId) matches.push(row); }
    if (matches.length > 1) throw Error("opening.filling");
    if (matches.length === 1) {
      const relation = entity(ref(matches[0]!.id), "IFCRELFILLSELEMENT"), fillingId = relation && reference(attribute(relation,"RelatedBuildingElement")), product = fillingId === undefined ? undefined : records.get(fillingId);
      if (!relation || !product || !["IFCDOOR","IFCWINDOW"].includes(product.name) || product.complex?.length || product.args.length !== ifcAttributeDeclarations(product.name)?.length) throw Error("opening.filling");
      for (const other of fillRelations) { yield; if (other.id !== relation.id && reference(attribute(other,"RelatedBuildingElement")) === product.id) throw Error("opening.filling"); }
      const local = entity(attribute(product,"ObjectPlacement"),"IFCLOCALPLACEMENT"), localAxis = local && entity(attribute(local,"RelativePlacement"),"IFCAXIS2PLACEMENT3D"), localPoint = localAxis && entity(attribute(localAxis,"Location"),"IFCCARTESIANPOINT");
      if (!local || !localAxis || !localPoint || reference(attribute(local,"PlacementRelTo")) !== selected.placement.id || !identity(ref(localAxis.id),3)) throw Error("opening.filling");
      const productShape = entity(attribute(product,"Representation"),"IFCPRODUCTDEFINITIONSHAPE"), productReps = productShape && attribute(productShape,"Representations"), productBody = productReps?.kind === "aggregate" && productReps.value.length === 1 ? entity(productReps.value[0],"IFCSHAPEREPRESENTATION") : undefined;
      const productItems = productBody && attribute(productBody,"Items"), productSolid = productItems?.kind === "aggregate" && productItems.value.length === 1 ? entity(productItems.value[0],"IFCEXTRUDEDAREASOLID") : undefined, productProfile = productSolid && entity(attribute(productSolid,"SweptArea"),"IFCRECTANGLEPROFILEDEF");
      const bodyIdentifier = productBody && attribute(productBody,"RepresentationIdentifier"), bodyType = productBody && attribute(productBody,"RepresentationType"), profileType = productProfile && attribute(productProfile,"ProfileType");
      if (!productShape || !productBody || !productSolid || !productProfile || reference(attribute(productBody,"ContextOfItems")) !== target.context || bodyIdentifier?.kind !== "string" || bodyIdentifier.value !== "Body" || bodyType?.kind !== "string" || bodyType.value !== "SweptSolid" || profileType?.kind !== "enum" || profileType.value !== "AREA" || !identity(attribute(productProfile,"Position"),2) || !identity(attribute(productSolid,"Position"),3) || !vector(attribute(productSolid,"ExtrudedDirection"),"IFCDIRECTION","DirectionRatios",[0,0,1])) throw Error("opening.filling");
      fillingSolidId = productSolid.id;
      let width:number, depth:number, height:number, overallWidth:number, overallHeight:number;
      try { width=ifcNumber(attribute(productProfile,"XDim")); depth=ifcNumber(attribute(productProfile,"YDim")); height=ifcNumber(attribute(productSolid,"Depth")); overallWidth=ifcNumber(attribute(product,"OverallWidth")); overallHeight=ifcNumber(attribute(product,"OverallHeight")); } catch { throw Error("opening.filling"); }
      if (![width,depth,height,overallWidth,overallHeight].every(Number.isFinite) || width !== selected.length || height !== selected.height || overallWidth !== width || overallHeight !== height || depth <= 0 || depth > selected.thickness) throw Error("opening.filling");
      fillingPanel = {profile:productProfile,depth};
      const contained = containments[0] && attribute(containments[0],"RelatedElements"), storey = containments[0] && records.get(reference(attribute(containments[0],"RelatingStructure")) ?? 0n);
      if (containments.length !== 1 || storey?.name !== "IFCBUILDINGSTOREY" || contained?.kind !== "aggregate") throw Error("opening.filling");
      let memberFound = false; for (const item of contained.value) { yield; if (reference(item) === product.id) memberFound = true; }
      if (!memberFound) throw Error("opening.filling");
      additional.set(command.openingId!,relation.id); additional.set(selected.placement.id,local.id);
      const reserve = (id:bigint,owner:bigint) => { if (expected.has(id)) throw Error("opening.shared"); expected.set(id,owner); };
      reserve(product.id,relation.id); additional.set(product.id,containments[0]!.id);
      reserve(local.id,product.id); reserve(localAxis.id,local.id); reserve(localPoint.id,localAxis.id);
      for (const name of ["Axis","RefDirection"]) { const value=attribute(localAxis,name); if (value?.kind === "reference") reserve(value.value,localAxis.id); }
      reserve(productShape.id,product.id); reserve(productBody.id,productShape.id); reserve(productSolid.id,productBody.id); reserve(productProfile.id,productSolid.id);
      const direction = entity(attribute(productSolid,"ExtrudedDirection"),"IFCDIRECTION"); if (!direction) throw Error("opening.filling"); reserve(direction.id,productSolid.id);
      const profilePosition = attribute(productProfile,"Position"), profileAxis = profilePosition?.kind === "unset" ? undefined : entity(profilePosition,"IFCAXIS2PLACEMENT2D"), profilePoint = profileAxis && entity(attribute(profileAxis,"Location"),"IFCCARTESIANPOINT");
      if (profilePosition?.kind !== "unset" && (!profileAxis || !profilePoint)) throw Error("opening.filling");
      if (profileAxis && profilePoint) { reserve(profileAxis.id,productProfile.id); reserve(profilePoint.id,profileAxis.id); const refDirection=attribute(profileAxis,"RefDirection"); if(refDirection?.kind === "reference") reserve(refDirection.value,profileAxis.id); }
      const solidPosition = attribute(productSolid,"Position"), solidAxis = solidPosition?.kind === "unset" ? undefined : entity(solidPosition,"IFCAXIS2PLACEMENT3D"), solidPoint = solidAxis && entity(attribute(solidAxis,"Location"),"IFCCARTESIANPOINT");
      if (solidPosition?.kind !== "unset" && (!solidAxis || !solidPoint)) throw Error("opening.filling");
      if (solidAxis && solidPoint) { reserve(solidAxis.id,productSolid.id); reserve(solidPoint.id,solidAxis.id); for (const name of ["Axis","RefDirection"]) { const value=attribute(solidAxis,name); if(value?.kind === "reference") reserve(value.value,solidAxis.id); } }
      filling = { id:product.id, relationId:relation.id, kind:product.name === "IFCDOOR" ? "door" : "window" };
    }
  }
  const counts = new Map<bigint, number>();
  function* values(object: Record<string, unknown>): Generator<unknown> { for (const key in object) if (Object.hasOwn(object,key)) yield object[key]; }
  function* inspectReferences(value: unknown, owner: bigint | undefined): IfcIoSteps<void> {
    const stack: Iterator<unknown>[] = [[value].values()];
    while (stack.length) {
      yield;
      const frame = stack[stack.length-1]!, next = frame.next();
      if (next.done) { stack.pop(); continue; }
      const item = next.value;
      if (!item || typeof item !== "object") continue;
      if (Array.isArray(item)) { stack.push(item.values()); continue; }
      const object = item as Record<string, unknown>;
      if (object.kind === "reference" && typeof object.value === "bigint" && expected.has(object.value)) {
        if (expected.get(object.value) !== owner && additional.get(object.value) !== owner) {
          const row = owner === undefined ? undefined : records.get(owner);
          if (!filling || object.value !== fillingSolidId) throw Error("opening.shared");
          if (row?.name !== "IFCSTYLEDITEM" || reference(attribute(row,"Item")) !== object.value) throw Error("opening.shared");
          const styled = entity(ref(row.id),"IFCSTYLEDITEM"), styles = styled && attribute(styled,"Styles"), surface = styles?.kind === "aggregate" && styles.value.length === 1 ? entity(styles.value[0],"IFCSURFACESTYLE") : undefined, side = surface && attribute(surface,"Side"), layers = surface && attribute(surface,"Styles"), shading = layers?.kind === "aggregate" && layers.value.length === 1 ? entity(layers.value[0],"IFCSURFACESTYLESHADING") : undefined, colour = shading && entity(attribute(shading,"SurfaceColour"),"IFCCOLOURRGB");
          if (!styled || !surface || side?.kind !== "enum" || side.value !== "BOTH" || !shading || !colour) throw Error("opening.filling");
          try { const alpha = attribute(shading,"Transparency"), numbers = [ifcNumber(attribute(colour,"Red")),ifcNumber(attribute(colour,"Green")),ifcNumber(attribute(colour,"Blue")),alpha?.kind === "unset" ? 0 : ifcNumber(alpha)]; if (numbers.some(value => !Number.isFinite(value) || value < 0 || value > 1)) throw Error(); } catch { throw Error("opening.filling"); }
        }
        counts.set(object.value, (counts.get(object.value) ?? 0) + 1);
      }
      stack.push(values(object));
    }
  }
  yield* inspectReferences(snapshot.header, undefined);
  for (const row of snapshot.entities) { yield; yield* inspectReferences(row.args,row.id); yield* inspectReferences(row.complex,row.id); }
  for (const [id] of expected) { yield; const count = counts.get(id) ?? 0, required = additional.has(id) ? 2 : 1; if (count < required || count > required + (filling && id === fillingSolidId ? 1 : 0)) throw Error("opening.shared"); }
  }
  return {selected, target, placement, x,y,z,length,thickness,height,hostId,relationId:selectedRelations[0]?.id,...(guid && mode === "inspect" && containments[0] ? { fillingContainment: containments[0] } : {}),...(filling ? {filling} : {}),...(fillingPanel ? {fillingPanel} : {})};
}

/** 🪟️ Append one directly hosted rectangular through-opening as an atomic sparse diff. */
export function* insertIfc4x3WallOpeningSteps(snapshot: IfcSnapshot, input: Ifc4x3WallOpening): IfcIoSteps<IfcDiff> {
  if (!plain(input, ["hostId", "position", "length", "thickness", "height", "openingGuid", "relationGuid"]) ||
      typeof input.hostId !== "bigint" || input.hostId < 1n ||
      !plain(input.position, ["x", "y", "z"]) ||
      [input.position.x, input.position.y, input.position.z].some(value => !Number.isFinite(value)) ||
      [input.length, input.thickness, input.height].some(value => !Number.isFinite(value) || value <= 0) ||
      typeof input.openingGuid !== "string" || !guidShape.test(input.openingGuid) ||
      typeof input.relationGuid !== "string" || !guidShape.test(input.relationGuid) || input.openingGuid === input.relationGuid) throw Error("opening.input");
  const command = {...input, position:{...input.position}};
  const {target,placement,x,y,z,length,thickness,height} = yield* admitWallOpeningSteps(snapshot,command,"insert",input);
  const {add, added} = entityBuilder(target.nextId, snapshot.entities.length);
  const point = add("IFCCARTESIANPOINT", {Coordinates: agg([ifcReal(x), ifcReal(y), ifcReal(z)])});
  const axis = add("IFCAXIS2PLACEMENT3D", {Location: point});
  const openingPlacement = add("IFCLOCALPLACEMENT", {PlacementRelTo: ref(placement.id), RelativePlacement: axis});
  const point2 = add("IFCCARTESIANPOINT", {Coordinates: agg([ifcReal(0), ifcReal(0)])});
  const axis2 = add("IFCAXIS2PLACEMENT2D", {Location: point2});
  const openingProfile = add("IFCRECTANGLEPROFILEDEF", {ProfileType: en("AREA"), Position: axis2, XDim: ifcReal(length), YDim: ifcReal(thickness)});
  const direction = verticalDirection(add);
  const openingSolid = add("IFCEXTRUDEDAREASOLID", {SweptArea: openingProfile, ExtrudedDirection: direction, Depth: ifcReal(height)});
  const openingBody = add("IFCSHAPEREPRESENTATION", {ContextOfItems: ref(target.context), RepresentationIdentifier: txt("Body"), RepresentationType: txt("SweptSolid"), Items: agg([openingSolid])});
  const openingShape = add("IFCPRODUCTDEFINITIONSHAPE", {Representations: agg([openingBody])});
  const opening = add("IFCOPENINGELEMENT", {GlobalId: txt(input.openingGuid), ObjectPlacement: openingPlacement, Representation: openingShape, PredefinedType: en("OPENING")});
  add("IFCRELVOIDSELEMENT", {GlobalId: txt(input.relationGuid), RelatingBuildingElement: ref(input.hostId), RelatedOpeningElement: opening});
  return {entities: {added}};
}

/** 🪟️ Append one directly hosted rectangular through-opening as an atomic sparse diff. */
export function* editIfc4x3WallOpeningSteps(snapshot: IfcSnapshot, input: Ifc4x3WallOpeningEdit): IfcIoSteps<IfcDiff> {
  if (!plain(input, ["hostId", "openingId", "position", "length", "thickness", "height"]) ||
      typeof input.hostId !== "bigint" || input.hostId < 1n || typeof input.openingId !== "bigint" || input.openingId < 1n ||
      !plain(input.position, ["x", "y", "z"]) ||
      [input.position.x, input.position.y, input.position.z].some(value => !Number.isFinite(value)) ||
      [input.length, input.thickness, input.height].some(value => !Number.isFinite(value) || value <= 0)) throw Error("opening.input");
  const command = {...input, position:{...input.position}};
  const {selected: found,x,y,z,length,thickness,height} = yield* admitWallOpeningSteps(snapshot,command,"edit");
  if (!found) throw Error("opening.unsupported-host");
  const selected = found;
  const equal = (left: IfcValue | undefined, right: IfcValue): boolean => {
    if (left?.kind === "aggregate" && right.kind === "aggregate") return left.value.length === right.value.length && left.value.every((value, index) => equal(value, right.value[index]!));
    try { return ifcNumber(left) === ifcNumber(right); } catch { return false; }
  };
  const modified = [[selected.point, {Coordinates: agg([ifcReal(x),ifcReal(y),ifcReal(z)])}], [selected.profile, {XDim: ifcReal(length), YDim: ifcReal(thickness)}], [selected.solid, {Depth: ifcReal(height)}]] as [IfcEntity, Record<string, IfcValue>][];
  const changes = modified.flatMap(([row, fields]) => {
    const args = Object.entries(fields).filter(([name,value]) => !equal(attribute(row,name),value)).map(([name,value]) => ({index: ifcAttributeDeclarations(row.name)!.findIndex(entry => entry.name === name),value}));
    return args.length ? [{id:row.id,diff:{args:{modified:args}}}] : [];
  });
  return {entities: {modified: changes}};
}

/** 🔎 Inspect an exclusively editable wall opening in metres. */
export function* inspectIfc4x3WallOpeningSteps(snapshot: IfcSnapshot, input: {hostId?: bigint; openingId: bigint}): IfcIoSteps<OpeningInspection | undefined> {
  try {
    if (!plain(input, input.hostId === undefined ? ["openingId"] : ["hostId","openingId"]) || typeof input.openingId !== "bigint" || input.openingId < 1n || (input.hostId !== undefined && (typeof input.hostId !== "bigint" || input.hostId < 1n))) return;
    const result = yield* admitWallOpeningSteps(snapshot,input,"inspect");
    const {hostId,relationId,target,x,y,z,length,thickness,height} = result;
    if (relationId === undefined) return;
    return {hostId,relationId,position:{x:x*target.metresPerUnit,y:y*target.metresPerUnit,z:z*target.metresPerUnit},length:length*target.metresPerUnit,thickness:thickness*target.metresPerUnit,height:height*target.metresPerUnit};
  } catch { return; }
}

/** 🔎 Inspect an unfilled opening or a compatible exclusively owned filling. */
export function* inspectIfc4x3MovableOpeningSteps(snapshot: IfcSnapshot, input: {hostId?:bigint; openingId:bigint}): IfcIoSteps<(OpeningInspection & { filling?: {id:bigint; relationId:bigint; kind:"door"|"window"} }) | undefined> {
  try {
    if (!plain(input, input.hostId === undefined ? ["openingId"] : ["hostId","openingId"]) || typeof input.openingId !== "bigint" || input.openingId < 1n || (input.hostId !== undefined && (typeof input.hostId !== "bigint" || input.hostId < 1n))) return;
    const result = yield* admitWallOpeningSteps(snapshot,input,"inspect-filling"), {hostId,relationId,target,x,y,z,length,thickness,height,filling} = result;
    if (relationId === undefined) return;
    return {hostId,relationId,position:{x:x*target.metresPerUnit,y:y*target.metresPerUnit,z:z*target.metresPerUnit},length:length*target.metresPerUnit,thickness:thickness*target.metresPerUnit,height:height*target.metresPerUnit,...(filling ? {filling} : {})};
  } catch { return; }
}

/** ↔️ Move only the opening origin after revalidating its unique filling. */
export function* moveIfc4x3FilledWallOpeningSteps(snapshot: IfcSnapshot, input: {hostId:bigint; openingId:bigint; fillingId:bigint; relationId:bigint; position:{x:number;y:number;z:number}}): IfcIoSteps<IfcDiff> {
  if (!plain(input,["hostId","openingId","fillingId","relationId","position"]) || [input.hostId,input.openingId,input.fillingId,input.relationId].some(id => typeof id !== "bigint" || id < 1n) || !plain(input.position,["x","y","z"]) || [input.position.x,input.position.y,input.position.z].some(value => !Number.isFinite(value))) throw Error("opening.input");
  const command = {hostId:input.hostId,openingId:input.openingId,position:{...input.position}}, result = yield* admitWallOpeningSteps(snapshot,command,"inspect-filling");
  if (!result.selected || result.filling?.id !== input.fillingId || result.filling.relationId !== input.relationId) throw Error("opening.filling");
  const coordinates = agg([ifcReal(result.x),ifcReal(result.y),ifcReal(result.z)]), field = attributeIndex(result.selected.point,"Coordinates"), old = result.selected.point.args[field];
  const unchanged = old?.kind === "aggregate" && old.value.length === 3 && old.value.every((value,index) => ifcNumber(value) === [result.x,result.y,result.z][index]);
  return {entities:{modified:unchanged ? [] : [{id:result.selected.point.id,diff:{args:{modified:[{index:field,value:coordinates}]}}}]}};
}

/** 📏 Inspect the physical depth of an exclusively owned rectangular filling panel. */
export function* inspectIfc4x3FillingThicknessSteps(snapshot: IfcSnapshot, input:{fillingId:bigint}|{hostId:bigint;openingId:bigint}):IfcIoSteps<{hostId:bigint;openingId:bigint;fillingId:bigint;relationId:bigint;thickness:number;maximumThickness:number}|undefined> {
  try {
    let openingId: bigint, hostId: bigint | undefined, expectedFilling: bigint | undefined, expectedRelation: bigint | undefined;
    if ("fillingId" in input) {
      if (!plain(input,["fillingId"]) || typeof input.fillingId !== "bigint" || input.fillingId < 1n) return;
      expectedFilling = input.fillingId;
      for (const row of snapshot.entities) {
        yield;
        if (row.name !== "IFCRELFILLSELEMENT") continue;
        let hits = 0;
        const stack: Iterator<IfcValue>[] = [row.args.values()];
        for (const part of row.complex ?? []) { yield; stack.push(part.args.values()); }
        while (stack.length) {
          yield; const next = stack[stack.length-1]!.next();
          if (next.done) { stack.pop(); continue; }
          const value = next.value;
          if (value.kind === "reference" && value.value === expectedFilling) hits++;
          if (value.kind === "aggregate") stack.push(value.value.values());
          if (value.kind === "typedValue") stack.push(value.value.items.values());
        }
        if (!hits) continue;
        const candidate = reference(attribute(row,"RelatingOpeningElement"));
        if (hits !== 1 || row.complex?.length || row.args.length !== ifcAttributeDeclarations(row.name)?.length || reference(attribute(row,"RelatedBuildingElement")) !== expectedFilling || candidate === undefined || candidate < 1n || expectedRelation !== undefined) return;
        openingId = candidate; expectedRelation = row.id;
      }
      if (expectedRelation === undefined) return;
    } else {
      if (!plain(input,["hostId","openingId"]) || typeof input.hostId !== "bigint" || input.hostId < 1n || typeof input.openingId !== "bigint" || input.openingId < 1n) return;
      openingId = input.openingId; hostId = input.hostId;
    }
    const result = yield* admitWallOpeningSteps(snapshot,{openingId:openingId!,...(hostId === undefined ? {} : {hostId})},"inspect-filling");
    if (!result.filling || !result.fillingPanel || !result.selected || (expectedFilling !== undefined && (result.filling.id !== expectedFilling || result.filling.relationId !== expectedRelation))) return;
    const thickness = result.fillingPanel.depth * result.target.metresPerUnit, maximumThickness = result.selected.thickness * result.target.metresPerUnit;
    if (!Number.isFinite(thickness) || thickness <= 0 || !Number.isFinite(maximumThickness) || maximumThickness <= 0) return;
    return {hostId:result.hostId,openingId:openingId!,fillingId:result.filling.id,relationId:result.filling.relationId,thickness,maximumThickness};
  } catch { return; }
}

/** 🪟 Change only an admitted panel depth after checking its previously observed physical value. */
export function* editIfc4x3FillingThicknessSteps(snapshot:IfcSnapshot,input:{hostId:bigint;openingId:bigint;fillingId:bigint;relationId:bigint;expectedThickness:number;thickness:number}):IfcIoSteps<IfcDiff> {
  if (!plain(input,["hostId","openingId","fillingId","relationId","expectedThickness","thickness"]) || [input.hostId,input.openingId,input.fillingId,input.relationId].some(id=>typeof id!=="bigint" || id<1n) || !Number.isFinite(input.expectedThickness) || input.expectedThickness<=0 || !Number.isFinite(input.thickness) || input.thickness<=0) throw Error("filling.input");
  const command={...input}, result=yield* admitWallOpeningSteps(snapshot,{hostId:command.hostId,openingId:command.openingId},"inspect-filling");
  if (!result.selected || !result.fillingPanel || result.filling?.id!==command.fillingId || result.filling.relationId!==command.relationId) throw Error("filling.stale");
  const current=result.fillingPanel.depth*result.target.metresPerUnit, depth=command.thickness/result.target.metresPerUnit;
  if (!Number.isFinite(current) || current<=0 || current!==command.expectedThickness) throw Error("filling.stale");
  if (!Number.isFinite(depth) || depth<=0 || depth>result.selected.thickness) throw Error("filling.thickness");
  if (command.thickness===current || depth===result.fillingPanel.depth) return {entities:{modified:[]}};
  const index=attributeIndex(result.fillingPanel.profile,"YDim"); if(index<0) throw Error("filling.declaration");
  return {entities:{modified:[{id:result.fillingPanel.profile.id,diff:{args:{modified:[{index,value:ifcReal(depth)}]}}}]}};
}


export interface Ifc4x3DoorFilling { hostId: bigint; openingId: bigint; doorGuid: string; relationGuid: string; name: string; thickness: number }

export interface Ifc4x3WindowFilling { hostId: bigint; openingId: bigint; windowGuid: string; relationGuid: string; name: string; thickness: number }
type Ifc4x3PanelFilling = Ifc4x3DoorFilling;
function* insertIfc4x3PanelFillingSteps(snapshot: IfcSnapshot, input: Ifc4x3PanelFilling, kind: "door" | "window"): IfcIoSteps<IfcDiff> {
  if (!plain(input, ["hostId", "openingId", "doorGuid", "relationGuid", "name", "thickness"]) || typeof input.hostId !== "bigint" || input.hostId < 1n || typeof input.openingId !== "bigint" || input.openingId < 1n || typeof input.doorGuid !== "string" || !guidShape.test(input.doorGuid) || typeof input.relationGuid !== "string" || !guidShape.test(input.relationGuid) || input.doorGuid === input.relationGuid || !label(input.name) || !input.name.trim() || !Number.isFinite(input.thickness) || input.thickness <= 0) throw Error("door.input");
  const command = { ...input };
  const admitted = yield* admitWallOpeningSteps(snapshot, { hostId: command.hostId, openingId: command.openingId }, "inspect", { openingGuid: command.doorGuid, relationGuid: command.relationGuid });
  const selected = admitted.selected;
  if (!selected || !Number.isFinite(command.thickness / admitted.target.metresPerUnit)) throw Error("door.opening");
  const depth = command.thickness / admitted.target.metresPerUnit;
  if (depth <= 0 || depth > selected.thickness || admitted.target.nextId + (kind === "window" ? 15n : 11n) > lastId) throw Error("door.opening");
  const containment = admitted.fillingContainment;
  if (!containment) throw Error("door.containment");
  const memberField = attributeIndex(containment, "RelatedElements"), members = containment.args[memberField];
  if (members?.kind !== "aggregate") throw Error("door.containment");
  const related: IfcValue[] = [];
  for (const member of members.value) { yield; related.push(member); }
  const { add, added } = entityBuilder(admitted.target.nextId, snapshot.entities.length);
  const point = add("IFCCARTESIANPOINT", { Coordinates: agg([ifcReal(0), ifcReal(0), ifcReal(0)]) });
  const axis = add("IFCAXIS2PLACEMENT3D", { Location: point });
  const placement = add("IFCLOCALPLACEMENT", { PlacementRelTo: ref(selected.placement.id), RelativePlacement: axis });
  const point2 = add("IFCCARTESIANPOINT", { Coordinates: agg([ifcReal(0), ifcReal(0)]) });
  const axis2 = add("IFCAXIS2PLACEMENT2D", { Location: point2 });
  const profile = add("IFCRECTANGLEPROFILEDEF", { ProfileType: en("AREA"), Position: axis2, XDim: ifcReal(selected.length), YDim: ifcReal(depth) });
  const direction = verticalDirection(add);
  const solid = add("IFCEXTRUDEDAREASOLID", { SweptArea: profile, ExtrudedDirection: direction, Depth: ifcReal(selected.height) });
  if (kind === "window") {
    const color = add("IFCCOLOURRGB", { Red: ifcReal(0.65), Green: ifcReal(0.8), Blue: ifcReal(0.9) });
    const shading = add("IFCSURFACESTYLESHADING", { SurfaceColour: color, Transparency: ifcReal(0.65) });
    const surface = add("IFCSURFACESTYLE", { Side: en("BOTH"), Styles: agg([shading]) });
    add("IFCSTYLEDITEM", { Item: solid, Styles: agg([surface]) });
  }
  const body = add("IFCSHAPEREPRESENTATION", { ContextOfItems: ref(admitted.target.context), RepresentationIdentifier: txt("Body"), RepresentationType: txt("SweptSolid"), Items: agg([solid]) });
  const shape = add("IFCPRODUCTDEFINITIONSHAPE", { Representations: agg([body]) });
  const door = add(kind === "door" ? "IFCDOOR" : "IFCWINDOW", { GlobalId: txt(command.doorGuid), Name: txt(command.name), ObjectPlacement: placement, Representation: shape, OverallHeight: ifcReal(selected.height), OverallWidth: ifcReal(selected.length), PredefinedType: en(kind === "door" ? "DOOR" : "WINDOW"), ...(kind === "door" ? { OperationType: en("NOTDEFINED") } : { PartitioningType: en("NOTDEFINED") }) });
  add("IFCRELFILLSELEMENT", { GlobalId: txt(command.relationGuid), RelatingOpeningElement: ref(command.openingId), RelatedBuildingElement: door });
  related.push(door);
  return { entities: { added, modified: [{ id: containment.id, diff: { args: { modified: [{ index: memberField, value: agg(related) }] } } }] } };
}

/** 🚪 Add a door panel to an admitted opening. */
export function* insertIfc4x3DoorFillingSteps(snapshot: IfcSnapshot, input: Ifc4x3DoorFilling): IfcIoSteps<IfcDiff> { return yield* insertIfc4x3PanelFillingSteps(snapshot, input, "door"); }
/** 🪟 Add a glazed window panel to an admitted opening. */
export function* insertIfc4x3WindowFillingSteps(snapshot: IfcSnapshot, input: Ifc4x3WindowFilling): IfcIoSteps<IfcDiff> { if (!plain(input, ["hostId", "openingId", "windowGuid", "relationGuid", "name", "thickness"])) throw Error("window.input"); return yield* insertIfc4x3PanelFillingSteps(snapshot, { hostId: input.hostId, openingId: input.openingId, doorGuid: input.windowGuid, relationGuid: input.relationGuid, name: input.name, thickness: input.thickness }, "window"); }

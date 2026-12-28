/** 🧱️ Create positioned IFC4.3 walls through sparse, reversible graph transactions. */
import type { IfcEntity, IfcSnapshot, IfcValue } from "../📸️snapshot/🟦️.ts";
import type { IfcDiff } from "../🔺️diff/🟦️.ts";
import { ifcAttributeDeclarations, ifcIsSubtype } from "../📚️catalog/🟦️.ts";
import { ifcReal } from "../../🚪️io/step.ts";
import type { IfcIoSteps } from "../../🚪️io/control.ts";
import { LengthUnitWork } from "../../../../../../📐️geometry/📏️units/🟦️.ts";
import { Ifc4GeometryGraph } from "../../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/📖️reader/🟦️.ts";
import { IfcGeometryGraph } from "../../🚪️io/geometry.ts";

export type Ifc4x3PrismKind = "wall" | "slab" | "column";
interface WallDimensions { name: string; length: number; thickness: number; height: number; kind?: Ifc4x3PrismKind }
interface WallPosition { x: number; y: number }
type SpatialNames = { project: string; site: string; building: string; storey: string };
const guidKeys = ["project", "site", "building", "storey", "wall", "projectSite", "siteBuilding", "buildingStorey", "containment"] as const;
export interface Ifc4x3WallAuthoring extends WallDimensions {
  firstId: bigint;
  position?: WallPosition;
  spatialNames?: SpatialNames;
  guids: Record<typeof guidKeys[number], string>;
}
export interface Ifc4x3WallInsertion extends WallDimensions {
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
  if (Object.hasOwn(value, "kind") && value.kind !== "wall" && value.kind !== "slab" && value.kind !== "column") throw Error("wall.kind");
  if (!label(value.name)) throw Error("wall.name");
  if ([value.length, value.thickness, value.height].some(number => !Number.isFinite(number) || number <= 0)) throw Error("wall.input");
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

function verticalDirection(add: AddEntity): IfcValue {
  return add("IFCDIRECTION", { DirectionRatios: agg([ifcReal(0), ifcReal(0), ifcReal(1)]) });
}

function addWall(add: AddEntity, value: WallDimensions, guid: string, context: IfcValue, placement: IfcValue, direction: IfcValue, axis?: IfcValue): IfcValue {
  const point = add("IFCCARTESIANPOINT", { Coordinates: agg([ifcReal(0), ifcReal(0)]) });
  const profileAxis = add("IFCAXIS2PLACEMENT2D", { Location: point });
  const profile = add("IFCRECTANGLEPROFILEDEF", { ProfileType: en("AREA"), Position: profileAxis, XDim: ifcReal(value.length), YDim: ifcReal(value.thickness) });
  const solid = add("IFCEXTRUDEDAREASOLID", { SweptArea: profile, ...(axis ? { Position: axis } : {}), ExtrudedDirection: direction, Depth: ifcReal(value.height) });
  const representation = add("IFCSHAPEREPRESENTATION", { ContextOfItems: context, RepresentationIdentifier: txt("Body"), RepresentationType: txt("SweptSolid"), Items: agg([solid]) });
  const shape = add("IFCPRODUCTDEFINITIONSHAPE", { Representations: agg([representation]) });
  const entity = value.kind === "slab" ? "IFCSLAB" : value.kind === "column" ? "IFCCOLUMN" : "IFCWALL";
  return add(entity, { GlobalId: txt(guid), Name: txt(value.name), ObjectPlacement: placement, Representation: shape, PredefinedType: en("NOTDEFINED") });
}

/** 🏗️ Initialize a metre project and storey together with its first wall. */
export function createIfc4x3WallDiff(snapshot: IfcSnapshot, input: Ifc4x3WallAuthoring): IfcDiff {
  if (snapshot.entities.length || !isIfc4x3(snapshot)) throw Error("wall.empty-ifc4x3-required");
  if (!plain(input, ["firstId", "name", "length", "thickness", "height", "guids", ...(Object.hasOwn(input, "spatialNames") ? ["spatialNames"] : []),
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
  const wallAxis = position.x === 0 && position.y === 0 ? axis : positionedAxis(add, position);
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
export function* insertIfc4x3WallSteps(snapshot: IfcSnapshot, input: Ifc4x3WallInsertion): IfcIoSteps<IfcDiff> {
  const hasContainmentGuid = Object.hasOwn(input, "containmentGuid"), hasStoreyId = Object.hasOwn(input, "storeyId");
  if (!plain(input, ["name", "length", "thickness", "height", "position", "guid", ...(hasContainmentGuid ? ["containmentGuid"] : []), ...(hasStoreyId ? ["storeyId"] : []), ...(Object.hasOwn(input, "kind") ? ["kind"] : [])]) ||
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
  const wallInput = { ...input, length: sourceUnit(input.length), thickness: sourceUnit(input.thickness), height: sourceUnit(input.height),
    position: { x: sourceUnit(input.position.x), y: sourceUnit(input.position.y) } };

  const { add, added } = entityBuilder(target.nextId, snapshot.entities.length);
  const axis = positionedAxis(add, wallInput.position);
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

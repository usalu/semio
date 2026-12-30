import type { IfcEntity, IfcSnapshot, IfcValue } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import type { IfcDiff } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts";
import { ifcAttributeDeclarations, ifcIsSubtype } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts";
import { ifcNumber, ifcReal } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import type { IfcIoSteps } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/control.ts";
import * as wall from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🏗️authoring/wall.ts";

export type DoorFillingInput = { hostId: bigint; openingId: bigint; doorGuid: string; relationGuid: string; name: string; thickness: number };
type Inspection = { hostId: bigint; relationId: bigint; length: number; thickness: number; height: number };
const inspect = (wall as unknown as { inspectIfc4x3WallOpeningSteps(snapshot: IfcSnapshot, input: {hostId: bigint; openingId: bigint}): IfcIoSteps<Inspection | undefined> }).inspectIfc4x3WallOpeningSteps;
const field = (entity: IfcEntity, name: string) => { const index = ifcAttributeDeclarations(entity.name)?.findIndex(attribute => attribute.name.toUpperCase() === name) ?? -1; return { index, value: entity.args[index] }; };
const reference = (value?: IfcValue) => value?.kind === "reference" ? value.value : undefined;
const ref = (value: bigint): IfcValue => ({ kind: "reference", value });
const aggregate = (value: IfcValue[]): IfcValue => ({ kind: "aggregate", value });
const text = (value: string): IfcValue => ({ kind: "string", value });
const en = (value: string): IfcValue => ({ kind: "enum", value });
const guid = /^[0-3][0-9A-Za-z_$]{21}$/;

/** 🚪 Add a panel and filling relation to an admitted unfilled wall opening. */
export function* insertIfc4x3DoorFillingSteps(snapshot: IfcSnapshot, input: DoorFillingInput): IfcIoSteps<IfcDiff> {
  if (!input || typeof input.hostId !== "bigint" || input.hostId < 1n || typeof input.openingId !== "bigint" || input.openingId < 1n || !guid.test(input.doorGuid) || !guid.test(input.relationGuid) || input.doorGuid === input.relationGuid || typeof input.name !== "string" || !input.name.trim() || Array.from(input.name).length > 255 || Array.from(input.name).some(c => { const n = c.codePointAt(0)!; return n >= 0xd800 && n <= 0xdfff; }) || !Number.isFinite(input.thickness) || input.thickness <= 0) throw Error("door.input");
  const command = { ...input };
  if (!inspect) throw Error("door.opening-admission-unavailable");
  const admitted = yield* inspect(snapshot, { hostId: command.hostId, openingId: command.openingId });
  if (!admitted || command.thickness > admitted.thickness) throw Error("door.opening");
  const records = new Map<bigint, IfcEntity>(), containments: IfcEntity[] = []; let maximum = 0n;
  for (const entity of snapshot.entities) {
    yield;
    if (records.has(entity.id)) throw Error("door.graph");
    records.set(entity.id, entity); if (entity.id > maximum) maximum = entity.id;
    const existing = field(entity, "GLOBALID").value;
    if (ifcIsSubtype(entity.name, "IFCROOT") && existing?.kind === "string" && (existing.value === command.doorGuid || existing.value === command.relationGuid)) throw Error("door.guid");
    if (entity.name === "IFCRELCONTAINEDINSPATIALSTRUCTURE") containments.push(entity);
    if (entity.name === "IFCRELFILLSELEMENT" && reference(field(entity, "RELATINGOPENINGELEMENT").value) === command.openingId) throw Error("door.filled");
  }
  const opening = records.get(command.openingId), placementId = opening && reference(field(opening, "OBJECTPLACEMENT").value), shapeId = opening && reference(field(opening, "REPRESENTATION").value), shape = shapeId && records.get(shapeId);
  const reps = shape && field(shape, "REPRESENTATIONS").value;
  const bodyId = reps?.kind === "aggregate" && reps.value.length === 1 ? reference(reps.value[0]) : undefined, body = bodyId && records.get(bodyId);
  const context = body && reference(field(body, "CONTEXTOFITEMS").value), items = body && field(body, "ITEMS").value;
  const solidId = items?.kind === "aggregate" && items.value.length === 1 ? reference(items.value[0]) : undefined, solid = solidId && records.get(solidId);
  const profileId = solid && reference(field(solid, "SWEPTAREA").value), profile = profileId && records.get(profileId);
  if (!placementId || !context || !profile || !solid) throw Error("door.graph");
  const width = ifcNumber(field(profile, "XDIM").value), height = ifcNumber(field(solid, "DEPTH").value), metresPerUnit = admitted.length / width, depth = command.thickness / metresPerUnit;
  if (![width, height, metresPerUnit, depth].every(n => Number.isFinite(n) && n > 0) || maximum + 12n > 18446744073709551615n) throw Error("door.units");
  const found: IfcEntity[] = [];
  for (const relation of containments) {
    yield;
    const members = field(relation, "RELATEDELEMENTS").value;
    if (members?.kind !== "aggregate") throw Error("door.containment");
    let hasHost = false; const seen = new Set<bigint>();
    for (const member of members.value) { yield; const id = reference(member); if (id === undefined || seen.has(id) || !records.has(id) || !ifcIsSubtype(records.get(id)!.name, "IFCPRODUCT")) throw Error("door.containment"); seen.add(id); if (id === command.hostId) hasHost = true; }
    if (hasHost) found.push(relation);
  }
  if (found.length !== 1 || found[0]!.complex?.length || records.get(reference(field(found[0]!, "RELATINGSTRUCTURE").value) ?? 0n)?.name !== "IFCBUILDINGSTOREY") throw Error("door.containment");
  const added: NonNullable<NonNullable<IfcDiff["entities"]>["added"]> = [];
  const add = (name: string, fields: Record<string, IfcValue>) => {
    const attributes = ifcAttributeDeclarations(name); if (!attributes) throw Error("door.declaration");
    const args = attributes.map(attribute => { const value = fields[attribute.name]; if (value) return value; if (attribute.derived) return { kind: "derived" } as IfcValue; if (attribute.optional) return { kind: "unset" } as IfcValue; throw Error("door.required"); });
    if (Object.keys(fields).some(key => !attributes.some(attribute => attribute.name === key))) throw Error("door.declaration");
    const id = ++maximum; added.push({ index: snapshot.entities.length + added.length, entity: { id, name, args, complex: [] } }); return ref(id);
  };
  const origin = add("IFCCARTESIANPOINT", { Coordinates: aggregate([ifcReal(0), ifcReal(0), ifcReal(0)]) });
  const axis = add("IFCAXIS2PLACEMENT3D", { Location: origin });
  const local = add("IFCLOCALPLACEMENT", { PlacementRelTo: ref(placementId), RelativePlacement: axis });
  const point2 = add("IFCCARTESIANPOINT", { Coordinates: aggregate([ifcReal(0), ifcReal(0)]) });
  const axis2 = add("IFCAXIS2PLACEMENT2D", { Location: point2 });
  const panel = add("IFCRECTANGLEPROFILEDEF", { ProfileType: en("AREA"), Position: axis2, XDim: ifcReal(width), YDim: ifcReal(depth) });
  const direction = add("IFCDIRECTION", { DirectionRatios: aggregate([ifcReal(0), ifcReal(0), ifcReal(1)]) });
  const extrusion = add("IFCEXTRUDEDAREASOLID", { SweptArea: panel, ExtrudedDirection: direction, Depth: ifcReal(height) });
  const representation = add("IFCSHAPEREPRESENTATION", { ContextOfItems: ref(context), RepresentationIdentifier: text("Body"), RepresentationType: text("SweptSolid"), Items: aggregate([extrusion]) });
  const productShape = add("IFCPRODUCTDEFINITIONSHAPE", { Representations: aggregate([representation]) });
  const door = add("IFCDOOR", { GlobalId: text(command.doorGuid), Name: text(command.name), ObjectPlacement: local, Representation: productShape, OverallHeight: ifcReal(height), OverallWidth: ifcReal(width), PredefinedType: en("DOOR"), OperationType: en("NOTDEFINED") });
  add("IFCRELFILLSELEMENT", { GlobalId: text(command.relationGuid), RelatingOpeningElement: ref(command.openingId), RelatedBuildingElement: door });
  const relation = found[0]!, memberField = field(relation, "RELATEDELEMENTS");
  if (memberField.value?.kind !== "aggregate") throw Error("door.containment");
  return { entities: { added, modified: [{ id: relation.id, diff: { args: { modified: [{ index: memberField.index, value: aggregate([...memberField.value.value, door]) }] } } }] } };
}

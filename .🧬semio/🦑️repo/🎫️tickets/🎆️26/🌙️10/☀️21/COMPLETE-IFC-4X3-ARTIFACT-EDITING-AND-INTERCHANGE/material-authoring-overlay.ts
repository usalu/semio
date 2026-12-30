import type { IfcEntity, IfcSnapshot, IfcValue } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import type { IfcDiff } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts";
import { ifcAttributeDeclarations, ifcIsSubtype } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts";
import { captureIfcIoControl, ifcCheckpoint, type IfcIoControl } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/control.ts";
import { IfcGeometryGraph } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts";
import { declaredField } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/model-fields.ts";
import { inspectMaterials, isBareMaterial, isMaterialOccurrence, validMaterialName } from "./material-inspector-overlay.ts";

export type IfcMaterialAssignmentInput = { product: bigint; guid: string; material: { kind: "existing"; id: bigint } | { kind: "new"; name: string } };
const ref = (value: bigint): IfcValue => ({ kind: "reference", value });
const unset = (): IfcValue => ({ kind: "unset" });

/** 🧱 Add one explicit material association without modifying existing material or visual styles. */
export async function createMaterialAssignmentDiff(snapshot: IfcSnapshot, input: IfcMaterialAssignmentInput, source: IfcIoControl = {}): Promise<IfcDiff> {
  if (typeof input?.product !== "bigint" || input.product < 1n || typeof input.guid !== "string" || !/^[0-3][0-9A-Za-z_$]{21}$/.test(input.guid) ||
      !input.material || (input.material.kind !== "existing" && input.material.kind !== "new")) throw Error("material.input");
  if (input.material.kind === "existing" && (typeof input.material.id !== "bigint" || input.material.id < 1n)) throw Error("material.input");
  if (input.material.kind === "new" && !validMaterialName(input.material.name)) throw Error("material.input");
  input = { product: input.product, guid: input.guid, material: input.material.kind === "existing" ? { kind: "existing", id: input.material.id } : { kind: "new", name: input.material.name } };
  const control = captureIfcIoControl(source), captured = await IfcGeometryGraph.capture(snapshot, control), graph = captured.artifact;
  if (!graph) throw Error("material.graph");
  const product = graph.lookup(input.product);
  if (!isMaterialOccurrence(product)) throw Error("material.product");
  if (input.material.kind === "existing") {
    const material = graph.lookup(input.material.id);
    if (!isBareMaterial(material)) throw Error("material.selection");
  }
  let max = 0n;
  for (const [index, entity] of graph.snapshot.entities.entries()) {
    if (index % 512 === 0) await ifcCheckpoint(control, "material-authoring-scan", index, graph.snapshot.entities.length);
    if (entity.id > max) max = entity.id;
    const globalId = ifcIsSubtype(entity.name, "IFCROOT") ? declaredField(entity, "GLOBALID").value : undefined;
    if (globalId?.kind === "string" && globalId.value === input.guid) throw Error("material.guid");
  }
  const inspection = await inspectMaterials(graph.snapshot, input.product, control);
  if (inspection.diagnostics.length || inspection.assignments.length) throw Error("material.assigned-or-ambiguous");
  const count = input.material.kind === "new" ? 2n : 1n;
  if (max + count > 18446744073709551615n) throw Error("material.ids");
  const added: NonNullable<NonNullable<IfcDiff["entities"]>["added"]> = [];
  const add = (name: string, fields: Record<string, IfcValue>): bigint => {
    const declarations = ifcAttributeDeclarations(name);
    if (!declarations) throw Error("material.declaration");
    const entity: IfcEntity = { id: ++max, name, args: declarations.map(attribute => fields[attribute.name.toUpperCase()] ?? unset()) };
    if (Object.keys(fields).some(field => !declarations.some(attribute => attribute.name.toUpperCase() === field))) throw Error("material.declaration");
    added.push({ index: graph.snapshot.entities.length + added.length, entity });
    return entity.id;
  };
  const materialId = input.material.kind === "existing" ? input.material.id : add("IFCMATERIAL", { NAME: { kind: "string", value: input.material.name } });
  add("IFCRELASSOCIATESMATERIAL", { GLOBALID: { kind: "string", value: input.guid }, RELATEDOBJECTS: { kind: "aggregate", value: [ref(input.product)] }, RELATINGMATERIAL: ref(materialId) });
  await ifcCheckpoint(control, "material-authoring-complete", 1, 1);
  return { entities: { added } };
}

export type IfcMaterialReassignmentInput = { product: bigint; relation: bigint; expectedMaterial: bigint; material: IfcMaterialAssignmentInput["material"] };
/** 🔁 Reassign one exclusive direct bare material while retaining the relationship identity. */
export async function reassignMaterialDiff(snapshot: IfcSnapshot, input: IfcMaterialReassignmentInput, source: IfcIoControl = {}): Promise<IfcDiff> {
  if (!input || [input.product, input.relation, input.expectedMaterial].some(id => typeof id !== "bigint" || id < 1n) || !input.material || (input.material.kind !== "existing" && input.material.kind !== "new")) throw Error("material.input");
  if (input.material.kind === "existing" && (typeof input.material.id !== "bigint" || input.material.id < 1n)) throw Error("material.input");
  if (input.material.kind === "new" && !validMaterialName(input.material.name)) throw Error("material.input");
  input = { product: input.product, relation: input.relation, expectedMaterial: input.expectedMaterial, material: input.material.kind === "existing" ? { kind: "existing", id: input.material.id } : { kind: "new", name: input.material.name } };
  const control = captureIfcIoControl(source), captured = await IfcGeometryGraph.capture(snapshot, control), graph = captured.artifact;
  if (!graph) throw Error("material.graph");
  const inspection = await inspectMaterials(graph.snapshot, input.product, control), match = inspection.reassignable;
  if (!match || match.relation !== input.relation || match.expectedMaterial !== input.expectedMaterial) throw Error("material.stale-or-ambiguous");
  const relation = graph.lookup(input.relation)!;
  const field = declaredField(relation, "RELATINGMATERIAL");
  if (field.index < 0 || field.value?.kind !== "reference" || field.value.value !== input.expectedMaterial) throw Error("material.stale-or-ambiguous");
  const added: NonNullable<NonNullable<IfcDiff["entities"]>["added"]> = [];
  let replacement: bigint;
  if (input.material.kind === "existing") {
    if (input.material.id === input.expectedMaterial || !isBareMaterial(graph.lookup(input.material.id))) throw Error("material.selection");
    replacement = input.material.id;
  } else {
    let max = 0n;
    for (const [index, entity] of graph.snapshot.entities.entries()) { if (index % 512 === 0) await ifcCheckpoint(control, "material-reassign-scan", index, graph.snapshot.entities.length); if (entity.id > max) max = entity.id; }
    if (max >= 18446744073709551615n) throw Error("material.ids");
    replacement = max + 1n;
    const declarations = ifcAttributeDeclarations("IFCMATERIAL");
    if (!declarations) throw Error("material.declaration");
    const name = input.material.name;
    const entity: IfcEntity = { id: replacement, name: "IFCMATERIAL", args: declarations.map(attribute => attribute.name.toUpperCase() === "NAME" ? { kind: "string", value: name } : unset()) };
    added.push({ index: graph.snapshot.entities.length, entity });
  }
  await ifcCheckpoint(control, "material-reassign-complete", 1, 1);
  return { entities: { ...(added.length ? { added } : {}), modified: [{ id: input.relation, diff: { args: { modified: [{ index: field.index, value: ref(replacement) }] } } }] } };
}

import type { IfcEntity, IfcSnapshot, IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { ifcCheckpoint, ifcNumber, ifcReal, type IfcIoControl } from "../🚪️io/step.ts";
import { ifcAttributeDeclarations } from "../🧬️schema/📚️catalog/🟦️.ts";
import { declaredField, entityValues } from "./model-fields.ts";
import { ifcProjectUnitLabels, ifcUnitLabel } from "./ifc-units.ts";

type PropertyKind = "text" | "integer" | "real" | "boolean";
export type ScalarProperty = {
  id: bigint; index: number; setName: string; name: string; type: string; kind: PropertyKind; value: string;
  shared: boolean; unit?: bigint; unitLabel?: string; quantity?: boolean; nonnegative?: boolean; formula?: string;
};

const propertyKinds = new Map<string, PropertyKind>([
  ["IFCLABEL", "text"], ["IFCIDENTIFIER", "text"], ["IFCTEXT", "text"],
  ["IFCINTEGER", "integer"], ["IFCBOOLEAN", "boolean"], ["IFCREAL", "real"],
  ["IFCLENGTHMEASURE", "real"], ["IFCPOSITIVELENGTHMEASURE", "real"], ["IFCAREAMEASURE", "real"], ["IFCVOLUMEMEASURE", "real"],
]);
const text = (value?: IfcValue) => value?.kind === "string" ? value.value : undefined;
const measureUnits = new Map([
  ["IFCLENGTHMEASURE", "LENGTHUNIT"], ["IFCPOSITIVELENGTHMEASURE", "LENGTHUNIT"], ["IFCAREAMEASURE", "AREAUNIT"],
  ["IFCVOLUMEMEASURE", "VOLUMEUNIT"], ["IFCMASSMEASURE", "MASSUNIT"], ["IFCTIMEMEASURE", "TIMEUNIT"],
]);
const quantityFields = new Map([
  ["IFCQUANTITYLENGTH", "LENGTHVALUE"], ["IFCQUANTITYAREA", "AREAVALUE"], ["IFCQUANTITYVOLUME", "VOLUMEVALUE"],
  ["IFCQUANTITYWEIGHT", "WEIGHTVALUE"], ["IFCQUANTITYTIME", "TIMEVALUE"], ["IFCQUANTITYCOUNT", "COUNTVALUE"], ["IFCQUANTITYNUMBER", "NUMBERVALUE"],
]);

function occurrenceScalar(entity: IfcEntity, quantity: boolean) {
  if (!quantity) {
    if (entity.name !== "IFCPROPERTYSINGLEVALUE") return;
    const field = declaredField(entity, "NOMINALVALUE");
    const nominal = field.value;
    if (field.index < 0 || nominal?.kind !== "typedValue" || nominal.value.items.length !== 1) return;
    const type = nominal.value.name;
    const kind = propertyKinds.get(type);
    if (kind) return { index: field.index, value: nominal.value.items[0], type, kind };
    return;
  }
  const key = quantityFields.get(entity.name);
  if (!key) return;
  const field = declaredField(entity, key);
  const domain = ifcAttributeDeclarations(entity.name)?.[field.index]?.typeExpr;
  if (domain?.kind !== "named" || typeof domain.name !== "string" ||
      (field.value?.kind !== "integer" && field.value?.kind !== "real")) return;
  const formula = text(declaredField(entity, "FORMULA").value);
  return { index: field.index, value: field.value, type: domain.name, kind: field.value.kind, formula,
    nonnegative: entity.name !== "IFCQUANTITYNUMBER" };
}

/** 📄 Read one nominal value in its original IFC scalar type. */
export function propertyScalar(kind: PropertyKind, value: IfcValue | undefined): string | undefined {
  if (kind === "text") return text(value);
  if (kind === "integer") return value?.kind === "integer" ? String(value.value) : undefined;
  if (kind === "boolean") return value?.kind === "enum" && (value.value === "T" || value.value === "F") ? value.value : undefined;
  if (value?.kind !== "real") return;
  const number = ifcNumber(value);
  return Object.is(number, -0) ? "-0" : String(number);
}

/** ✍️ Parse locale-aware text without changing its IFC scalar representation or unit. */
export function editPropertyScalar(property: Pick<ScalarProperty, "kind" | "type" | "nonnegative">, input: string, locale: "en" | "de"): IfcValue {
  if (property.kind === "text") return { kind: "string", value: input };
  if (property.kind === "boolean") {
    if (input !== "T" && input !== "F") throw Error("property.boolean");
    return { kind: "enum", value: input };
  }
  const trimmed = input.trim();
  if (trimmed.length > 128) throw Error("property.numeric-length");
  if (property.kind === "integer") {
    if (!/^[+-]?[0-9]+$/.test(trimmed)) throw Error("property.integer");
    const value = BigInt(trimmed);
    if (value < -9223372036854775808n || value > 9223372036854775807n) throw Error("property.integer-range");
    if (property.nonnegative && value < 0n) throw Error("property.quantity-range");
    return { kind: "integer", value };
  }
  const normalized = locale === "de" ? trimmed.replace(",", ".") : trimmed;
  if (!/^[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?$/.test(normalized)) throw Error("property.real");
  const value = Number(normalized);
  if (value === 0 && /[1-9]/.test(normalized.split(/[eE]/, 1)[0]!)) throw Error("property.real-underflow");
  if (property.type === "IFCPOSITIVELENGTHMEASURE" && value <= 0) throw Error("property.positive-length");
  if (property.nonnegative && value < 0) throw Error("property.quantity-range");
  return ifcReal(value);
}

/** ✨ Parse the four neutral scalar types that the occurrence authoring form creates. */
export function authoredPropertyValue(type: string, input: string, locale: "en" | "de") {
  switch (type) {
    case "IFCLABEL":
      return { type, value: input } as const;
    case "IFCINTEGER": {
      const parsed = editPropertyScalar({ type, kind: "integer" }, input, locale);
      if (parsed.kind === "integer") return { type, value: parsed.value } as const;
      break;
    }
    case "IFCREAL":
      return { type, value: ifcNumber(editPropertyScalar({ type, kind: "real" }, input, locale)) } as const;
    case "IFCBOOLEAN": {
      const parsed = editPropertyScalar({ type, kind: "boolean" }, input, locale);
      if (parsed.kind === "enum") return { type, value: parsed.value === "T" } as const;
      break;
    }
  }
  throw new Error("property.type");
}

/** 🗂 Read occurrence scalar properties and quantities, proving exclusive ownership before editing. */
export async function inspectScalarProperties(snapshot: IfcSnapshot, product: bigint, control: IfcIoControl): Promise<ScalarProperty[]> {
  const byId = new Map<bigint, IfcEntity>();
  const relationships = new Map<bigint, { owner: bigint; shared: boolean }>();
  let project: IfcEntity | null | undefined;
  let scanned = 0;
  for (const entity of snapshot.entities) {
    byId.set(entity.id, entity);
    if (entity.name === "IFCPROJECT") project = project === undefined ? entity : null;
    if (++scanned % 1024 === 0) await ifcCheckpoint(control, "property-entities", scanned, snapshot.entities.length);
    if (entity.name !== "IFCRELDEFINESBYPROPERTIES" || entity.complex?.length) continue;
    const target = declaredField(entity, "RELATINGPROPERTYDEFINITION").value;
    const related = declaredField(entity, "RELATEDOBJECTS").value;
    if (target?.kind !== "reference" || related?.kind !== "aggregate") continue;
    let contains = false, valid = true;
    for (const reference of related.value) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "property-relationships", scanned, 0);
      if (reference.kind !== "reference") valid = false;
      else if (reference.value === product) contains = true;
    }
    if (valid && contains) relationships.set(target.value, { owner: entity.id, shared: relationships.has(target.value) || related.value.length !== 1 });
  }
  const owners = new Map<bigint, { expected: bigint; count: number; shared: boolean }>();
  const properties = new Map<bigint, { row: ScalarProperty; setId: bigint }>();
  for (const [setId, relationship] of relationships) {
    const set = byId.get(setId);
    if (!set || (set.name !== "IFCPROPERTYSET" && set.name !== "IFCELEMENTQUANTITY") || set.complex?.length) continue;
    const quantity = set.name === "IFCELEMENTQUANTITY";
    const setName = text(declaredField(set, "NAME").value);
    const members = declaredField(set, quantity ? "QUANTITIES" : "HASPROPERTIES").value;
    if (setName === undefined || members?.kind !== "aggregate") continue;
    owners.set(setId, { expected: relationship.owner, count: 0, shared: relationship.shared });
    for (const reference of members.value) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "property-members", scanned, 0);
      if (reference.kind !== "reference" || properties.has(reference.value)) continue;
      const property = byId.get(reference.value);
      if (!property || property.complex?.length) continue;
      const name = text(declaredField(property, "NAME").value);
      const scalar = occurrenceScalar(property, quantity);
      if (name === undefined || !scalar) continue;
      const value = propertyScalar(scalar.kind, scalar.value);
      if (value === undefined) continue;
      const unit = declaredField(property, "UNIT").value;
      if (unit?.kind !== "unset" && unit?.kind !== "reference") continue;
      owners.set(property.id, { expected: set.id, count: 0, shared: false });
      properties.set(property.id, { row: { id: property.id, index: scalar.index, setName, name, type: scalar.type, kind: scalar.kind, value,
        unit: unit.kind === "reference" ? unit.value : undefined, shared: false, quantity,
        formula: "formula" in scalar ? scalar.formula : undefined, nonnegative: "nonnegative" in scalar ? scalar.nonnegative : undefined }, setId });
    }
  }
  if (!properties.size) return [];
  for (const record of snapshot.entities) {
    for (const value of entityValues(record)) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "property-ownership", scanned, 0);
      if (value.kind !== "reference") continue;
      const owner = owners.get(value.value);
      if (!owner) continue;
      owner.count++;
      if (record.id !== owner.expected) owner.shared = true;
    }
  }
  control.signal?.throwIfAborted();
  const result: ScalarProperty[] = [];
  const projectUnits = await ifcProjectUnitLabels(byId, project ?? undefined, control);
  for (const { row, setId } of properties.values()) {
    if (result.length % 1024 === 0) await ifcCheckpoint(control, "property-results", result.length, properties.size);
    const owner = owners.get(row.id)!, set = owners.get(setId)!;
    const measure = measureUnits.get(row.type);
    const unitLabel = row.unit === undefined ? (measure ? projectUnits.get(measure) : undefined) : ifcUnitLabel(byId.get(row.unit));
    result.push({ ...row, unitLabel, shared: owner.shared || owner.count !== 1 || set.shared || set.count !== 1 });
  }
  return result;
}

import { ifcRealPropertyUnits } from "./ifc-real-properties.ts";
import type { IfcEntity, IfcSnapshot, IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { ifcCheckpoint, ifcNumber, ifcReal, type IfcIoControl } from "../🚪️io/step.ts";
import { ifcAttributeDeclarations, ifcIsSubtype } from "../🧬️schema/📚️catalog/🟦️.ts";
import { declaredField, entityValues } from "./model-fields.ts";
import { ifcProjectUnitLabels, ifcUnitLabel } from "./ifc-units.ts";

type PropertyKind = "text" | "integer" | "real" | "boolean" | "unset";
export type ScalarProperty = {
  id: bigint; index: number; setId: bigint; setName: string; name: string; type: string; kind: PropertyKind; value: string;
  shared: boolean; typeOwner?: bigint; unit?: bigint; unitLabel?: string; quantity?: boolean; nonnegative?: boolean; formula?: string;
};

const propertyKinds = new Map<string, PropertyKind>([
  ["IFCLABEL", "text"], ["IFCIDENTIFIER", "text"], ["IFCTEXT", "text"],
  ["IFCINTEGER", "integer"], ["IFCBOOLEAN", "boolean"], ["IFCLOGICAL", "boolean"],
]);
const text = (value?: IfcValue) => value?.kind === "string" ? value.value : undefined;
const quantityFields = new Map([
  ["IFCQUANTITYLENGTH", "LENGTHVALUE"], ["IFCQUANTITYAREA", "AREAVALUE"], ["IFCQUANTITYVOLUME", "VOLUMEVALUE"],
  ["IFCQUANTITYWEIGHT", "WEIGHTVALUE"], ["IFCQUANTITYTIME", "TIMEVALUE"], ["IFCQUANTITYCOUNT", "COUNTVALUE"], ["IFCQUANTITYNUMBER", "NUMBERVALUE"],
]);

function occurrenceScalar(entity: IfcEntity, quantity: boolean) {
  if (!quantity) {
    if (entity.name !== "IFCPROPERTYSINGLEVALUE") return;
    const field = declaredField(entity, "NOMINALVALUE");
    const nominal = field.value;
    if (field.index >= 0 && nominal?.kind === "unset") return { index: field.index, value: nominal, type: "", kind: "unset" as const };
    if (field.index < 0 || nominal?.kind !== "typedValue" || nominal.value.items.length !== 1) return;
    const type = nominal.value.name;
    const kind = propertyKinds.get(type) ?? (ifcRealPropertyUnits.has(type) ? "real" : undefined);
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
export function propertyScalar(kind: PropertyKind, value: IfcValue | undefined, type?: string): string | undefined {
  if (kind === "unset") return value?.kind === "unset" ? "" : undefined;
  if (kind === "text") return text(value);
  if (kind === "integer") return value?.kind === "integer" ? String(value.value) : undefined;
  if (kind === "boolean") return value?.kind === "enum" && (value.value === "T" || value.value === "F" || type === "IFCLOGICAL" && value.value === "U") ? value.value : undefined;
  if (value?.kind !== "real") return;
  const number = ifcNumber(value);
  return Object.is(number, -0) ? "-0" : String(number);
}

/** 📐 Check numeric WHERE rules for the supported IFC scalar measures. */
export function propertyMeasureError(type: string, value: number): string | undefined {
  switch (type) {
    case "IFCPOSITIVELENGTHMEASURE": return value <= 0 ? "property.positive-length" : undefined;
    case "IFCPOSITIVEPLANEANGLEMEASURE": return value <= 0 ? "property.positive-angle" : undefined;
    case "IFCPOSITIVERATIOMEASURE": return value <= 0 ? "property.positive-ratio" : undefined;
    case "IFCNORMALISEDRATIOMEASURE": return value < 0 || value > 1 ? "property.normalized-ratio" : undefined;
  }
}

function exceedsUnitRatio(decimal: string): boolean {
  const [mantissa, exponent = "0"] = decimal.split(/[eE]/u);
  const [whole, fraction = ""] = mantissa!.replace(/^\+/u, "").split(".");
  const digits = (whole + fraction).replace(/^0+/u, "");
  const places = digits.length + Number(exponent) - fraction.length;
  return places > 1 || places === 1 && (digits[0] !== "1" || /[1-9]/u.test(digits.slice(1)));
}

export const numericPropertyInputLimit = 128;

/** ✍️ Parse locale-aware text without changing its IFC scalar representation or unit. */
export function editPropertyScalar(property: Pick<ScalarProperty, "kind" | "type" | "nonnegative">, input: string, locale: "en" | "de"): IfcValue {
  if (property.kind === "unset") throw Error("property.type");
  if (property.kind === "text") return { kind: "string", value: input };
  if (property.kind === "boolean") {
    if (input !== "T" && input !== "F" && !(property.type === "IFCLOGICAL" && input === "U")) throw Error("property.boolean");
    return { kind: "enum", value: input };
  }
  const trimmed = input.trim();
  if (trimmed.length > numericPropertyInputLimit) throw Error("property.numeric-length");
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
  if (!Number.isFinite(value)) throw Error("property.real-range");
  if (value === 0 && /[1-9]/.test(normalized.split(/[eE]/, 1)[0]!)) throw Error("property.real-underflow");
  if (property.type === "IFCNORMALISEDRATIOMEASURE" && value === 1 && exceedsUnitRatio(normalized)) throw Error("property.normalized-ratio");
  const measureError = propertyMeasureError(property.type, value);
  if (measureError) throw Error(measureError);
  if (property.nonnegative && value < 0) throw Error("property.quantity-range");
  return ifcReal(value);
}

/** ✨ Parse the neutral scalar types supported by occurrence authoring. */
export function authoredPropertyValue(type: string, input: string, locale: "en" | "de") {
  switch (type) {
    case "IFCLABEL":
    case "IFCIDENTIFIER":
    case "IFCTEXT":
      return { type, value: input } as const;
    case "IFCINTEGER": {
      const parsed = editPropertyScalar({ type, kind: "integer" }, input, locale);
      if (parsed.kind === "integer") return { type, value: parsed.value } as const;
      break;
    }
    case "IFCREAL":
      return { type, value: ifcNumber(editPropertyScalar({ type, kind: "real" }, input, locale)) } as const;
    case "IFCLOGICAL":
      if (input === "T" || input === "F" || input === "U") return { type, value: input } as const;
      throw new Error("property.boolean");
    case "IFCBOOLEAN": {
      const parsed = editPropertyScalar({ type, kind: "boolean" }, input, locale);
      if (parsed.kind === "enum") return { type, value: parsed.value === "T" } as const;
      break;
    }
  }
  throw new Error("property.type");
}

/** 🗂 Read scalar properties and quantities, proving exclusive occurrence ownership before editing. */
export async function inspectScalarProperties(snapshot: IfcSnapshot, product: bigint, control: IfcIoControl): Promise<ScalarProperty[]> {
  const byId = new Map<bigint, IfcEntity>();
  const relationships = new Map<bigint, { owner: bigint; shared: boolean; typeOwner?: bigint }>();
  let typeOwner: bigint | null | undefined;
  let project: IfcEntity | null | undefined;
  let scanned = 0;
  for (const entity of snapshot.entities) {
    byId.set(entity.id, entity);
    if (entity.name === "IFCPROJECT") project = project === undefined ? entity : null;
    if (++scanned % 1024 === 0) await ifcCheckpoint(control, "property-entities", scanned, snapshot.entities.length);
    const inherited = entity.name === "IFCRELDEFINESBYTYPE";
    if ((!inherited && entity.name !== "IFCRELDEFINESBYPROPERTIES") || entity.complex?.length) continue;
    const target = declaredField(entity, inherited ? "RELATINGTYPE" : "RELATINGPROPERTYDEFINITION").value;
    const related = declaredField(entity, "RELATEDOBJECTS").value;
    if (related?.kind !== "aggregate" || (!inherited && target?.kind !== "reference")) continue;
    let count = 0, valid = true;
    for (const reference of related.value) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "property-relationships", scanned, 0);
      if (reference.kind !== "reference") valid = false;
      else if (reference.value === product) count++;
    }
    if (!count) continue;
    if (inherited) {
      typeOwner = typeOwner === undefined && valid && count === 1 && target?.kind === "reference" ? target.value : null;
    } else if (valid && target?.kind === "reference") {
      relationships.set(target.value, { owner: entity.id, shared: relationships.has(target.value) || related.value.length !== 1 });
    }
  }
  const selected = byId.get(product);
  const type = selected && ifcIsSubtype(selected.name, "IFCTYPEOBJECT") ? selected
    : typeof typeOwner === "bigint" ? byId.get(typeOwner) : undefined;
  if (type && !type.complex?.length && ifcIsSubtype(type.name, "IFCTYPEOBJECT")) {
    const sets = declaredField(type, "HASPROPERTYSETS").value;
    if (sets?.kind === "aggregate") {
      for (const set of sets.value) {
        if (++scanned % 1024 === 0) await ifcCheckpoint(control, "property-type-sets", scanned, 0);
        if (set.kind === "reference" && !relationships.has(set.value)) {
          relationships.set(set.value, { owner: type.id, shared: true, typeOwner: type.id });
        }
      }
    }
  }
  const owners = new Map<bigint, { expected: bigint; count: number; shared: boolean }>();
  const properties = new Map<bigint, ScalarProperty>();
  for (const [setId, relationship] of relationships) {
    const set = byId.get(setId);
    if (!set || (set.name !== "IFCPROPERTYSET" && set.name !== "IFCELEMENTQUANTITY") || set.complex?.length) continue;
    const quantity = set.name === "IFCELEMENTQUANTITY";
    const setName = text(declaredField(set, "NAME").value) ?? "#" + setId;
    const members = declaredField(set, quantity ? "QUANTITIES" : "HASPROPERTIES").value;
    if (members?.kind !== "aggregate") continue;
    owners.set(setId, { expected: relationship.owner, count: 0, shared: relationship.shared });
    for (const reference of members.value) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "property-members", scanned, 0);
      if (reference.kind !== "reference" || properties.has(reference.value)) continue;
      const property = byId.get(reference.value);
      if (!property || property.complex?.length) continue;
      const name = text(declaredField(property, "NAME").value);
      const scalar = occurrenceScalar(property, quantity);
      if (name === undefined || !scalar) continue;
      const value = propertyScalar(scalar.kind, scalar.value, scalar.type);
      if (value === undefined) continue;
      const unit = declaredField(property, "UNIT").value;
      if (unit?.kind !== "unset" && unit?.kind !== "reference") continue;
      owners.set(property.id, { expected: set.id, count: 0, shared: false });
      properties.set(property.id, { id: property.id, index: scalar.index, setId, setName, name, type: scalar.type, kind: scalar.kind, value,
        unit: unit.kind === "reference" ? unit.value : undefined, shared: relationship.shared, typeOwner: relationship.typeOwner, quantity,
        formula: "formula" in scalar ? scalar.formula : undefined, nonnegative: "nonnegative" in scalar ? scalar.nonnegative : undefined });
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
  for (const row of properties.values()) {
    if (result.length % 1024 === 0) await ifcCheckpoint(control, "property-results", result.length, properties.size);
    const owner = owners.get(row.id)!, set = owners.get(row.setId)!;
    const measure = ifcRealPropertyUnits.get(row.type);
    const unitLabel = row.unit === undefined ? (measure ? projectUnits.get(measure) : undefined) : ifcUnitLabel(byId.get(row.unit), byId);
    result.push({ ...row, unitLabel, shared: owner.shared || owner.count !== 1 || set.shared || set.count !== 1 });
  }
  return result;
}

export function refreshPropertyNominal(property: ScalarProperty, nominal: IfcValue): void {
 if (property.quantity) return;
 if (nominal.kind === "unset") { property.kind = "unset"; property.type = ""; property.value = ""; return; }
 if (nominal.kind !== "typedValue" || nominal.value.items.length !== 1) return;
 const type = nominal.value.name, kind = propertyKinds.get(type) ?? (ifcRealPropertyUnits.has(type) ? "real" : undefined);
 if (!kind) return;
 const value = propertyScalar(kind, nominal.value.items[0], type);
 if (value !== undefined) { property.kind = kind; property.type = type; property.value = value; }
}

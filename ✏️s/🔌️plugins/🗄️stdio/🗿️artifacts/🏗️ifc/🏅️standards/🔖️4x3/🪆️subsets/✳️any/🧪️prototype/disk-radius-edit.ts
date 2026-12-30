/** ⚪ Prove one directly owned, untrimmed straight swept disk before editing its outer radius. */
import { ifcIsSubtype } from "../🧬️schema/📚️catalog/🟦️.ts";
import type { IfcEntity, IfcSnapshot, IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import type { IfcDiff } from "../🧬️schema/🔺️diff/🟦️.ts";
import { ifcCheckpoint, ifcNumber, ifcReal, type IfcIoControl } from "../🚪️io/step.ts";
import { declaredField, entityValues } from "./model-fields.ts";

export interface IfcDiskRadiusEdit { readonly product: bigint; readonly item: bigint; readonly directrix: bigint; readonly index: number; readonly radius: number; readonly inner: number | null }
const reference = (value: IfcValue | undefined) => value?.kind === "reference" ? value.value : undefined;
const aggregate = (value: IfcValue | undefined) => value?.kind === "aggregate" ? value.value : [];
const field = (entity: IfcEntity | undefined, name: string) => entity ? declaredField(entity, name).value : undefined;
const number = (value: IfcValue | undefined) => value?.kind === "real" || value?.kind === "integer" ? ifcNumber(value) : NaN;

export async function inspectDiskRadius(snapshot: IfcSnapshot, productId: bigint, renderedItem: bigint, control: IfcIoControl = {}): Promise<IfcDiskRadiusEdit | undefined> {
  if (snapshot.entities.length > 200000) return;
  const entries = new Map<bigint, IfcEntity>();
  for (const [i, entity] of snapshot.entities.entries()) { if (i % 1024 === 0) await ifcCheckpoint(control, "disk-radius-entities", i, snapshot.entities.length); if (entries.has(entity.id)) return; entries.set(entity.id, entity); }
  const direct = (value: IfcValue | undefined, name: string) => { const id = reference(value), e = id === undefined ? undefined : entries.get(id); return e?.name === name && !e.complex?.length ? e : undefined; };
  const only = (value: IfcValue | undefined) => { const list = aggregate(value); return list.length === 1 ? list[0] : undefined; };
  const product = entries.get(productId);
  if (!product || product.complex?.length || !ifcIsSubtype(product.name, "IFCPRODUCT")) return;
  const shape = direct(field(product, "REPRESENTATION"), "IFCPRODUCTDEFINITIONSHAPE");
  const representation = direct(only(field(shape, "REPRESENTATIONS")), "IFCSHAPEREPRESENTATION");
  const item = direct(only(field(representation, "ITEMS")), "IFCSWEPTDISKSOLID");
  if (!shape || !representation || !item || item.id !== renderedItem) return;
  const label = field(representation, "REPRESENTATIONIDENTIFIER");
  if (label?.kind !== "string" || label.value.toUpperCase() !== "BODY") return;
  if (field(item, "STARTPARAM")?.kind !== "unset" || field(item, "ENDPARAM")?.kind !== "unset") return;
  const radiusField = declaredField(item, "RADIUS"), radius = number(radiusField.value), innerField = field(item, "INNERRADIUS");
  const inner = innerField?.kind === "unset" ? null : number(innerField);
  if (radiusField.index < 0 || radiusField.value?.kind !== "real" || !Number.isFinite(radius) || radius <= 0 || (inner !== null && (!Number.isFinite(inner) || inner <= 0 || inner >= radius))) return;
  const directrix = direct(field(item, "DIRECTRIX"), "IFCPOLYLINE"), points = aggregate(field(directrix, "POINTS"));
  if (!directrix || points.length !== 2) return;
  const xyz = (v: IfcValue | undefined) => { const point = direct(v, "IFCCARTESIANPOINT"), coords = aggregate(field(point, "COORDINATES")); if (coords.length !== 3) return; const values = coords.map(number); return values.every(Number.isFinite) ? values : undefined; };
  const a = xyz(points[0]), b = xyz(points[1]);
  if (!a || !b || !Number.isFinite(Math.hypot(b[0]! - a[0]!, b[1]! - a[1]!, b[2]! - a[2]!)) || Math.hypot(b[0]! - a[0]!, b[1]! - a[1]!, b[2]! - a[2]!) <= 0) return;
  const owners = new Map<bigint, bigint>([[shape.id, product.id], [representation.id, shape.id], [item.id, representation.id]]), seen = new Set<bigint>();
  let work = 0;
  for (const entity of snapshot.entities) for (const value of entityValues(entity)) {
    if (++work > 4000000) return;
    if (work % 1024 === 0) await ifcCheckpoint(control, "disk-radius-owners", work, 0);
    if (value.kind !== "reference" || !owners.has(value.value)) continue;
    if (owners.get(value.value) !== entity.id || seen.has(value.value)) return;
    seen.add(value.value);
  }
  control.signal?.throwIfAborted(); if (seen.size !== owners.size) return;
  return { product: productId, item: item.id, directrix: directrix.id, index: radiusField.index, radius, inner };
}

/** 🔁 Change only the owned radius in one native history transaction. */
export function diskRadiusDiff(proof: IfcDiskRadiusEdit, radius: number): IfcDiff {
  if (!Number.isFinite(radius) || radius <= 0 || proof.inner !== null && radius <= proof.inner) throw Error("disk.radius-range");
  return { entities: { modified: radius === proof.radius ? [] : [{ id: proof.item, diff: { args: { modified: [{ index: proof.index, value: ifcReal(radius) }] } } }] } };
}

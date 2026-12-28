import { ifcIsSubtype, type IfcTypeExpression } from "../🧬️schema/📚️catalog/🟦️.ts";
import type { Ifc4x3Mutation } from "../🧬️schema/🧬️mutations/🟦️.ts";
import type { IfcDiff } from "../🧬️schema/🔺️diff/🟦️.ts";
import type { IfcEntity, IfcSnapshot, IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { ifcCheckpoint, ifcNumber, type IfcIoControl } from "../🚪️io/step.ts";
import { declaredField, entityValues } from "./model-fields.ts";

type Coordinates = [number, number, number];
type PlacementCopy = {
  nextId: bigint; baseSize: number; owner: bigint; index: number;
  axis?: { entity: IfcEntity; location: number };
};
export type LocalPlacement = {
  product: bigint; point: bigint; index: number; domain: IfcTypeExpression;
  coordinates: Coordinates; copy?: PlacementCopy;
};

function reference(value: IfcValue | undefined): bigint | undefined {
  return value?.kind === "reference" ? value.value : undefined;
}

/** 🧭 Read a three-dimensional IFC Cartesian point in the model's declared units. */
export function placementCoordinates(value: IfcValue | undefined): Coordinates | undefined {
  if (value?.kind !== "aggregate" || value.value.length !== 3) return undefined;
  const coordinates = value.value.map(item => item.kind === "integer" || item.kind === "real" ? ifcNumber(item) : NaN);
  if (coordinates.every(Number.isFinite)) return [coordinates[0]!, coordinates[1]!, coordinates[2]!];
}

function dependsOnProduct(entity: IfcEntity, product: bigint): boolean {
  if (ifcIsSubtype(entity.name, "IFCRELCONNECTSELEMENTS") || entity.name === "IFCRELCONNECTSPORTTOELEMENT") return true;
  if (!ifcIsSubtype(entity.name, "IFCRELDECOMPOSES")) return false;
  return ["RELATINGOBJECT", "RELATINGELEMENT", "RELATINGBUILDINGELEMENT", "RELATINGOPENINGELEMENT"]
    .some(field => reference(declaredField(entity, field).value) === product);
}

/** 📍 Resolve the exclusive local placement of one product without moving dependent occurrences. */
export async function inspectLocalPlacement(snapshot: IfcSnapshot, productId: bigint, control: IfcIoControl): Promise<LocalPlacement | undefined> {
  const byId = new Map<bigint, IfcEntity>();
  let maximum = 0n;
  for (const [index, entity] of snapshot.entities.entries()) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "placement-entities", index, snapshot.entities.length);
    byId.set(entity.id, entity);
    if (entity.id > maximum) maximum = entity.id;
  }
  const product = byId.get(productId);
  if (!product || product.complex?.length || !ifcIsSubtype(product.name, "IFCPRODUCT")) return undefined;
  const local = byId.get(reference(declaredField(product, "OBJECTPLACEMENT").value) ?? 0n);
  if (!local || local.name !== "IFCLOCALPLACEMENT" || local.complex?.length) return undefined;
  const relative = declaredField(local, "RELATIVEPLACEMENT");
  const axis = byId.get(reference(relative.value) ?? 0n);
  if (!axis || axis.name !== "IFCAXIS2PLACEMENT3D" || axis.complex?.length) return undefined;
  const location = declaredField(axis, "LOCATION");
  const point = byId.get(reference(location.value) ?? 0n);
  if (!point || point.name !== "IFCCARTESIANPOINT" || point.complex?.length) return undefined;
  const field = declaredField(point, "COORDINATES");
  const coordinates = placementCoordinates(field.value);
  if (!coordinates || !field.domain) return undefined;
  const owners = new Map([[local.id, productId], [axis.id, local.id], [point.id, axis.id]]);
  const seen = new Set<bigint>(), shared = new Set<bigint>();
  let scanned = 0;
  for (const record of snapshot.entities) {
    for (const value of entityValues(record)) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "placement-references", scanned, 0);
      if (value.kind !== "reference") continue;
      if (value.value === productId && record.name.startsWith("IFCREL") && dependsOnProduct(record, productId)) return undefined;
      const owner = owners.get(value.value);
      if (owner === undefined) continue;
      if (owner !== record.id || seen.has(value.value)) shared.add(value.value);
      else seen.add(value.value);
    }
  }
  if (seen.size !== owners.size || shared.has(local.id)) return undefined;
  const copyAxis = shared.has(axis.id);
  const copy = copyAxis ? { nextId: maximum + 1n, baseSize: snapshot.entities.length, owner: local.id, index: relative.index,
    axis: { entity: axis, location: location.index } }
    : shared.has(point.id) ? { nextId: maximum + 1n, baseSize: snapshot.entities.length, owner: axis.id, index: location.index } : undefined;
  if (copy && copy.nextId + (copyAxis ? 1n : 0n) > 18446744073709551615n) return undefined;
  control.signal?.throwIfAborted();
  return { product: productId, point: point.id, index: field.index, domain: field.domain, coordinates, copy };
}

/** 🧬 Change owned coordinates or redirect one owner's placement to a private copy. */
export function localPlacementMutation(target: LocalPlacement, value: IfcValue): Ifc4x3Mutation {
  const copy = target.copy;
  if (!copy) return { mutation: "setEntityValue", id: target.point, index: target.index, path: [], value };
  const added: NonNullable<NonNullable<IfcDiff["entities"]>["added"]> = [{
    index: copy.baseSize, entity: { id: copy.nextId, name: "IFCCARTESIANPOINT", args: [value], complex: [] },
  }];
  let replacement = copy.nextId;
  if (copy.axis) {
    const args = [...copy.axis.entity.args];
    args[copy.axis.location] = { kind: "reference", value: copy.nextId };
    replacement++;
    added.push({ index: copy.baseSize + 1, entity: { ...copy.axis.entity, id: replacement, args } });
  }
  const modified = [{ id: copy.owner, diff: { args: { modified: [{ index: copy.index, value: { kind: "reference" as const, value: replacement } }] } } }];
  return { mutation: "applyDiff", diff: { entities: { added, modified } } };
}

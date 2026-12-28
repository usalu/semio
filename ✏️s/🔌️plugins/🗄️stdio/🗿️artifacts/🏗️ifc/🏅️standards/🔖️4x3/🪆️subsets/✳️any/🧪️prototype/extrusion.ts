import { ifcIsSubtype, type IfcTypeExpression } from "../🧬️schema/📚️catalog/🟦️.ts";
import type { IfcEntity, IfcSnapshot, IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { ifcCheckpoint, ifcNumber, type IfcIoControl } from "../🚪️io/step.ts";
import { declaredField, entityValues } from "./model-fields.ts";

export type ExtrusionDepth = { product: bigint; item: bigint; index: number; domain: IfcTypeExpression; value: number };

function oneReference(value: IfcValue | undefined, aggregate = false): bigint | undefined {
  const child = aggregate ? (value?.kind === "aggregate" && value.value.length === 1 ? value.value[0] : undefined) : value;
  return child?.kind === "reference" ? child.value : undefined;
}

/** 📐 Prove the selected product owns a single direct extrusion before exposing its depth. */
export async function inspectExtrusionDepth(snapshot: IfcSnapshot, productId: bigint, renderedItem: bigint, control: IfcIoControl): Promise<ExtrusionDepth | undefined> {
  const byId = new Map<bigint, IfcEntity>();
  for (const [index, entity] of snapshot.entities.entries()) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "extrusion-entities", index, snapshot.entities.length);
    byId.set(entity.id, entity);
  }
  const product = byId.get(productId);
  if (!product || product.complex?.length || !ifcIsSubtype(product.name, "IFCPRODUCT")) return undefined;
  const shape = byId.get(oneReference(declaredField(product, "REPRESENTATION").value) ?? 0n);
  if (!shape || shape.name !== "IFCPRODUCTDEFINITIONSHAPE" || shape.complex?.length) return undefined;
  const representation = byId.get(oneReference(declaredField(shape, "REPRESENTATIONS").value, true) ?? 0n);
  if (!representation || representation.name !== "IFCSHAPEREPRESENTATION" || representation.complex?.length) return undefined;
  const itemId = oneReference(declaredField(representation, "ITEMS").value, true);
  if (itemId !== renderedItem) return undefined;
  const item = byId.get(itemId);
  if (!item || item.name !== "IFCEXTRUDEDAREASOLID" || item.complex?.length) return undefined;
  const depth = declaredField(item, "DEPTH");
  if (depth.value?.kind !== "real" || !depth.domain || ifcNumber(depth.value) <= 0) return undefined;
  const owners = new Map([[shape.id, product.id], [representation.id, shape.id], [item.id, representation.id]]);
  const seen = new Set<bigint>();
  let scanned = 0;
  for (const record of snapshot.entities) {
    for (const value of entityValues(record)) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "extrusion-references", scanned, 0);
      if (value.kind !== "reference") continue;
      const owner = owners.get(value.value);
      if (owner === undefined) continue;
      if (owner !== record.id || seen.has(value.value)) return undefined;
      seen.add(value.value);
    }
  }
  if (seen.size !== owners.size) return undefined;
  control.signal?.throwIfAborted();
  return { product: productId, item: item.id, index: depth.index, domain: depth.domain, value: ifcNumber(depth.value) };
}

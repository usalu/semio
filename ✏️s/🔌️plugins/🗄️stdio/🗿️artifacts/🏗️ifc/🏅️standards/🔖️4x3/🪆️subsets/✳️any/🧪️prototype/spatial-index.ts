import { ifcIsSubtype } from "../🧬️schema/📚️catalog/🟦️.ts";
import type { IfcSnapshot } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { ifcCheckpoint, type IfcIoControl } from "../🚪️io/control.ts";
import { declaredField } from "./model-fields.ts";

type Association = { parent: string; relationship: bigint; priority: number };
export type SpatialIndex = { parentById: ReadonlyMap<string, string>; childrenById: ReadonlyMap<string, readonly string[]> };

const relations = new Map([
  ["IFCRELAGGREGATES", { parent: "RELATINGOBJECT", children: "RELATEDOBJECTS", priority: 2 }],
  ["IFCRELNESTS", { parent: "RELATINGOBJECT", children: "RELATEDOBJECTS", priority: 2 }],
  ["IFCRELCONTAINEDINSPATIALSTRUCTURE", { parent: "RELATINGSTRUCTURE", children: "RELATEDELEMENTS", priority: 1 }],
]);

/** 🗂️ Build a bounded, cycle-safe navigation index from authored IFC relationships. */
export async function inspectSpatialIndex(snapshot: IfcSnapshot, control: IfcIoControl): Promise<SpatialIndex> {
  const nodes = new Set<string>();
  const typeCache = new Map<string, boolean>();
  for (const [index, entity] of snapshot.entities.entries()) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "spatial-entities", index, snapshot.entities.length);
    if (entity.complex?.length) continue;
    let include = typeCache.get(entity.name);
    if (include === undefined) {
      include = ifcIsSubtype(entity.name, "IFCCONTEXT") || ifcIsSubtype(entity.name, "IFCPRODUCT");
      typeCache.set(entity.name, include);
    }
    if (include) nodes.add(String(entity.id));
  }
  const relationships = new Map<string, Association>();
  let scanned = 0;
  for (const [index, entity] of snapshot.entities.entries()) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "spatial-relationships", index, snapshot.entities.length);
    const declaration = relations.get(entity.name);
    if (!declaration || entity.complex?.length) continue;
    const parentValue = declaredField(entity, declaration.parent).value;
    const children = declaredField(entity, declaration.children).value;
    if (parentValue?.kind !== "reference" || children?.kind !== "aggregate") continue;
    const parent = String(parentValue.value);
    if (!nodes.has(parent)) continue;
    for (const item of children.value) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "spatial-members", scanned, 0);
      if (item.kind !== "reference") continue;
      const child = String(item.value);
      if (child === parent || !nodes.has(child)) continue;
      const prior = relationships.get(child);
      if (prior && (prior.priority > declaration.priority || (prior.priority === declaration.priority && prior.relationship < entity.id))) continue;
      relationships.set(child, { parent, relationship: entity.id, priority: declaration.priority });
    }
  }
  const visited = new Map<string, number>();
  let path = 0;
  for (const id of nodes) {
    if (visited.has(id)) continue;
    path++;
    let child = id;
    while (!visited.has(child)) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "spatial-ancestry", visited.size, nodes.size);
      visited.set(child, path);
      const connection = relationships.get(child);
      if (!connection) break;
      if (visited.get(connection.parent) === path) {
        relationships.delete(child);
        break;
      }
      child = connection.parent;
    }
  }
  const parentById = new Map<string, string>();
  const childrenById = new Map<string, string[]>();
  for (const id of nodes) {
    if (++scanned % 1024 === 0) await ifcCheckpoint(control, "spatial-index", parentById.size, nodes.size);
    const parent = relationships.get(id)?.parent ?? "";
    parentById.set(id, parent);
    const siblings = childrenById.get(parent);
    if (siblings) siblings.push(id);
    else childrenById.set(parent, [id]);
  }
  control.signal?.throwIfAborted();
  return { parentById, childrenById };
}

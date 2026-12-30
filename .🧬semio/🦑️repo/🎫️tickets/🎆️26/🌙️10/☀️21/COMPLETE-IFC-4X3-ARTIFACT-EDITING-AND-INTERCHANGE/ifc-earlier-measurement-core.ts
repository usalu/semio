import {LengthUnitWork, DEFAULT_LENGTH_UNIT_LIMITS} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/📏️units/🟦️.ts";
import type {GeometryGraph} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/📖️graph/🟦️.ts";

export async function resolveEarlierMeasurement<V>(graph: GeometryGraph<V>, progress: (work: number) => void = () => {}, signal?: AbortSignal): Promise<number | undefined> {
 if (!Number.isSafeInteger(graph.length) || graph.length < 1 || graph.length > DEFAULT_LENGTH_UNIT_LIMITS.entities) return undefined;
 signal?.throwIfAborted();
 const source = graph.sourceIdentity(), length = graph.length, index = new Map<bigint, number>();
 let work = 0, project: bigint | undefined, unit: LengthUnitWork | undefined;
 const checkpoint = () => { signal?.throwIfAborted(); if (++work % 256 === 0) { progress(work); return new Promise<void>(resolve => setTimeout(resolve, 0)); } };
 try {
  for (let i = 0; i < length; i++) {
   const entity = graph.entity(i);
   if (!entity || entity.id <= 0n || index.has(entity.id)) return undefined;
   index.set(entity.id, i);
   if (entity.name === "IFCPROJECT") { if (project !== undefined || entity.constituentCount !== 1) return undefined; project = entity.id; }
   if (entity.name === "IFCMAPPEDITEM" || entity.name === "IFCREPRESENTATIONMAP") return undefined;
   { const pending = checkpoint(); if (pending) await pending; }
  }
  if (project === undefined || graph.sourceIdentity() !== source || graph.length !== length) return undefined;
  const root = graph.entity(index.get(project)!), contexts = graph.values.aggregate(root?.args[7]);
  if (!contexts || contexts.length !== 1) return undefined;
  const contextRoot = graph.values.reference(contexts[0]);
  if (contextRoot === undefined) return undefined;
  const rootIndex = index.get(contextRoot), contextEntity = rootIndex === undefined ? undefined : graph.entity(rootIndex);
  if (!contextEntity || contextEntity.name !== "IFCGEOMETRICREPRESENTATIONCONTEXT" || contextEntity.constituentCount !== 1) return undefined;
  for (let i = 0; i < length; i++) {
   const entity = graph.entity(i);
   if (!entity) return undefined;
   if (entity.name === "IFCSHAPEREPRESENTATION" || entity.name === "IFCSHAPEMODEL") {
    if (entity.constituentCount !== 1) return undefined;
    let id = graph.values.reference(entity.args[0]);
    const seen = new Set<bigint>();
    while (id !== contextRoot) {
     if (id === undefined || seen.has(id) || seen.size >= DEFAULT_LENGTH_UNIT_LIMITS.depth) return undefined;
     seen.add(id);
     const ordinal = index.get(id), context = ordinal === undefined ? undefined : graph.entity(ordinal);
     if (!context || context.constituentCount !== 1 || context.name !== "IFCGEOMETRICREPRESENTATIONSUBCONTEXT") return undefined;
     id = graph.values.reference(context.args[6]);
     { const pending = checkpoint(); if (pending) await pending; }
    }
   }
   { const pending = checkpoint(); if (pending) await pending; }
  }
  if (graph.sourceIdentity() !== source || graph.length !== length) return undefined;
  unit = new LengthUnitWork(project, 0n);
  for (;;) {
   signal?.throwIfAborted();
   const result = unit.advance(graph, 0n, 256);
   if (result.status === "resolved") return result.metresPerUnit;
   if (result.status !== "pending") return undefined;
   progress(work += 256);
   await new Promise<void>(resolve => setTimeout(resolve, 0));
  }
 } finally {
  if (unit) while (!unit.close(256)) await new Promise<void>(resolve => setTimeout(resolve, 0));
  while (index.size) { for (let i = 0; i < 256 && index.size; i++) index.delete(index.keys().next().value!); if (index.size) await new Promise<void>(resolve => setTimeout(resolve, 0)); }
 }
}

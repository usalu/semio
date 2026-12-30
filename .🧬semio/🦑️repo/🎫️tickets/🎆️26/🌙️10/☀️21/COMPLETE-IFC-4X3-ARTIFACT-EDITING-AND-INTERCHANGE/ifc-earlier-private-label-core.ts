export interface LabelGraph<V> {
 readonly standard: "IFC4" | "IFC2X3";
 readonly length: number;
 readonly values: { reference(value: V | undefined): bigint | undefined; text(value: V | undefined): string | undefined; aggregate(value: V | undefined): readonly V[] | undefined; typed(value: V | undefined): { name: string; items: readonly V[] } | undefined };
 sourceIdentity(): object;
 header(): { fileDescription: readonly V[]; fileName: readonly V[]; fileSchema: readonly V[] };
 entity(index: number): { id: bigint; name: string; args: readonly V[]; constituentCount: number } | undefined;
 constituent(index: number, part: number): { name: string; args: readonly V[] } | undefined;
}
export interface LabelCatalog {
 attributes(name: string): readonly { name: string; derived: boolean; typeExpr: { kind: string; name?: string; aggregate?: string; lower?: number | null; item?: { kind: string; name?: string } } }[] | undefined;
 subtype(actual: string, expected: string): boolean;
 selectAccepts(select: string, actual: string): boolean;
 resolveType(expression: { kind: "named"; name: string; width: null; fixed: false }): { kind: string; name?: string; width?: number | null; fixed?: boolean } | undefined;
}
export interface LabelRequest { product: bigint; set: bigint; relation: bigint; property: bigint; revision: string }

/** 🏷️ Accept only one bounded Unicode-scalar IfcLabel payload. */
export function validateLabelPayload(payload: unknown, standard?: "IFC4" | "IFC2X3"): string {
 if (!payload || typeof payload !== "object" || Object.getPrototypeOf(payload) !== Object.prototype || Reflect.ownKeys(payload).join() !== "value") throw Error("ifc.label.payload");
 const field = Object.getOwnPropertyDescriptor(payload, "value"); if (!field || !("value" in field) || !field.enumerable) throw Error("ifc.label.payload");
 const value = field.value;
 const maximum = standard === "IFC4" ? 255 : 32767;
 if (typeof value !== "string" || value.length > maximum * 2 || [...value].length > maximum) throw Error("ifc.label.length");
 for (const char of value) { const cp = char.codePointAt(0)!; if (cp >= 0xd800 && cp <= 0xdfff) throw Error("ifc.label.unicode"); }
 return value;
}

/** 🔒️ Prove exclusive source ownership under one borrowed revision; no mutation occurs. */
export async function provePrivateLabel<V>(graph: LabelGraph<V>, catalog: LabelCatalog, request: LabelRequest, revision: () => string, signal: AbortSignal, yieldControl: () => Promise<void>, progress: (work: number, limit: number) => void = () => {}): Promise<{ value: string; slot: number; index: number }> {
 const source = graph.sourceIdentity(), length = graph.length;
 if (!Number.isSafeInteger(length) || length < 1 || length > 1_000_000 || !request.revision || [request.product, request.set, request.relation, request.property].some(id => typeof id !== "bigint" || id <= 0n) || new Set([request.product, request.set, request.relation, request.property]).size !== 4) throw Error("ifc.label.request");
 const check = () => { signal.throwIfAborted(); if (revision() !== request.revision || graph.sourceIdentity() !== source || graph.length !== length) throw Error("ifc.label.stale"); };
 const ids = new Map<bigint, number>(), wanted = new Map<bigint, ReturnType<LabelGraph<V>["entity"]>>(), incoming = new Map<bigint, { count: number; first?: bigint }>([[request.set, { count: 0 }], [request.property, { count: 0 }]]);
 let work = 0;
 const checkpoint = (): Promise<void> | undefined => { if (++work > 4_000_000) throw Error("ifc.label.limit"); if (work % 256 === 0) { check(); progress(work, 4_000_000); return yieldControl().then(check); } };
 check();
 const header = graph.header(), text = (value: V | undefined) => typeof graph.values.text(value) === "string";
 const strings = async (value: V | undefined) => { const items = graph.values.aggregate(value); if (!items || items.length < 1 || items.length > 65536) return false; for (const item of items) { if (!text(item)) return false; const pending = checkpoint(); if (pending) await pending; } return true; };
 if (!header || header.fileDescription.length !== 2 || !(await strings(header.fileDescription[0])) || !text(header.fileDescription[1]) || header.fileName.length !== 7 || ![0, 1, 4, 5, 6].every(index => text(header.fileName[index])) || !(await strings(header.fileName[2])) || !(await strings(header.fileName[3])) || header.fileSchema.length !== 1) throw Error("ifc.label.header");
 const schemas = graph.values.aggregate(header.fileSchema[0]); if (!schemas || schemas.length !== 1 || graph.values.text(schemas[0]) !== graph.standard) throw Error("ifc.label.header"); check();
 for (let i = 0; i < length; i++) {
  const entity = graph.entity(i); if (!entity || entity.id <= 0n || ids.has(entity.id) || !Number.isSafeInteger(entity.constituentCount) || entity.constituentCount < 1 || entity.constituentCount > 64) throw Error("ifc.label.identity");
  ids.set(entity.id, i); if ([request.product, request.set, request.relation, request.property].includes(entity.id)) wanted.set(entity.id, entity);
  for (let part = 0; part < entity.constituentCount; part++) {
   const constituent = graph.constituent(i, part); if (!constituent) throw Error("ifc.label.constituent");
   if (constituent.args.length > 65536) throw Error("ifc.label.limit");
   const stack: { value: V; depth: number }[] = constituent.args.map(value => ({ value, depth: 0 }));
   while (stack.length) {
    if (stack.length > 65536) throw Error("ifc.label.limit");
    const node = stack.pop()!; if (node.depth > 64) throw Error("ifc.label.limit");
    const ref = graph.values.reference(node.value); if (ref !== undefined && incoming.has(ref)) { const row = incoming.get(ref)!; row.count++; row.first ??= entity.id; }
    const nested = graph.values.aggregate(node.value) ?? graph.values.typed(node.value)?.items;
    if (nested) { if (nested.length + stack.length > 65536) throw Error("ifc.label.limit"); for (const value of nested) stack.push({ value, depth: node.depth + 1 }); }
    const pending = checkpoint(); if (pending) await pending;
   }
  }
  const pending = checkpoint(); if (pending) await pending;
 }
 check();
 const one = (id: bigint, type?: string) => { const entity = wanted.get(id); if (!entity || entity.constituentCount !== 1 || type && entity.name !== type) throw Error("ifc.label.owner"); return entity; };
 const product = one(request.product), set = one(request.set, "IFCPROPERTYSET"), relation = one(request.relation, "IFCRELDEFINESBYPROPERTIES"), property = one(request.property, "IFCPROPERTYSINGLEVALUE");
 if (!catalog.subtype(product.name, "IFCOBJECT") || catalog.subtype(product.name, "IFCTYPEOBJECT")) throw Error("ifc.label.occurrence");
 const slot = (entity: NonNullable<ReturnType<LabelGraph<V>["entity"]>>, name: string, type: string, aggregate = false) => { const fields = catalog.attributes(entity.name); if (!fields || fields.length !== entity.args.length) throw Error("ifc.label.declaration"); const positions = fields.flatMap((field, index) => field.name === name && !field.derived ? [index] : []); if (positions.length !== 1) throw Error("ifc.label.declaration"); const index = positions[0]!, expr = fields[index]!.typeExpr; if (aggregate ? expr.kind !== "aggregate" || expr.aggregate !== "SET" || expr.lower !== 1 || expr.item?.kind !== "named" || expr.item.name !== type : expr.kind !== "named" || expr.name !== type) throw Error("ifc.label.declaration"); return index; };
 const related = graph.values.aggregate(relation.args[slot(relation, "RelatedObjects", graph.standard === "IFC4" ? "IFCOBJECTDEFINITION" : "IFCOBJECT", true)]);
 if (!related || related.length !== 1 || graph.values.reference(related[0]) !== request.product || graph.values.reference(relation.args[slot(relation, "RelatingPropertyDefinition", graph.standard === "IFC4" ? "IFCPROPERTYSETDEFINITIONSELECT" : "IFCPROPERTYSETDEFINITION")]) !== request.set) throw Error("ifc.label.relation");
 const properties = graph.values.aggregate(set.args[slot(set, "HasProperties", "IFCPROPERTY", true)]);
 if (!properties || properties.length < 1 || properties.length > 65536) throw Error("ifc.label.set");
 const propertyIds = new Set<bigint>();
 for (const value of properties) { const id = graph.values.reference(value), index = id === undefined ? undefined : ids.get(id), entity = index === undefined ? undefined : graph.entity(index); if (id === undefined || propertyIds.has(id) || !entity || entity.constituentCount !== 1 || !catalog.subtype(entity.name, "IFCPROPERTY")) throw Error("ifc.label.set"); propertyIds.add(id); const pending = checkpoint(); if (pending) await pending; }
 if (!propertyIds.has(request.property)) throw Error("ifc.label.set");
 if (incoming.get(request.set)!.count !== 1 || incoming.get(request.set)!.first !== request.relation || incoming.get(request.property)!.count !== 1 || incoming.get(request.property)!.first !== request.set) throw Error("ifc.label.shared");
 const nominal = slot(property, "NominalValue", "IFCVALUE"), typed = graph.values.typed(property.args[nominal]);
 if (!typed || typed.name.toUpperCase() !== "IFCLABEL" || typed.items.length !== 1) throw Error("ifc.label.type");
 const domain = catalog.resolveType({ kind: "named", name: "IFCLABEL", width: null, fixed: false });
 if (!catalog.selectAccepts("IFCVALUE", "IFCLABEL") || domain?.kind !== "named" || domain.name !== "STRING" || domain.width !== (graph.standard === "IFC4" ? 255 : null)) throw Error("ifc.label.domain");
 const value = graph.values.text(typed.items[0]); if (value === undefined) throw Error("ifc.label.type");
 validateLabelPayload({ value }, graph.standard); check(); return { value, slot: nominal, index: ids.get(request.property)! };
}

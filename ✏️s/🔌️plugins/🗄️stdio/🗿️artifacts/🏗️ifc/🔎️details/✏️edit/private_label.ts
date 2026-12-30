export const IFC4_LABEL_MAX_CODE_UNITS=255*2;
export const IFC_LABEL_MAX_CODE_UNITS=32767*2;
export interface LabelGraph<V> {
 readonly standard: "IFC4" | "IFC2X3";
 readonly length: number;
 readonly values: { reference(value: V | undefined): bigint | undefined; text(value: V | undefined): string | undefined; aggregate(value: V | undefined): readonly V[] | undefined; typed(value: V | undefined): { name: string; items: readonly V[] } | undefined; enumeration(value: V | undefined): string | undefined; integer(value: V | undefined): bigint | undefined };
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
async function provePrivateValue<V>(graph: LabelGraph<V>, catalog: LabelCatalog, request: LabelRequest, revision: () => string, signal: AbortSignal, yieldControl: () => Promise<void>, progress: (work: number, limit: number) => void, expected: "IFCLABEL" | "IFCBOOLEAN" | "IFCINTEGER" | "IFCTEXT"): Promise<{ value: string; slot: number; index: number }> {
 const source = graph.sourceIdentity(), length = graph.length;
 if (!Number.isSafeInteger(length) || length < 1 || length > 1_000_000 || !request.revision || [request.product, request.set, request.relation, request.property].some(id => typeof id !== "bigint" || id <= 0n) || new Set([request.product, request.set, request.relation, request.property]).size !== 4) throw Error("ifc.label.request");
 const check = () => { signal.throwIfAborted(); if (revision() !== request.revision || graph.sourceIdentity() !== source || graph.length !== length) throw Error("ifc.label.stale"); };
 check(); if(length>131072)throw Error("ifc.label.capacity"); let capacity = 1; while (capacity < length * 2) capacity *= 2;
 const words = new Uint32Array(capacity * 3), mask = capacity - 1;
 const locate = (id:bigint):{offset:number;found:boolean} => {
  if (typeof id !== "bigint" || id < 1n || id > 18446744073709551615n) throw Error("ifc.label.identity");
  const lo=Number(id & 0xffffffffn), hi=Number(id >> 32n); let slot=Math.imul(lo ^ hi,0x9e3779b1) & mask;
  for(let n=0;n<128;n++,slot=(slot+1)&mask){const offset=slot*3, entry=words[offset+2]!;if(!entry)return {offset,found:false};if(words[offset]===lo&&words[offset+1]===hi)return {offset,found:true};}
  throw Error("ifc.label.capacity");
 };
 const ids = { put(id:bigint,index:number){const row=locate(id);if(row.found)return false;words[row.offset]=Number(id&0xffffffffn);words[row.offset+1]=Number(id>>32n);words[row.offset+2]=index+1;return true;},get(id:bigint){const row=locate(id);return row.found?words[row.offset+2]!-1:undefined;} }, wanted = new Map<bigint, ReturnType<LabelGraph<V>["entity"]>>(), incoming = new Map<bigint, { count: number; first?: bigint }>([[request.set, { count: 0 }], [request.property, { count: 0 }]]);
 let work = 0;
 const checkpoint = (): Promise<void> | undefined => { if (++work > 4_000_000) throw Error("ifc.label.limit"); if (work % 256 === 0) { check(); progress(work, 4_000_000); return yieldControl().then(check); } };
 check();
 const header = graph.header(), text = (value: V | undefined) => typeof graph.values.text(value) === "string";
 const strings = async (value: V | undefined) => { const items = graph.values.aggregate(value); if (!items || items.length < 1 || items.length > 65536) return false; for (const item of items) { if (!text(item)) return false; const pending = checkpoint(); if (pending) await pending; } return true; };
 if (!header || header.fileDescription.length !== 2 || !(await strings(header.fileDescription[0])) || !text(header.fileDescription[1]) || header.fileName.length !== 7 || ![0, 1, 4, 5, 6].every(index => text(header.fileName[index])) || !(await strings(header.fileName[2])) || !(await strings(header.fileName[3])) || header.fileSchema.length !== 1) throw Error("ifc.label.header");
 const schemas = graph.values.aggregate(header.fileSchema[0]); if (!schemas || schemas.length !== 1 || graph.values.text(schemas[0]) !== graph.standard) throw Error("ifc.label.header"); check();
 for (let i = 0; i < length; i++) {
  const entity = graph.entity(i); if (!entity || !ids.put(entity.id,i) || !Number.isSafeInteger(entity.constituentCount) || entity.constituentCount < 1 || entity.constituentCount > 64) throw Error("ifc.label.identity");
  if ([request.product, request.set, request.relation, request.property].includes(entity.id)) wanted.set(entity.id, entity);
  for (let part = 0; part < entity.constituentCount; part++) {
   const constituent = graph.constituent(i, part); if (!constituent) throw Error("ifc.label.constituent");
   if (constituent.args.length > 65536) throw Error("ifc.label.limit");
   const stack: { items: readonly V[]; at: number; depth: number }[] = [{items:constituent.args,at:0,depth:0}];
   while (stack.length) {
    const frame=stack[stack.length-1]!;if(frame.at===frame.items.length){stack.pop();continue;}
    const value=frame.items[frame.at++]!,depth=frame.depth;if(depth>64)throw Error("ifc.label.limit");
    const ref=graph.values.reference(value);if(ref!==undefined&&incoming.has(ref)){const row=incoming.get(ref)!;row.count++;row.first??=entity.id;}
    const nested=graph.values.aggregate(value)??graph.values.typed(value)?.items;
    if(nested){if(nested.length>65536||nested.length>0&&depth===64)throw Error("ifc.label.limit");if(nested.length)stack.push({items:nested,at:0,depth:depth+1});}
    const pending=checkpoint();if(pending)await pending;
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
  const membership = new Uint8Array(Math.ceil(length/8)); let found=false;
  for (const value of properties) { const id=graph.values.reference(value), index=id===undefined?undefined:ids.get(id), entity=index===undefined?undefined:graph.entity(index); if(id===undefined||index===undefined||!entity||entity.constituentCount!==1||!catalog.subtype(entity.name,"IFCPROPERTY"))throw Error("ifc.label.set"); const byte=index>>>3,bit=1<<(index&7);if(membership[byte]!&bit)throw Error("ifc.label.set");membership[byte]=membership[byte]!|bit;if(id===request.property)found=true;const pending=checkpoint();if(pending)await pending; }
  if(!found)throw Error("ifc.label.set");
 if (incoming.get(request.set)!.count !== 1 || incoming.get(request.set)!.first !== request.relation || incoming.get(request.property)!.count !== 1 || incoming.get(request.property)!.first !== request.set) throw Error("ifc.label.shared");
 const nominal = slot(property, "NominalValue", "IFCVALUE"), typed = graph.values.typed(property.args[nominal]);
 if(!typed || typed.name.length>64 || typed.name.toUpperCase()!==expected || typed.items.length!==1)throw Error("ifc.label.type");
 const domain=catalog.resolveType({kind:"named",name:expected,width:null,fixed:false});const primitive=(expected==="IFCLABEL"||expected==="IFCTEXT")?"STRING":expected==="IFCBOOLEAN"?"BOOLEAN":"INTEGER";
 if(!catalog.selectAccepts("IFCVALUE",expected)||domain?.kind!=="named"||domain.name!==primitive||domain.width!==(expected==="IFCLABEL"?(graph.standard==="IFC4"?255:null):null))throw Error("ifc.label.domain");
 let value:string;if(expected==="IFCLABEL"||expected==="IFCTEXT"){const text=graph.values.text(typed.items[0]);if(text===undefined)throw Error("ifc.label.type");if(expected==="IFCLABEL")validateLabelPayload({value:text},graph.standard);else validatePrivateScalar({kind:"text",value:text});value=text;}else if(expected==="IFCBOOLEAN"){const e=graph.values.enumeration(typed.items[0]);if(e!=="T"&&e!=="F")throw Error("ifc.scalar.type");value=e;}else{const n=graph.values.integer(typed.items[0]);if(n===undefined||n < -9223372036854775808n||n>9223372036854775807n)throw Error("ifc.scalar.type");value=n.toString();}
 check();return {value,slot:nominal,index:ids.get(request.property)!};
}
export async function provePrivateLabel<V>(graph:LabelGraph<V>,catalog:LabelCatalog,request:LabelRequest,revision:()=>string,signal:AbortSignal,yieldControl:()=>Promise<void>,progress:(work:number,limit:number)=>void=()=>{}){return await provePrivateValue(graph,catalog,request,revision,signal,yieldControl,progress,"IFCLABEL");}
export async function provePrivateScalar<V>(graph:LabelGraph<V>,catalog:LabelCatalog,request:LabelRequest,revision:()=>string,signal:AbortSignal,yieldControl:()=>Promise<void>,expected:"IFCBOOLEAN"|"IFCINTEGER"|"IFCTEXT",progress:(work:number,limit:number)=>void=()=>{}){const proof=await provePrivateValue(graph,catalog,request,revision,signal,yieldControl,progress,expected);return {...proof,value:expected==="IFCBOOLEAN"?{kind:"boolean" as const,value:proof.value==="T"}:expected==="IFCTEXT"?{kind:"text" as const,value:proof.value}:{kind:"integer" as const,value:proof.value}};}
export type PrivateScalarValue={kind:"boolean";value:boolean}|{kind:"integer";value:string}|{kind:"text";value:string};
export function validatePrivateScalar(input:unknown):PrivateScalarValue{if(!input||typeof input!=="object"||Object.getPrototypeOf(input)!==Object.prototype)throw Error("ifc.scalar.input");const keys=Reflect.ownKeys(input),fields=Object.getOwnPropertyDescriptors(input);if(keys.length!==2||!keys.includes("kind")||!keys.includes("value")||!["kind","value"].every(key=>fields[key]?.enumerable&&"value" in fields[key]!))throw Error("ifc.scalar.input");const kind=fields.kind!.value,value=fields.value!.value;if(kind==="boolean"&&typeof value==="boolean")return{kind,value};if(kind==="text"&&typeof value==="string"){if(value.length>32767)throw Error("ifc.text.length");if(!value.isWellFormed())throw Error("ifc.text.unicode");return{kind,value};}if(kind!=="integer"||typeof value!=="string"||value.length>20||!/^(?:0|-[1-9][0-9]*|[1-9][0-9]*)$/u.test(value))throw Error("ifc.scalar.input");const integer=BigInt(value);if(integer< -9223372036854775808n||integer>9223372036854775807n)throw Error("ifc.scalar.range");return{kind,value};}


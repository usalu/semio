import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { createHash } from "node:crypto";
import { plugin } from "bun";
export const core=resolve(import.meta.dirname,"ifc-earlier-private-label-core.ts");
const original=readFileSync(core,"utf8"),hash=(value:string)=>createHash("sha256").update(value).digest("hex");
if(hash(original)!=="c8b473cb900d9954509b3b8bd846d735e1444ce73e62239f864bff78c4cc31eb")throw Error("bounded core preimage changed");
const change=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("bounded core anchor");return s.replace(a,b);};
let source=change(original,` const ids = new Map<bigint, number>(), wanted`,` check(); if(length>131072)throw Error("ifc.label.capacity"); let capacity = 1; while (capacity < length * 2) capacity *= 2;
 const words = new Uint32Array(capacity * 3), mask = capacity - 1;
 const locate = (id:bigint):{offset:number;found:boolean} => {
  if (typeof id !== "bigint" || id < 1n || id > 18446744073709551615n) throw Error("ifc.label.identity");
  const lo=Number(id & 0xffffffffn), hi=Number(id >> 32n); let slot=Math.imul(lo ^ hi,0x9e3779b1) & mask;
  for(let n=0;n<128;n++,slot=(slot+1)&mask){const offset=slot*3, entry=words[offset+2]!;if(!entry)return {offset,found:false};if(words[offset]===lo&&words[offset+1]===hi)return {offset,found:true};}
  throw Error("ifc.label.capacity");
 };
 const ids = { put(id:bigint,index:number){const row=locate(id);if(row.found)return false;words[row.offset]=Number(id&0xffffffffn);words[row.offset+1]=Number(id>>32n);words[row.offset+2]=index+1;return true;},get(id:bigint){const row=locate(id);return row.found?words[row.offset+2]!-1:undefined;} }, wanted`);
source=change(source,`entity.id <= 0n || ids.has(entity.id) ||`,`!ids.put(entity.id,i) ||`);
source=change(source,`  ids.set(entity.id, i); if (`,`  if (`);
source=change(source,`   const stack: { value: V; depth: number }[] = constituent.args.map(value => ({ value, depth: 0 }));
   while (stack.length) {
    if (stack.length > 65536) throw Error("ifc.label.limit");
    const node = stack.pop()!; if (node.depth > 64) throw Error("ifc.label.limit");
    const ref = graph.values.reference(node.value); if (ref !== undefined && incoming.has(ref)) { const row = incoming.get(ref)!; row.count++; row.first ??= entity.id; }
    const nested = graph.values.aggregate(node.value) ?? graph.values.typed(node.value)?.items;
    if (nested) { if (nested.length + stack.length > 65536) throw Error("ifc.label.limit"); for (const value of nested) stack.push({ value, depth: node.depth + 1 }); }
    const pending = checkpoint(); if (pending) await pending;
   }`,`   const stack: { items: readonly V[]; at: number; depth: number }[] = [{items:constituent.args,at:0,depth:0}];
   while (stack.length) {
    const frame=stack[stack.length-1]!;if(frame.at===frame.items.length){stack.pop();continue;}
    const value=frame.items[frame.at++]!,depth=frame.depth;if(depth>64)throw Error("ifc.label.limit");
    const ref=graph.values.reference(value);if(ref!==undefined&&incoming.has(ref)){const row=incoming.get(ref)!;row.count++;row.first??=entity.id;}
    const nested=graph.values.aggregate(value)??graph.values.typed(value)?.items;
    if(nested){if(nested.length>65536||nested.length>0&&depth===64)throw Error("ifc.label.limit");if(nested.length)stack.push({items:nested,at:0,depth:depth+1});}
    const pending=checkpoint();if(pending)await pending;
   }`);
source=change(source,` const propertyIds = new Set<bigint>();
 for (const value of properties) { const id = graph.values.reference(value), index = id === undefined ? undefined : ids.get(id), entity = index === undefined ? undefined : graph.entity(index); if (id === undefined || propertyIds.has(id) || !entity || entity.constituentCount !== 1 || !catalog.subtype(entity.name, "IFCPROPERTY")) throw Error("ifc.label.set"); propertyIds.add(id); const pending = checkpoint(); if (pending) await pending; }
 if (!propertyIds.has(request.property)) throw Error("ifc.label.set");`,`  const membership = new Uint8Array(Math.ceil(length/8)); let found=false;
  for (const value of properties) { const id=graph.values.reference(value), index=id===undefined?undefined:ids.get(id), entity=index===undefined?undefined:graph.entity(index); if(id===undefined||index===undefined||!entity||entity.constituentCount!==1||!catalog.subtype(entity.name,"IFCPROPERTY"))throw Error("ifc.label.set"); const byte=index>>>3,bit=1<<(index&7);if(membership[byte]!&bit)throw Error("ifc.label.set");membership[byte]=membership[byte]!|bit;if(id===request.property)found=true;const pending=checkpoint();if(pending)await pending; }
  if(!found)throw Error("ifc.label.set");`);
source="export const IFC4_LABEL_MAX_CODE_UNITS=255*2;\nexport const IFC_LABEL_MAX_CODE_UNITS=32767*2;\n"+source;
export {source};export const sha256=hash(source);
export function register(){plugin({name:"bounded-label-core",setup(builder){builder.onLoad({filter:/ifc-earlier-private-label-core\.ts$/u},args=>args.path===core?{contents:source,loader:"ts"}:undefined);}});}

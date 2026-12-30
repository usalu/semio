import type {PrivateScalarValue} from "../../../../../🔎️details/✏️edit/private_label.ts";
/** 🪶 Preserve original UTF-8 STEP bytes for edition-owned text changes. */
import type { IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { captureIfcIoControlScope,type IfcIoControl } from "../🚪️io/control.ts";
import { inspectIfc4x3Source,spliceIfc4x3SourceBlob } from "./source-edits.ts";

/** 📤 Splice only admitted original text slots after validating the complete original byte encoding. */
export async function exportEarlierIfcSource(original:Blob,decoded:string,entities:ReadonlyMap<bigint,ReadonlyMap<number,IfcValue>>,fileName:string|undefined,source:IfcIoControl={},labels:ReadonlyMap<bigint,{slot:number;value:string}>=new Map(),scalars:ReadonlyMap<bigint,{slot:number;value:PrivateScalarValue}>=new Map()):Promise<Blob>{
 const scope=captureIfcIoControlScope(source),control=scope.control;
 return scope.run(async()=>{
  const merged=new Map(entities),typedPropertySlots=new Map<bigint,ReadonlySet<number>>();for(const[id,change]of labels){const row=new Map(merged.get(id));if(row.has(change.slot))throw Error("edition.source-field");row.set(change.slot,{kind:"typedValue",value:{name:"IFCLABEL",items:[{kind:"string",value:change.value}]}});merged.set(id,row);typedPropertySlots.set(id,new Set([change.slot]));}
  for(const[id,change]of scalars){const row=new Map(merged.get(id));if(row.has(change.slot))throw Error("edition.source-field");const value:IfcValue=change.value.kind==="boolean"?{kind:"typedValue",value:{name:"IFCBOOLEAN",items:[{kind:"enum",value:change.value.value?"T":"F"}]}}:change.value.kind==="text"?{kind:"typedValue",value:{name:"IFCTEXT",items:[{kind:"string",value:change.value.value}]}}:{kind:"typedValue",value:{name:"IFCINTEGER",items:[{kind:"integer",value:BigInt(change.value.value)}]}};row.set(change.slot,value);merged.set(id,row);typedPropertySlots.set(id,new Set([change.slot]));}
  const edits=await inspectIfc4x3Source(decoded,{entities:merged,typedPropertySlots,...fileName===undefined?{}:{fileNameFirst:{kind:"string",value:fileName}}},control);
  if(!edits)throw Error("edition.source-slots");
  if(!edits.length)return original;
  const output=await spliceIfc4x3SourceBlob(original,decoded,edits,control);
  if(!output)throw Error("edition.source-offsets");
  return output;
 });
}

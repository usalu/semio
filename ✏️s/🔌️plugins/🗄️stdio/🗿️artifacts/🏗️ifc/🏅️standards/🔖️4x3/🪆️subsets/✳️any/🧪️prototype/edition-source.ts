/** 🪶 Preserve original UTF-8 STEP bytes for edition-owned text changes. */
import type { IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { captureIfcIoControlScope,type IfcIoControl } from "../🚪️io/control.ts";
import { inspectIfc4x3Source,spliceIfc4x3SourceBlob } from "./source-edits.ts";

/** 📤 Splice only admitted original text slots after validating the complete original byte encoding. */
export async function exportEarlierIfcSource(original:Blob,decoded:string,entities:ReadonlyMap<bigint,ReadonlyMap<number,IfcValue>>,fileName:string|undefined,source:IfcIoControl={}):Promise<Blob>{
 const scope=captureIfcIoControlScope(source),control=scope.control;
 return scope.run(async()=>{
  const edits=await inspectIfc4x3Source(decoded,{entities,...fileName===undefined?{}:{fileNameFirst:{kind:"string",value:fileName}}},control);
  if(!edits)throw Error("edition.source-slots");
  if(!edits.length)return original;
  const output=await spliceIfc4x3SourceBlob(original,decoded,edits,control);
  if(!output)throw Error("edition.source-offsets");
  return output;
 });
}

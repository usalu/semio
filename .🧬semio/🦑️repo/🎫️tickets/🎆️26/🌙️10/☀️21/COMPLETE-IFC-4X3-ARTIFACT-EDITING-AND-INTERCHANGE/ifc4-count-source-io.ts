import {IfcStepReader} from "../../../../🔖️4x3/🪆️subsets/✳️any/🚪️io/step-reader.ts";
import {prepareIfcStepSource} from "../../../../🔖️4x3/🪆️subsets/✳️any/🚪️io/step-source.ts";
import {captureIfcIoControlScope,ifcCheckpoint,type IfcIoControl} from "../../../../🔖️4x3/🪆️subsets/✳️any/🚪️io/control.ts";
/** 🔎 Read bounded Count slots from source already admitted by its owner. */
export async function inspectOwnedCounts(source:string,ids:ReadonlySet<bigint>,original:IfcIoControl={}):Promise<Map<bigint,string>>{
 if(typeof source!=="string"||source.length>64*1024*1024||ids.size>4096||[...ids].some(id=>id<=0n))throw Error("ifc.count.source");const scope=captureIfcIoControlScope(original),control=scope.control;
 return await scope.run(async()=>{control.signal?.throwIfAborted();const output=new Map<bigint,string>();if(!ids.size)return output;const reader=new IfcStepReader(await prepareIfcStepSource(source,control),control);
 await reader.take("ISO-10303-21");await reader.take(";");await reader.take("HEADER");await reader.take(";");
 for(const header of ["FILE_DESCRIPTION","FILE_NAME","FILE_SCHEMA"]){if(await reader.word()!==header)throw Error("ifc.count.source");await reader.value(0);await reader.take(";")}
 await reader.take("ENDSEC");await reader.take(";");await reader.take("DATA");await reader.take(";");let scanned=0;
 while(!await reader.is("ENDSEC")){if(++scanned%reader.batch===0)await ifcCheckpoint(control,"count-source",reader.origin(),source.length);const current=await reader.id();await reader.take("=");if(await reader.is("(")){if(ids.has(current))throw Error("ifc.count.source");await reader.take("(");let parts=0;while(!await reader.is(")")){if(++parts>64)throw Error("ifc.count.source");await reader.word();await reader.args()}if(!parts)throw Error("ifc.count.source");await reader.take(")");await reader.take(";");continue}const type=await reader.word();if(!ids.has(current)){await reader.value(0);await reader.take(";");continue}if(type!=="IFCPROPERTYSINGLEVALUE")throw Error("ifc.count.source");await reader.take("(");await reader.value(0);await reader.take(",");await reader.value(0);await reader.take(",");await reader.skip();const start=reader.origin(),value=await reader.value(0),end=reader.source.offset(reader.at-1)+1;await reader.take(",");await reader.value(0);await reader.take(")");await reader.take(";");const raw=source.slice(start,end),match=/^IFCCOUNTMEASURE\s*\(\s*([+0-9.eE-]+)\s*\)$/i.exec(raw);if(match&&value.kind==="typedValue"&&value.value.name==="IFCCOUNTMEASURE"&&value.value.items.length===1)output.set(current,match[1]!);if(output.size===ids.size)break}
 control.signal?.throwIfAborted();return output});
}
/** 🧷 Require one admitted Count source slot. */
export async function inspectOwnedCount(source:string,id:bigint,control:IfcIoControl={}):Promise<string>{const raw=(await inspectOwnedCounts(source,new Set([id]),control)).get(id);if(raw===undefined)throw Error("ifc.count.source");return raw}

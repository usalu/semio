/** 🪶 Verifies and splices one-reference material updates in earlier IFC STEP files. */
import {IfcStepReader} from "./step-reader.ts";
import {prepareIfcStepSource} from "./step-source.ts";
import {captureIfcIoControlScope,ifcCheckpoint} from "./control.ts";
type Address={product:bigint;relation:bigint;original:bigint;replacement:bigint};
type Options={signal?:AbortSignal;progress?:(e:{phase:string;completed:number;total:number})=>void};
/** 🔒 Recheck bounded association references and plan all edits in one source pass. */
async function materialReplacementSpansFor(edition:"IFC4"|"IFC2X3",source:string,addresses:readonly Address[],options:Options):Promise<{start:number;end:number;text:string}[]>{
 if(typeof source!=="string"||source.length>16000000||!Array.isArray(addresses)||addresses.length>32)throw Error("ifc.material-replace.source-input");
 const wanted=new Map<bigint,Address>();for(const row of addresses){if([row.product,row.relation,row.original,row.replacement].some(x=>typeof x!=="bigint"||x<1n||x>18446744073709551615n)||row.original===row.replacement||wanted.has(row.relation))throw Error("ifc.material-replace.source-input");wanted.set(row.relation,{...row})}
 const scope=captureIfcIoControlScope(options),control={...scope.control,maxDepth:64,maxNumericCodeUnits:4096,maxValues:4000000};
 return await scope.run(async()=>{
  control.signal?.throwIfAborted();if(!wanted.size)return [];
  const reader=new IfcStepReader(await prepareIfcStepSource(source,control),control);if(reader.text.charCodeAt(0)===0xfeff)reader.at=1;
  await reader.take("ISO-10303-21");await reader.take(";");await reader.take("HEADER");await reader.take(";");
  for(const name of ["FILE_DESCRIPTION","FILE_NAME","FILE_SCHEMA"]){if(await reader.word()!==name)throw Error("ifc.material-replace.header");const value=await reader.value(0);if(name==="FILE_SCHEMA"&&(value.kind!=="aggregate"||value.value.length!==1||value.value[0]?.kind!=="aggregate"||value.value[0].value.length!==1||value.value[0].value[0]?.kind!=="string"||value.value[0].value[0].value!==edition))throw Error("ifc.material-replace.edition");await reader.take(";")}
  await reader.take("ENDSEC");await reader.take(";");await reader.take("DATA");await reader.take(";");const results=new Map<bigint,{start:number;end:number;text:string}>();let scanned=0;
  while(!await reader.is("ENDSEC")){
   if(++scanned%256===0)await ifcCheckpoint(control,"material-replace-source",reader.origin(),source.length);
   const id=await reader.id(),target=wanted.get(id);await reader.take("=");
   if(await reader.is("(")){if(target)throw Error("ifc.material-replace.complex");await reader.take("(");let count=0;while(!await reader.is(")")){if(++count>64)throw Error("ifc.material-replace.limit");await reader.word();await reader.args()}await reader.take(")");await reader.take(";");continue}
   const type=await reader.word();if(!target){await reader.value(0);await reader.take(";");continue}if(results.has(id)||type!=="IFCRELASSOCIATESMATERIAL")throw Error("ifc.material-replace.source-owner");
   await reader.take("(");for(let index=0;index<6;index++){
    if(index)await reader.take(",");await reader.skip();const from=reader.at,start=reader.origin(),value=await reader.value(0),to=reader.at,end=reader.source.offset(to-1)+1;
    if(index===4&&(value.kind!=="aggregate"||value.value.length!==1||value.value[0]?.kind!=="reference"||value.value[0].value!==target.product))throw Error("ifc.material-replace.source-member");
    if(index===5){const raw=reader.text.slice(from,to);if(value.kind!=="reference"||value.value!==target.original||!/^#[1-9][0-9]*$/.test(raw)||end-start>32)throw Error("ifc.material-replace.source-target");results.set(id,{start,end,text:"#"+target.replacement})}
   }
   await reader.take(")");await reader.take(";");
  }
  await reader.take("ENDSEC");await reader.take(";");await reader.take("END-ISO-10303-21");await reader.take(";");await reader.skip();if(reader.at!==reader.text.length||results.size!==wanted.size)throw Error("ifc.material-replace.source-missing");control.signal?.throwIfAborted();return addresses.map(row=>results.get(row.relation)!);
 });
}
/** 🔒 Creates a source planner bound to the owning IFC edition. */
export function earlierMaterialSource(edition:"IFC4"|"IFC2X3"){
  const materialReplacementSpans=(source:string,addresses:readonly Address[],options:Options)=>materialReplacementSpansFor(edition,source,addresses,options);
  const materialReplacementSpan=async(source:string,address:Address,options:Options)=>(await materialReplacementSpans(source,[address],options))[0]!;
  const materialReplacementSource=async(source:string,address:Address,options:Options)=>{
    const edit=await materialReplacementSpan(source,address,options);
    return source.slice(0,edit.start)+edit.text+source.slice(edit.end);
  };
  return {materialReplacementSpans,materialReplacementSpan,materialReplacementSource};
}

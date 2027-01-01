/** 🏗️ IFC4X3_ADD2 STEP entry points retain exact graph values and original cancellation. */
import type {IfcSnapshot} from "../🧬️schema/📸️snapshot/🟦️.ts";

import {validateIfcGraphSteps,runIfcEditAsync,IfcEditError} from "../🧬️schema/🔺️diff/🟦️.ts";
import {captureIfcIoControlScope,ifcCheckpoint,ifcIoLimit,IfcStepError,type IfcIoControl} from "./control.ts";
import {IfcStepReader} from "./step-reader.ts";
import {validateIfcStepHeader} from "./step-header.ts";
import {prepareIfcStepSource} from "./step-source.ts";
export {ifcCheckpoint,IfcStepError} from "./control.ts";
export type {IfcIoControl} from "./control.ts";
export {ifcReal,ifcNumber,validIfcStepBinary,writeIfcStepValue} from "./step-values.ts";
export {writeIfc4x3Step,writeIfc4x3StepChunks} from "./step-writer.ts";

/** 📥️ Decode one private graph and admit references before returning it to the caller. */
export async function parseIfc4x3Step(text:string,control:IfcIoControl={}):Promise<IfcSnapshot>{return (await parseIfcCoordinatesInternal(text,control,false)).snapshot;}
async function parseIfcCoordinatesInternal(text:string,control:IfcIoControl={},capture:false|"point-list"|"solid"=false):Promise<{snapshot:IfcSnapshot;coordinates:Map<bigint,string[][]>}>{
 const scope=captureIfcIoControlScope(control);control=scope.control;return scope.run(async()=>{
 await ifcCheckpoint(control,"parse",0,text.length);const reader=new IfcStepReader(await prepareIfcStepSource(text,control),control);if(capture)reader.enableOwnedCoordinateCapture(capture);const batch=reader.batch,maximum=ifcIoLimit(control.maxEntities,1_000_000,"maxEntities");
 await reader.take("ISO-10303-21");await reader.take(";");await reader.take("HEADER");await reader.take(";");
 const records=[];for(const expected of ["FILE_DESCRIPTION","FILE_NAME","FILE_SCHEMA"]){const name=await reader.word();if(name!==expected)reader.fail("step.header","Expected exactly one "+expected+" in mandatory order");records.push(await reader.args());await reader.take(";");}
 if(!await reader.is("ENDSEC"))reader.fail("step.header","Unsupported additional header record");await reader.take("ENDSEC");await reader.take(";");
 const header={fileDescription:records[0]!,fileName:records[1]!,fileSchema:records[2]!};await validateIfcStepHeader(header,control,reader.origin());await reader.take("DATA");await reader.take(";");const entities=[],ids=new Set<bigint>();
 while(!await reader.is("ENDSEC")){if(entities.length===maximum)reader.fail("step.entityLimit","Entity limit exceeded");const entity=await reader.entity();if(ids.has(entity.id))reader.fail("step.duplicate-id","Duplicate #"+entity.id);ids.add(entity.id);entities.push(entity);if(entities.length%batch===0)await ifcCheckpoint(control,"parse",reader.origin(),text.length);}
 await reader.take("ENDSEC");await reader.take(";");await reader.take("END-ISO-10303-21");await reader.take(";");await reader.skip();if(reader.at!==reader.text.length)reader.fail("step.trailing","Unexpected trailing data");
 const snapshot:IfcSnapshot={schema:"stdio.ifc",header,entities};try{await runIfcEditAsync(validateIfcGraphSteps(snapshot,"validateResult",{signal:control.signal,maxEntities:maximum,maxValues:control.maxValues,maxDepth:reader.depth}),{signal:control.signal,yieldEvery:batch,onProgress:progress=>control.progress?.({...progress,phase:"references"})});}catch(error){if(error instanceof IfcEditError)throw new IfcStepError(error.code==="cancelled"?"io.cancelled":error.code==="danglingReference"?"step.reference":"step.graph",error.message,reader.origin());throw error;}
 await ifcCheckpoint(control,"parse",text.length,text.length);return {snapshot,coordinates:reader.takeOwnedCoordinateCapture()};
 });
}

/** 📍 Captures authored numeric tokens while admitting one exact solid source graph. */
export function parseIfcSolidCoordinates(source:string,control:IfcIoControl){
 return parseIfcCoordinatesInternal(source,control,"solid");
}

/** 📐 Evaluates a bounded Boolean on one privately parsed source; this witness is not transferable authority. */
export async function parseOwnedGeometrySource(source:string,control:IfcIoControl={}){
 const {snapshot,coordinates}=await parseIfcCoordinatesInternal(source,control,"point-list");
 const safeLists=new Map<bigint,boolean>();
 const consistent=function*(id:bigint,rows:string[][]):Generator<void,boolean,void>{const cached=safeLists.get(id);if(cached!==undefined)return cached;const seen=new Map<string,string>();let safe=true;for(const row of rows){yield;const decimals:string[]=[];for(const raw of row){yield;const m=/^([+-]?)([0-9]+)\.([0-9]*)(?:[Ee]([+-]?[0-9]+))?$/.exec(raw);if(!m){safe=false;break;}let n=(m[1]==="-"?-1n:1n)*BigInt(m[2]!+m[3]!),e=Number(m[4]??0)-m[3]!.length;if(!Number.isSafeInteger(e)||Math.abs(e)>64){safe=false;break;}if(n===0n)e=0;else while(n%10n===0n){n/=10n;e++;}decimals.push(n.toString()+"e"+e);}if(!safe)break;const rounded=row.map(Number).join(','),exact=decimals.join(',');const previous=seen.get(rounded);if(previous!==undefined&&previous!==exact){safe=false;break;}seen.set(rounded,exact);}safeLists.set(id,safe);return safe;};
 const collinear=function*(id:bigint,ordinals:readonly number[]):Generator<void,boolean|undefined,void>{
 if(typeof id!=="bigint"||!Array.isArray(ordinals)||ordinals.length!==3||ordinals.some(x=>!Number.isSafeInteger(x)||x<0))return;const rows=coordinates.get(id);if(!rows||!(yield* consistent(id,rows)))return;const points=ordinals.map(i=>rows[i]);if(points.some(p=>!p||p.length!==3))return;
 const values:{n:bigint;e:number}[]=[];for(const raw of points.flat()){yield;const match=/^([+-]?)([0-9]+)\.([0-9]*)(?:[Ee]([+-]?[0-9]+))?$/.exec(raw!);if(!match)return;const e=Number(match[4]??0)-match[3]!.length;if(!Number.isSafeInteger(e)||Math.abs(e)>64)return;values.push({n:(match[1]==="-"?-1n:1n)*BigInt(match[2]!+match[3]!),e});}
 const e=Math.min(...values.map(v=>v.e)),p=values.map(v=>v.n*10n**BigInt(v.e-e)),u=[p[3]!-p[0]!,p[4]!-p[1]!,p[5]!-p[2]!],v=[p[6]!-p[0]!,p[7]!-p[1]!,p[8]!-p[2]!];
 return u[1]!*v[2]!-u[2]!*v[1]===0n&&u[2]!*v[0]!-u[0]!*v[2]===0n&&u[0]!*v[1]!-u[1]!*v[0]===0n;
 };return {snapshot,collinear,hasCoordinates:(id:bigint)=>coordinates.has(id)};
}

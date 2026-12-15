import {mkdir,readFile,rename,unlink,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {mayReturnToActiveV1} from "../📶️protocol/🟦️.ts";

/** 🅿️ The record `origins/<origin>/parked.json`: who parked the origin, when and why. The daemon of the origin reads it as a sync switch, so a parked origin neither follows nor publishes. */
export type ParkRecordV1=Readonly<{version:1;originId:string;by:string;wallMs:number;reason:string}>;

const recordOf=(storeRoot:string,origin:string):string=>join(storeRoot,"v1","origins",origin,"parked.json");

/** 🅿️ Reads the park record of `origin`, `undefined` when the origin is not parked or the record is unreadable. */
export async function readParkV1(storeRoot:string,origin:string):Promise<ParkRecordV1|undefined>{
 const text=await readFile(recordOf(storeRoot,origin),"utf8").catch(()=>undefined);
 if(text===undefined)return undefined;
 try{const value=JSON.parse(text) as Partial<ParkRecordV1>;return value.version===1&&typeof value.originId==="string"&&typeof value.by==="string"&&typeof value.wallMs==="number"?{version:1,originId:value.originId,by:value.by,wallMs:value.wallMs,reason:typeof value.reason==="string"?value.reason:""}:undefined;}catch{return undefined;}
}

/** 🅿️ Parks `origin`: writes the record (temporary name and rename) unless it is parked already. The roster state becomes `parked` and the daemon of the origin pauses at its next pass. */
export async function parkV1(storeRoot:string,origin:string,by:string,reason:string,nowMs:number):Promise<"parked"|"already">{
 if(await readParkV1(storeRoot,origin)!==undefined)return "already";
 const target=recordOf(storeRoot,origin),temporary=`${target}.${process.pid}.tmp`;
 await mkdir(join(storeRoot,"v1","origins",origin),{recursive:true});
 await writeFile(temporary,JSON.stringify({version:1,originId:origin,by,wallMs:nowMs,reason}satisfies ParkRecordV1));
 await rename(temporary,target);
 return "parked";
}

/** 🛗️ Unparks `origin` through the lift gate (`mayReturnToActiveV1`): the record goes only when the origin advertises the current protocol, so it never reads marks it rejects. `protocol` is what the origin advertises (`null` without `protocol.json`). */
export async function unparkV1(storeRoot:string,origin:string):Promise<Readonly<{resumed:true}>|Readonly<{resumed:false;reason:"not-parked"|"protocol";protocol:number|null}>>{
 const advertised=await readFile(join(storeRoot,"v1","origins",origin,"protocol.json"),"utf8").then(text=>(JSON.parse(text) as {protocol?:unknown}).protocol,()=>undefined),protocol=typeof advertised==="number"&&Number.isInteger(advertised)&&advertised>=1?advertised:null;
 if(await readParkV1(storeRoot,origin)===undefined)return {resumed:false,reason:"not-parked",protocol};
 if(!mayReturnToActiveV1("parked",protocol))return {resumed:false,reason:"protocol",protocol};
 await unlink(recordOf(storeRoot,origin)).catch(()=>{});
 return {resumed:true};
}

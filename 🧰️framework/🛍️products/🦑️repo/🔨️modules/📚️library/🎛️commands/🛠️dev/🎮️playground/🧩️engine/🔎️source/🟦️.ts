import {isAbsolute,relative,resolve,sep} from "node:path";
import {ConcurrentEditErrorV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🎛️control/🟦️.ts";
import {recheckCargoSourceDiscoveryV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🔎️probes/👁️recheck/🟦️.ts";
import type {WasmDiscoveryObservationV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/📋️manifest/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🔎️ Detects a changed admitted candidate within the bounded live workspace observation. */
export async function playgroundSurfaceDiscoveryInvalidatedV1(workspace:string,discovery:WasmDiscoveryObservationV1|undefined,control:ResourceLeaseControl):Promise<boolean>{
 checkResourceLeaseControl(control);
 const budget=schema.definitions.Protocol.const;
 if(!discovery||discovery.rows.length>budget.maximumPaths)return false;
 const root=resolve(workspace),probes=[];
 let bytes=0;
 for(const row of discovery.rows){
  checkResourceLeaseControl(control);
  if(row.kind==="file"){
   if(row.bytes>budget.maximumFileBytes||row.bytes>budget.maximumBytes-bytes)return false;
   bytes+=row.bytes;
  }
  const path=resolve(root,row.path),inside=relative(root,path);
  if(!inside||inside===".."||inside.startsWith(".."+sep)||isAbsolute(inside))throw Error("Surface discovery path outside the playground workspace");
  probes.push({...row,path});
 }
 try{await recheckCargoSourceDiscoveryV1(probes,()=>root,control);}
 catch(error){
  if(error instanceof ConcurrentEditErrorV1&&error.operation==="snapshot"&&(error.reason==="appeared"||error.reason==="vanished"||error.reason==="bytes"))return true;
  throw error;
 }
 return false;
}

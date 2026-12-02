import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {retryOnConcurrentEditV1,type ChurnOptionsV1,type ConcurrentEditErrorV1} from "../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../🔒️leases/🟦️.ts";

/** 🔁️ Retries only a returned post-compile proof mismatch after its entire attempt has retired. */
export async function retryWasmSourceProofV1(control:ResourceLeaseControl,attempt:()=>Promise<ConcurrentEditErrorV1|undefined>,options:Pick<ChurnOptionsV1,"sleep"|"onRetry"|"modifiedAgeMs">={}):Promise<void>{
 const proofs=new WeakSet<object>();
 await retryOnConcurrentEditV1("build",async()=>{checkResourceLeaseControl(control);const proof=await attempt();if(proof){proofs.add(proof);throw proof;}},{...options,signal:control.signal,retryable:error=>typeof error==="object"&&error!==null&&proofs.has(error)});
}

/** 📂️ Allocates both captures, retiring the first if the second cannot be created. */
export function createWasmCaptureDirectoriesV1(root:string,operations:Readonly<{make:(prefix:string)=>string;remove:(path:string)=>void}>={make:mkdtempSync,remove:path=>rmSync(path,{recursive:true,force:true})}):Readonly<{cargoOutput:string;packageOutput:string}>{
 const cargoOutput=operations.make(join(root,"wasm-cargo-"));
 try{return {cargoOutput,packageOutput:operations.make(join(root,"wasm-package-"))};}catch(error){operations.remove(cargoOutput);throw error;}
}

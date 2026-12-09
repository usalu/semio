import {join} from "node:path";
import type {ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {advanceScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {createNativeSourceDigestReaderV1,SOURCE_DIGEST_WORKER_V1 as worker} from "../../../📥️source/🔬️observation/🟦️.ts";
import {projectionExecutableV1} from "../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts";
import {SEMIO_POLICY_V1} from "../🟦️.ts";
import {semioFileDigestV1} from "../🗄️store/🟦️.ts";
/** 🪟️ Observes stable regular paths and defers the remaining input semantics to the original caller. */
export type SemioCacheInputPortV1=(paths:readonly string[],signal:AbortSignal)=>Promise<readonly (string|null)[]|undefined>;

/** 🔬️ Prepares the finite physical worker belonging to the original build process. */
export async function nativeSemioCacheInputsV1(root:string,original:ScriptInvocation,phase:ResourceLeaseControl,sourceRoot:string=root):Promise<SemioCacheInputPortV1|undefined>{
 if(process.env[worker.environment]!=="1")return undefined;
 const executable=await projectionExecutableV1(root);
 if(!executable)return undefined;
 const observe=createNativeSourceDigestReaderV1(executable,original,phase);
 return async(paths,signal)=>{
  if(paths.length<SEMIO_POLICY_V1.minimumNativeInputDigests)return undefined;
  const digests=await observe(sourceRoot,paths,signal);
  if(digests?.some(value=>value!==null))await advanceScriptInvocation(original,"build:semio:native-cache-inputs","running");
  return digests;
 };
}

/** 🗂️ Deduplicates digests within one run and admits only one bounded file batch at a time. */
export function semioCacheInputDigestsV1(root:string,signal:AbortSignal,native?:SemioCacheInputPortV1):(paths:readonly string[])=>Promise<string[]>{
 const known=new Map<string,Promise<string>>();
 let pending:Promise<void>=Promise.resolve();
 const observe=async(paths:readonly string[]):Promise<PromiseSettledResult<string>[]>=>{
  signal.throwIfAborted();
  const observed=await native?.(paths,signal),rows:PromiseSettledResult<string>[]=new Array(paths.length),missing:number[]=[];
  for(let index=0;index<paths.length;index++){
   const value=observed?.[index];
   if(value!=null)rows[index]={status:"fulfilled",value};else missing.push(index);
  }
  for(let offset=0;offset<missing.length;offset+=worker.maximumReaders){
   signal.throwIfAborted();
   const group=missing.slice(offset,offset+worker.maximumReaders);
   const outcomes=await Promise.allSettled(group.map(index=>semioFileDigestV1(join(root,paths[index]!),signal)));
   group.forEach((index,position)=>{rows[index]=outcomes[position]!;});
  }
  return rows;
 };
 return paths=>{
  const missing=[...new Set(paths.filter(path=>!known.has(path)))];
  for(let offset=0;offset<missing.length;offset+=worker.maximumFiles){
   const group=missing.slice(offset,offset+worker.maximumFiles),result=pending.then(()=>observe(group));
   pending=result.then(()=>undefined,()=>undefined);
   group.forEach((path,index)=>known.set(path,result.then(values=>{
    const value=values[index]!;
    if(value.status==="rejected")throw value.reason;
    return value.value;
   })));
  }
  return Promise.all(paths.map(path=>known.get(path)!));
 };
}

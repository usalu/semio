import {lstatSync,realpathSync} from "node:fs";
import {join,relative,resolve,sep} from "node:path";
import {withVerifiedCheckoutSnapshotV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {readRetainedRustSelectorV1,retainedRustExecutablePlanV1,retainedRustSelectionV1,type RetainedRustCargoMetadataV1} from "../🟦️.ts";

export type IssuedRetainedRustExecutablePlanV1=ReturnType<typeof retainedRustExecutablePlanV1>;
const executableOwners=new WeakMap<IssuedRetainedRustExecutablePlanV1,Readonly<{workspace:string;check:()=>Promise<void>}>>();

type Scope=Readonly<{
 root:string;
 digest:string;
 manifest:string;
 select:(metadata:RetainedRustCargoMetadataV1)=>Promise<ReturnType<typeof retainedRustSelectionV1>>;
 selectExecutable:(metadata:RetainedRustCargoMetadataV1)=>Promise<IssuedRetainedRustExecutablePlanV1>;
}>;

/** 🪪️ Checks that this exact executable plan is still enrolled in its source owner. */
export async function requireRetainedRustExecutablePlanV1(plan:IssuedRetainedRustExecutablePlanV1,workspace:string):Promise<void>{
 const owner=executableOwners.get(plan);
 if(!owner||owner.workspace!==resolve(workspace))throw Error("Original retained Rust executable plan required");
 await owner.check();
}

/** 👷️ Holds the exact immutable checkout through discovery, planning and its worker-owned continuation. */
export async function withRetainedRustWorkerSourceV1<T>(workspace:string,value:unknown,signal:AbortSignal,body:(scope:Scope)=>Promise<T>):Promise<T>{
 const request=readRetainedRustSelectorV1(value);
 return withVerifiedCheckoutSnapshotV1({workspace,digest:request.digest,signal,immutableFiles:true},async held=>{
  const root=held.physicalRoot,manifest=join(root,request.manifest);
  await held.requireFiles([request.manifest]);
  let active=true;
  const requireActive=()=>{signal.throwIfAborted();if(!active)throw Error("Live retained Rust source required");};
  const issued=new Set<IssuedRetainedRustExecutablePlanV1>();
  const select=async <T>(metadata:RetainedRustCargoMetadataV1,resolveTarget:(...args:Parameters<typeof retainedRustSelectionV1>)=>T)=>{
   requireActive();
   const files=new Set<string>();
   const plan=resolveTarget(request,{root,digest:held.digest},metadata,(path,kind)=>{
    const logical=resolve(path);
    try{
     if(realpathSync(logical)!==logical)return;
     const facts=lstatSync(logical);
     if(kind==="directory")return facts.isDirectory()?logical:undefined;
     if(!facts.isFile())return;
     files.add(relative(root,logical).split(sep).join("/"));
     return logical;
    }catch{return undefined;}
   });
   const check=async()=>{requireActive();await held.requireFiles([...files]);requireActive();};
   await check();
   return {plan,check};
  };
  try{return await body(Object.freeze({root,digest:held.digest,manifest,
   select:async(metadata:RetainedRustCargoMetadataV1)=>(await select(metadata,retainedRustSelectionV1)).plan,
   selectExecutable:async(metadata:RetainedRustCargoMetadataV1)=>{
    const {plan,check}=await select(metadata,retainedRustExecutablePlanV1);
    requireActive();
    executableOwners.set(plan,{workspace:resolve(workspace),check});issued.add(plan);
    return plan;
   }}));}
  finally{active=false;for(const plan of issued)executableOwners.delete(plan);}
 });
}

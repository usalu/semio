import {lstat,realpath} from "node:fs/promises";
import {join,resolve} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {readNativeStorageReservationPolicyV1,requireNativeStorageReservationV1,withNativeStorageReservationOperationV1,type NativeStorageReservationV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {checkResourceLeaseControl,withResourceLeases,type ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {withRepositoryCompilerStoreV1} from "../../../../💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,scriptInvocationEnvironment,type ScriptInvocation} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {requireIssuedResourceControlRefinementV1} from "../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";

const locatorPattern=new RegExp(schema.pattern,"u");
/** 📍️ Admits only the exact published Cargo locator grammar. */
export function isPublishedCargoReceiptLocatorV1(locator:unknown):locator is string{return typeof locator==="string"&&locatorPattern.test(locator);}

/** 📍️ Parses the exact canonical Cargo publication locator. */
export function publishedReceiptLocatorV1(locator:string):{mode:"prototype"|"release";parts:readonly [string,string,string]}{
 if(!isPublishedCargoReceiptLocatorV1(locator))throw Error("Exact published Cargo locator required");const parts=locator.split("/") as [string,string,"prototype"|"release"];return {mode:parts[2],parts};
}

/** 🔒️ Resolves only physical ancestry below the original compiler backing. */
export async function requirePublishedReceiptDirectoryV1(root:string,parts:readonly [string,string,string]):Promise<string>{
 publishedReceiptLocatorV1(parts.join("/"));const base=resolve(root),physical=await realpath(base);let path=base;const baseFact=await lstat(base);if(!baseFact.isDirectory()||baseFact.isSymbolicLink())throw Error("Physical compiler store required");
 for(const part of parts){path=requireNativeStoragePathV1(base,join(path,part));const fact=await lstat(path);if(!fact.isDirectory()||fact.isSymbolicLink())throw Error("Physical published Cargo directory required");}
 if(await realpath(path)!==join(physical,...parts))throw Error("Published Cargo directory escaped its original store");return path;
}

/** 🔒️ Holds the published artifact and its issued backing throughout a receipt observation. */
export async function withAdmittedCargoStoreReceiptPathV1<T>(storage:NativeStorageReservationV1,locator:string,visit:(path:string)=>Promise<T>,control:ResourceLeaseControl,issuance:ResourceLeaseControl):Promise<T>{
 if(!isPublishedCargoReceiptLocatorV1(locator))throw Error("Exact published Cargo receipt locator required");
 requireNativeStorageReservationV1(storage,issuance);requireIssuedResourceControlRefinementV1(issuance,control);
 const policy=readNativeStorageReservationPolicyV1(storage,issuance),root=resolve(storage.backing.root);
 if(storage.allocation.kind!=="compiler-workspace"||policy.root!==root)throw Error("Original compiler backing required");
 const parts=locator.split("/"),directory=requireNativeStoragePathV1(root,join(root,...parts));
 return withNativeStorageReservationOperationV1(storage,control,()=>withResourceLeases({directory:policy.leaseDirectory,control,signal:control.signal,resources:[{resource:"artifact:"+directory,mode:"shared"}]},async()=>{
  const paths=[root,...parts.map((_,index)=>join(root,...parts.slice(0,index+1)))];
  const observe=async()=>{checkResourceLeaseControl(control);await storage.recheck();const identities=[];for(const path of paths){const facts=await lstat(requireNativeStoragePathV1(root,path));if(!facts.isDirectory()||facts.isSymbolicLink())throw Error("Published Cargo artifact physical ancestry required");identities.push([facts.dev,facts.ino,facts.mode]);}checkResourceLeaseControl(control);return identities;};
  await requirePublishedReceiptDirectoryV1(root,parts as [string,string,string]);const before=await observe();let result:T|undefined,failure:unknown,failed=false;
  try{result=await visit(directory);}catch(error){failed=true;failure=error;}
  try{await requirePublishedReceiptDirectoryV1(root,parts as [string,string,string]);const after=await observe();if(before.some((row,index)=>row.some((value,field)=>value!==after[index]![field])))throw Error("Published Cargo artifact ancestry changed");}catch(error){if(failed)throw new AggregateError([failure,error],"Receipt observation and backing recheck failed");throw error;}
  if(failed)throw failure;return result as T;
 }));
}

/** 🪪️ Acquires the original compiler store and published reader lease for receipt verification. */
export function repositoryCargoStoreReceiptReaderV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl){
 requireIssuedResourceControlInvocationV1(control,invocation);const root=resolve(workspace);
 return async function<T>(locator:string,visit:(directory:string)=>Promise<T>):Promise<T>{const {mode}=publishedReceiptLocatorV1(locator);checkResourceLeaseControl(control);
  return withRepositoryCompilerStoreV1(root,mode,control,scriptInvocationEnvironment(invocation,process.env),(store,actual)=>withAdmittedCargoStoreReceiptPathV1(store.storage,locator,visit,actual,store.control));
 };
}

import {isAbsolute,relative,resolve,sep} from "node:path";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requirePublishedArtifactGenerationV1,type PublishedArtifactGenerationV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {repositoryCachePartitionRootDataV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import {withRepositoryArtifactGroupTaskV1,type RepositoryArtifactGroupReaderV1} from "../../../../⚡️caching/📦️artifacts/👓️reading/📚️group/🟦️.ts";
import {assertArtifactGenerationMatchV1} from "../../../../⚡️caching/📦️artifacts/👓️reading/📚️group/🎫️generation/🟦️.ts";
import {nativeBrowserSiteSelectionV1} from "../🧭️selection/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type NativeSiteOutputV1=Readonly<{path:string;owner:string}>;
type Declaration=Readonly<{version:1;mode:"release";outputs:readonly NativeSiteOutputV1[]}>;
type Report=(proof:unknown)=>PromiseLike<void>;
type Work={observed:boolean;settled:boolean;promise:Promise<unknown>};
type Scope={invocation:ScriptInvocation;control:ResourceLeaseControl;outputs:readonly NativeSiteOutputV1[];accepted:Map<string,PublishedArtifactGenerationV1>;reserved:Set<string>;active:boolean;accepting:boolean;work:Work[]};

export interface NativeSiteGenerationsV1 {
 produce(outputs:readonly NativeSiteOutputV1[],producer:(report:Report)=>Promise<void>):PromiseLike<void>;
 use<T>(group:RepositoryArtifactGroupReaderV1,body:()=>Promise<T>):PromiseLike<T>;
 useSubset<T>(group:RepositoryArtifactGroupReaderV1,body:()=>Promise<T>):PromiseLike<T>;
}

const scopes=new WeakMap<object,Scope>();
const canonical=(path:string)=>process.platform==="win32"?path.toLowerCase():path;

function live(scope:Scope):void {
 if(!scope.active)throw Error("Live native site generation required");
 requireIssuedResourceControlInvocationV1(scope.control,scope.invocation);
 checkResourceLeaseControl(scope.control);
}

function outputs(value:unknown,root:string):readonly NativeSiteOutputV1[] {
 if(!Array.isArray(value)||!value.length||value.length>128)throw Error("Finite distinct native site outputs required");
 const rows=value.map(row=>{
  if(!row||typeof row!=="object"||typeof row.path!=="string"||typeof row.owner!=="string"||!row.owner||row.owner.length>1024||row.path.length>256||!isAbsolute(row.path)||resolve(row.path)!==row.path)throw Error("Canonical native site output required");
  const distance=relative(root,row.path);
  if(!distance||distance===".."||distance.startsWith(".."+sep)||isAbsolute(distance))throw Error("Owned native site output required");
  return Object.freeze({path:row.path,owner:row.owner});
 });
 const sorted=rows.map(row=>canonical(row.path)).sort();
 for(let index=1;index<sorted.length;index++){
  const prior=sorted[index-1]!,current=sorted[index]!;
  if(current===prior||current.startsWith(prior.endsWith(sep)?prior:prior+sep))throw Error("Distinct native site output paths required");
 }
 return Object.freeze(rows);
}

function selected(scope:Scope,rows:readonly NativeSiteOutputV1[]):readonly NativeSiteOutputV1[] {
 const expected=new Map(scope.outputs.map(row=>[canonical(row.path),row]));
 for(const row of rows){const wanted=expected.get(canonical(row.path));if(!wanted||wanted.path!==row.path||wanted.owner!==row.owner)throw Error("Exact declared native site output required");}
 return rows;
}

function observed<T>(promise:Promise<T>,mark:()=>void):PromiseLike<T>{
 void promise.catch(()=>{});
 return {
  then(onfulfilled,onrejected){mark();return promise.then(onfulfilled,onrejected)},
 };
}

function enroll<T>(scope:Scope,run:()=>Promise<T>):PromiseLike<T>{
 live(scope);
 if(!scope.accepting||scope.work.length>=31)throw Error("Native site generation work admission closed");
 const work:Work={observed:false,settled:false,promise:Promise.resolve().then(run)};
 void work.promise.then(()=>{work.settled=true},()=>{work.settled=true});
 scope.work.push(work);
 return observed(work.promise as Promise<T>,()=>{work.observed=true});
}

function snapshot(generation:PublishedArtifactGenerationV1):PublishedArtifactGenerationV1 {
 return Object.freeze({path:generation.path,owner:generation.owner,files:Object.freeze(generation.files.map(file=>Object.freeze({path:file.path,sha256:file.sha256,bytes:file.bytes})))});
}

function produce(scope:Scope,root:string,requested:readonly NativeSiteOutputV1[],producer:(report:Report)=>Promise<void>):PromiseLike<void>{
 return enroll(scope,async()=>{
  live(scope);
  const chosen=selected(scope,outputs(requested,root));
  if(typeof producer!=="function")throw Error("Native site producer required");
  const names=chosen.map(row=>canonical(row.path));
  if(names.some(name=>scope.accepted.has(name)||scope.reserved.has(name)))throw Error("Native site output already produced");
  const reserved=new Set(scope.reserved);
  for(const name of names)reserved.add(name);
  scope.reserved=reserved;
  const staged=new Map<string,PublishedArtifactGenerationV1>();
  const reports:Work[]=[];
  let accepting=true,reportFailed=false,reportFailure:unknown;
  const report:Report=(proof)=>{
   if(!accepting||reports.length>=chosen.length){
    const error=Error(!accepting?"Live published generation callback required":"distinct published native site generations required");
    if(!reportFailed){reportFailed=true;reportFailure=error}
    const rejected=Promise.reject(error);void rejected.catch(()=>{});return rejected;
   }
   let promise:Promise<void>;
   try{
    live(scope);if(!accepting)throw Error("Live published generation callback required");
    const generation=requirePublishedArtifactGenerationV1(proof,scope.invocation),key=canonical(generation.path);
    const expected=chosen.find(row=>canonical(row.path)===key);
    if(!expected||expected.path!==generation.path||expected.owner!==generation.owner)throw Error("Exact published native site owner required");
    if(staged.has(key))throw Error("distinct published native site generations required");
    staged.set(key,snapshot(generation));promise=Promise.resolve();
   }catch(error){if(!reportFailed){reportFailed=true;reportFailure=error}promise=Promise.reject(error);}
   const entry:Work={observed:false,settled:true,promise};reports.push(entry);
   return observed(promise,()=>{entry.observed=true});
  };
  try{
   await producer(report);
   accepting=false;
   await Promise.allSettled(reports.map(row=>row.promise));
   if(reportFailed)throw reportFailure;
   if(reports.some(row=>!row.observed))throw Error("Detached published generation report refused");
   if(staged.size!==chosen.length)throw Error("Complete published native site generations required");
   live(scope);
   const committed=new Map(scope.accepted);
   for(const [key,value] of staged)committed.set(key,value);
   scope.accepted=committed;
  }finally{
   accepting=false;
   await Promise.allSettled(reports.map(row=>row.promise));
   for(const name of names)scope.reserved.delete(name);
  }
 });
}

function consume<T>(scope:Scope,group:RepositoryArtifactGroupReaderV1,body:()=>Promise<T>,subset:boolean):PromiseLike<T>{
 if(typeof body!=="function")throw Error("Native site consumer required");
 return enroll(scope,async()=>{
  live(scope);
  if(scope.accepted.size!==scope.outputs.length||scope.reserved.size)throw Error("Live native site generation set required");
  const artifacts=scope.outputs.map(row=>scope.accepted.get(canonical(row.path))!);
  return withRepositoryArtifactGroupTaskV1(group,scope.invocation,async held=>{
   live(scope);
   const members=subset?held.artifacts.filter(member=>scope.accepted.has(canonical(member.path))):held.artifacts;
   await held.recheck();
   assertArtifactGenerationMatchV1({version:1,artifacts},members);
   let result:T|undefined,failed=false,problem:unknown;
   try{result=await body()}catch(error){failed=true;problem=error}
   try{await held.recheck();live(scope)}catch(error){if(failed)throw new AggregateError([problem,error],"Native site consumer and held group recheck failed");throw error}
   if(failed)throw problem;
   return result as T;
  });
 });
}

/** 🪪️ Resolves only the live collector issued under the same Original invocation. */
export function requireNativeSiteGenerationsV1(value:unknown,invocation:ScriptInvocation,requests?:readonly NativeSiteOutputV1[]):NativeSiteGenerationsV1 {
 const scope=value&&typeof value==="object"?scopes.get(value):undefined;
 if(!scope||scope.invocation!==invocation)throw Error("Live native site generation required");
 live(scope);
 if(requests!==undefined){
  const authority=readNativeCallerAuthorityV1(invocation.capabilities),root=repositoryCachePartitionRootDataV1(authority.originalRoot,"products");
  const rows=selected(scope,outputs(requests,root));
  if(rows.length!==scope.outputs.length)throw Error("Exact native site generation inputs required");
 }
 return value as NativeSiteGenerationsV1;
}

/** 🎫️ Retains producer reports as data until an issued held group proves the same generation. */
export async function withNativeSiteGenerationsV1<T>(
 invocation:ScriptInvocation,control:ResourceLeaseControl,value:unknown,body:(collector:NativeSiteGenerationsV1)=>Promise<T>,
):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);
 const authority=readNativeCallerAuthorityV1(invocation.capabilities);
 const arguments_=(authority.original as {arguments?:readonly string[]}).arguments;
 if(!arguments_||!nativeBrowserSiteSelectionV1(arguments_)||authority.original.buildMode!=="release"||authority.repositoryRoot!==authority.originalRoot||authority.sourceRoot!==authority.repositoryRoot||authority.codeRoot!==authority.repositoryRoot||validateJsonSchemaSubset(schema,value).length||typeof body!=="function")throw Error("Exact release native site generation declaration required");
 const root=repositoryCachePartitionRootDataV1(authority.originalRoot,"products"),declared=outputs((value as Declaration).outputs,root);
 const scope:Scope={invocation,control,outputs:declared,accepted:new Map(),reserved:new Set(),active:true,accepting:true,work:[]};
 const collector=Object.freeze<NativeSiteGenerationsV1>({
  produce:(rows,producer)=>produce(scope,root,rows,producer),
  use:<R>(group:RepositoryArtifactGroupReaderV1,run:()=>Promise<R>)=>consume(scope,group,run,false),
  useSubset:<R>(group:RepositoryArtifactGroupReaderV1,run:()=>Promise<R>)=>consume(scope,group,run,true),
 });
 scopes.set(collector,scope);
 let result:T|undefined,failed=false,problem:unknown;
 try{result=await body(collector)}catch(error){failed=true;problem=error}
 scope.accepting=false;
 const unfinished=scope.work.some(row=>!row.settled);
 await Promise.allSettled(scope.work.map(row=>row.promise));
 const detached=unfinished||scope.work.some(row=>!row.observed);
 let finalFailed=false,finalProblem:unknown;
 try{live(scope)}catch(error){finalFailed=true;finalProblem=error}
 scope.active=false;scopes.delete(collector);
 const failures:unknown[]=[];if(failed)failures.push(problem);if(detached)failures.push(Error("Detached native site generation work refused"));if(finalFailed)failures.push(finalProblem);
 if(failures.length>1)throw new AggregateError(failures,"Native site scope and work failed");
 if(failures.length)throw failures[0];
 return result as T;
}

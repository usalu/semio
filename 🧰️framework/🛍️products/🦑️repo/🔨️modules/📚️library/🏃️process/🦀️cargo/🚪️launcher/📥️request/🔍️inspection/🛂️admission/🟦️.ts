import {AsyncLocalStorage} from "node:async_hooks";
import {createHash} from "node:crypto";
import {readLiveHostGrantV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import {systemAncestryV1} from "../../../../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts";
import type {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../../../🏗️build/🌡️host-capacity/🟦️.ts";
import {lstat,realpath} from "node:fs/promises";
import {readPhysicalFileV1,type FileObservationControlV1} from "../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import {isAbsolute,relative,resolve,sep} from "node:path";
import {readRepositoryCargoLaunchV1,type RepositoryCargoLaunchV1} from "../../🟦️.ts";
import {isolatedCargoInspectionV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

type Admission=Readonly<{workspace:string;cwd:string;manifest:string;configurationFile:string;identity:string;args:string;configuration:RepositoryCargoLaunchV1["configuration"]}>;
const admitted=new AsyncLocalStorage<{reference:Admission;grant:string;live:boolean}>();
export const cargoInspectionCapacityV1=schema.definitions.Capacity.const;
type HostPolicy=typeof BUILD_HOST_CAPACITY_POLICY_V1;

const observed=new WeakSet<Admission>();
export const cargoInspectionExpectedBytesV1=schema.definitions.Disk.const.maximumScratchBytes;

const within=(root:string,path:string):boolean=>{
 const distance=relative(root,path);
 return distance!==".."&&!distance.startsWith(".."+sep)&&!isAbsolute(distance);
};
const samePath=(left:string,right:string):boolean=>relative(left,right)==="";
const missing=(error:unknown):never|undefined=>{
 if((error as NodeJS.ErrnoException)?.code==="ENOENT")return;
 throw error;
};
const physicalDirectory=async(path:string):Promise<boolean>=>{
 const facts=await lstat(path);
 return facts.isDirectory()&&!facts.isSymbolicLink()&&samePath(path,await realpath(path));
};

/** 🧰 Recognizes the repository environment entries that metadata reads without running a compiler. */
export function cargoInspectionConfigurationV1(source:string):boolean{
 const config=Bun.TOML.parse(source) as Record<string,unknown>,env=config.env;
 return !Object.hasOwn(config,"include")&&(env===undefined||env!==null&&typeof env==="object"&&!Array.isArray(env)
  && Object.keys(env).every(name=>schema.definitions.ConfigurationEnvironment.const.includes(name)));
}

const observation=schema.definitions.Observation.const;
const identityOf=(row:Awaited<ReturnType<typeof lstat>>):string=>[row.dev,row.ino,row.mode,row.nlink,row.size,row.mtimeMs,row.ctimeMs].join(":");

async function physicalDocument(path:string,control:FileObservationControlV1):Promise<Readonly<{text:string;identity:string}>|undefined>{
 const before=await lstat(path);
 if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1||before.size>control.maxBytes||!samePath(path,await realpath(path)))return;
 const {claim,bytes}=await readPhysicalFileV1(path,control),identity=identityOf(before);
 if(identity!==identityOf(await lstat(path)))return;
 return {text:new TextDecoder("utf-8",{fatal:true}).decode(bytes),identity:identity+":"+claim.sha256};
}

async function physicalConfiguration(workspace:string,cwd:string,control:FileObservationControlV1):Promise<Readonly<{path:string;identity:string}>|undefined>{
 const canonical=resolve(workspace,".cargo/config.toml");
 let selected:Readonly<{path:string;identity:string}>|undefined;
 for(let current=cwd;;current=resolve(current,"..")){
  if(control.cancelled()||control.remainingMs()<=0)return;
  for(const name of ["config","config.toml"]){
   const path=resolve(current,".cargo",name);
   if(!await lstat(path).catch(missing))continue;
   if(!samePath(path,canonical))return;
   const source=await physicalDocument(path,control);
   if(!source||!cargoInspectionConfigurationV1(source.text))return;
   selected={path,identity:source.identity};
  }
  if(resolve(current,"..")===current)break;
 }
 return selected;
}

function ownsInspectionWorkspace(source:string):boolean{
 const manifest=Bun.TOML.parse(source) as {workspace?:{metadata?:{semio?:{repository?:unknown}}};package?:{workspace?:unknown;metadata?:{semio?:{preparation?:unknown}}}};
 return manifest.workspace!==undefined&&manifest.workspace!==null&&typeof manifest.workspace==="object"
  && !Array.isArray(manifest.workspace)&&manifest.workspace.metadata?.semio?.repository===undefined
  && manifest.package?.workspace===undefined&&manifest.package?.metadata?.semio?.preparation===undefined;
}

async function physicalInspection(workspace:string,cwd:string,request:RepositoryCargoLaunchV1,signal?:AbortSignal):Promise<Admission|undefined>{
 const inspection=isolatedCargoInspectionV1(request);
 if(!inspection)return;
 const deadline=performance.now()+observation.maximumMilliseconds,control={
  maxBytes:observation.maximumDocumentBytes,maxWork:observation.maximumWork,chunkBytes:observation.chunkBytes,
  cancelled:()=>signal?.aborted===true,remainingMs:()=>deadline-performance.now(),onProgress:()=>undefined,
 };
 if(control.cancelled())return;
 workspace=resolve(workspace);
 cwd=resolve(cwd);
 const manifest=resolve(cwd,inspection.manifest);
 if(!within(workspace,cwd)||!within(workspace,manifest)||!await physicalDirectory(workspace)||!await physicalDirectory(cwd))return;
 const selected=await physicalDocument(manifest,control),config=await physicalConfiguration(workspace,cwd,control);
 if(!selected||!config||control.cancelled()||!ownsInspectionWorkspace(selected.text))return;
 return Object.freeze({workspace,cwd,manifest,configurationFile:config.path,identity:selected.identity+";"+config.identity,args:JSON.stringify(request.cargo),configuration:request.configuration});
}

/** 📐 Proposes only the narrow physical request for the ordinary outer disk gate. */
export async function isolatedCargoInspectionAdmissionV1(args:readonly string[],workspace:string,cwd:string,environment:Readonly<Record<string,string|undefined>>,signal?:AbortSignal):Promise<Admission|undefined>{
 if(args[0]!=="cargo")return;
 try{
  const reference=await physicalInspection(workspace,cwd,readRepositoryCargoLaunchV1(args.slice(1),environment),signal);
  if(reference)observed.add(reference);
  return reference;
 }catch{return;}
}

/** 🎟️ Carries the actual successful disk booking in this process, never in the caller's environment. */
export function withIsolatedCargoInspectionAdmissionV1<T>(reference:Admission,grant:string,body:()=>Promise<T>):Promise<T>{
 if(!observed.delete(reference))throw Error("Actual Cargo inspection observation required");
 const scope={reference,grant,live:true};
 return admitted.run(scope,async()=>{try{return await body();}finally{scope.live=false;}});
}

/** 🪢 Rechecks the same selected physical request before using the narrow tooling effect. */
export async function requireIsolatedCargoInspectionAdmissionV1(workspace:string,cwd:string,request:RepositoryCargoLaunchV1,signal?:AbortSignal):Promise<Admission|undefined>{
 const scope=admitted.getStore();
 if(!scope)return;
 if(!scope.live)throw Error("Cargo inspection disk admission retired");
 const prior=scope.reference,actual=await physicalInspection(workspace,cwd,request,signal);
 if(!actual||!samePath(actual.workspace,prior.workspace)||!samePath(actual.cwd,prior.cwd)||!samePath(actual.manifest,prior.manifest)||actual.identity!==prior.identity||actual.args!==prior.args||actual.configuration!==prior.configuration)throw Error("Cargo inspection changed since its physical disk admission");
 return actual;
}

/** 🏷️ Binds the normal live booking to exact physical source and Cargo argv across the Script process boundary. */
export function cargoInspectionGrantLabelV1(reference:Admission):string{
 return cargoInspectionCapacityV1.prefix+createHash("sha256").update(JSON.stringify(reference)).digest("hex");
}

/** 📫 Supplies only the actual booking that encloses issuance of a new Original. */
export function cargoInspectionOriginalGrantV1():string|undefined{
 const scope=admitted.getStore();
 return scope?.live?scope.grant:undefined;
}

export function cargoInspectionGrantMatchesV1(environment:Readonly<Record<string,string|undefined>>,grant:string,reference:Admission,policy:HostPolicy):boolean{
 if(environment.SEMIO_HOST_CAPACITY_GRANT!==grant)return false;
 const row=readLiveHostGrantV1(environment,grant,policy);
 return row?.operation===cargoInspectionCapacityV1.operation&&row.jobs===cargoInspectionCapacityV1.jobs
  && row.label===cargoInspectionGrantLabelV1(reference)&&row.lentSinceMs===undefined&&!row.quiet
  && row.reservedMegabytes>=policy.kinds.script.megabytes&&row.cpu>=policy.kinds.script.cpu
  && (row.pid===process.pid||systemAncestryV1().some(ancestor=>ancestor.pid===row.pid));
}

/** 🔏 Re-observes the same source and admits it only under the captured Original’s still-live booking. */
export async function requireGrantedCargoInspectionV1(workspace:string,cwd:string,request:RepositoryCargoLaunchV1,grant:string,environment:Readonly<Record<string,string|undefined>>,policy:HostPolicy,signal:AbortSignal):Promise<Admission>{
 const selected=await physicalInspection(workspace,cwd,request,signal);
 if(!selected||!cargoInspectionGrantMatchesV1(environment,grant,selected,policy))throw Error("Exact live Cargo inspection grant and physical request required");
 return selected;
}

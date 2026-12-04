import {existsSync,readdirSync,statSync} from "node:fs";
import {join} from "node:path";
import budget from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import manager from "../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🧬️schema/🔣️.json" with {type:"json"};
import {validateDoctorV1,type DependencyScopeFactsV1,type DoctorFactsV1} from "../../🟦️.ts";
import {profilePhaseV1} from "../../../⏱️profile/🟨️.mjs";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {readJsonFileV1} from "../../🔌️ports/🟦️.ts";
import {readUnderImageLeaseV1} from "../💾️storage/🔒️image-lease/🟦️.ts";
import type {DoctorProbeResultV1,DoctorProbeV1} from "../📋️contract/🟦️.ts";

const dependencyInputsV1=async():Promise<readonly string[]>=>{const manager=(await import("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/📚️catalog/🟦️.ts")).selectPackageManagerV1("javascript");return [...manager.manifestFileNames(),manager.primaryLockName(),...manager.configurationNames("scope")];};
const READY="bindings.json",KEY=/^[a-f0-9]{20}$/u;
type Pointer=Readonly<{version?:unknown;purpose?:unknown;scope?:unknown;generation?:unknown;publishedAtMs?:unknown;bytes?:unknown;retired?:unknown}>;

const mtime=(path:string):number|null=>{try{return statSync(path).mtimeMs;}catch{return null;}};

/** 📦️ The published dependency generations per scope: whether each pointer reaches a finished generation, whether the scope's own inputs changed after publication, and how many superseded or unfinished generations lie around. */
export const dependenciesProbeV1:DoctorProbeV1=Object.freeze({
 area:"dependencies",phase:1,
 async read(ports){
  const held=await readUnderImageLeaseV1(ports,budget.partitions.dependencies.directory,async(directory):Promise<DoctorProbeResultV1>=>{
  const mount=join(directory,"m");
  if(!existsSync(mount))return {unavailable:"The dependency image is not attached or was never created"};
  const native=ports.environment.SEMIO_DOCTOR_DEPENDENCY_READER;
  if(native){
   const {argument,maximumRequestBytes,maximumResultBytes}=schema.definitions.Protocol.const;
   const selector=manager.$defs.Protocol.const.selectionEnvironment.replace("{ECOSYSTEM}","JAVASCRIPT");
   const input=JSON.stringify({version:1,checkout:ports.root,mount,manager:ports.environment[selector]||null,now:ports.now()});
   if(Buffer.byteLength(input)>maximumRequestBytes)throw Error("Bounded dependency observation request required");
   const output=await profilePhaseV1("tool.doctor.dependencies.native",()=>ports.command(native,[argument,input],{
    signal:ports.signal,maximumBytes:maximumResultBytes+1,
   }));
   ports.signal.throwIfAborted();
   const dependencies=JSON.parse(output) as NonNullable<DoctorFactsV1["dependencies"]>;
   if(validateDoctorV1("DependenciesFacts",dependencies).length)throw Error("Closed native dependency facts required");
   return {sections:{dependencies}};
  }
  const pointerDirectory=join(mount,"pointer"),generations=join(mount,"j"),now=ports.now();
  let names:string[]=[];try{names=readdirSync(pointerDirectory).filter(name=>name.endsWith(".pointer.json")).sort();}catch{}
  const INPUTS=names.length===0?[]:await dependencyInputsV1();
  const scopes:DependencyScopeFactsV1[]=[],referenced=new Set<string>(),sizes:number[]=[];
  for(const name of names){
   const pointer=readJsonFileV1(join(pointerDirectory,name),65536) as Pointer|undefined;
   if(!pointer||pointer.version!==1||pointer.purpose!=="dependency-generation-pointer"||typeof pointer.scope!=="string"||typeof pointer.generation!=="string"||!/^[a-f0-9]{20,64}$/u.test(pointer.generation))continue;
   const key=pointer.generation.slice(0,20),directory=join(generations,key);referenced.add(key);
   if(typeof pointer.bytes==="number")sizes.push(pointer.bytes);
   for(const row of Array.isArray(pointer.retired)?pointer.retired:[]){const id=typeof row==="string"?row:(row as {generation?:unknown})?.generation;if(typeof id==="string"&&id.length>=20)referenced.add(id.slice(0,20));}
   const published=typeof pointer.publishedAtMs==="number"?pointer.publishedAtMs:now,base=pointer.scope==="."?ports.root:join(ports.root,pointer.scope);
   const newer=INPUTS.find(file=>{const time=mtime(join(base,file));return time!==null&&time>published+2000;});
   scopes.push({scope:pointer.scope,generation:pointer.generation,directory:!existsSync(directory)?"missing":existsSync(join(directory,READY))?"ready":"unready",inputsNewer:newer===undefined?null:(pointer.scope==="."?newer:pointer.scope+"/"+newer)});
  }
  let orphans=0,unready=0,oldest:number|null=null;
  try{
   for(const entry of readdirSync(generations,{withFileTypes:true})){
    if(!entry.isDirectory()||!KEY.test(entry.name)||referenced.has(entry.name))continue;
    const path=join(generations,entry.name);
    if(existsSync(join(path,READY)))orphans++;
    else{const time=mtime(path);if(time!==null){unready++;const age=Math.max(0,Math.floor((now-time)/1000));if(oldest===null||age>oldest)oldest=age;}}
   }
  }catch{}
  const average=sizes.length?Math.round(sizes.reduce((sum,value)=>sum+value,0)/sizes.length):0;
  return {sections:{dependencies:{pointers:names.length?"present":"absent",scopes,orphans,orphanEstimatedBytes:orphans*average,unready,unreadyOldestSeconds:oldest}}};
  });
  return held==="busy"?{unavailable:"The dependency image is held by a retirement, regrow or detach"}:held;
 },
});

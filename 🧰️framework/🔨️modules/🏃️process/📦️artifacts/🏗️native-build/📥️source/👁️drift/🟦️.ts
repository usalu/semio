import {watch,type FSWatcher} from "node:fs";
import {lstat} from "node:fs/promises";
import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {fileURLToPath} from "node:url";
import {observePhysicalFileV1} from "../../../../../📁️filesystem/🧾️observation/🟦️.ts";
import {ConcurrentEditErrorV1,churnProtocolV1,type ConcurrentEditReasonV1} from "../../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../🔒️leases/🎛️control/🟦️.ts";
import limits from "./🔣️.json" with {type:"json"};
import diagnosticSchema from "./🧬️diagnostic.json" with {type:"json"};

export type CargoAdmittedSourceV1=Readonly<{path:string;digest:string}>;
export type CargoSourceDriftV1=Readonly<{path:string;expected:string;observed:string}>;

/** 🧭️ Escapes retries that retain the stale source snapshot so its owner can recapture. */
export function liveCargoOriginDriftV1(path:string,detail:string,reason:ConcurrentEditReasonV1="input"):ConcurrentEditErrorV1{return new ConcurrentEditErrorV1(reason,path,detail,churnProtocolV1().profiles.build.rank);}

/** 🧾️ Preserves the digest evidence within the bounded concurrent-edit detail. */
export function liveCargoOriginMismatchV1(mismatch:CargoSourceDriftV1):ConcurrentEditErrorV1{return liveCargoOriginDriftV1(mismatch.path,"Live compiler source differs from retained snapshot: "+JSON.stringify({expected:mismatch.expected,observed:mismatch.observed}));}

/** 🧷️ Records only the admitted path and proved digest pair in the compiler owner's existing progress stream. */
export async function publishCargoSourceDriftV1(control:Pick<ResourceLeaseControl,"publish">,mismatch:CargoSourceDriftV1):Promise<void>{
  const record={version:1,path:mismatch.path,expected:mismatch.expected,observed:mismatch.observed};
  if(record.expected===record.observed||validateJsonSchemaSubset(diagnosticSchema,record).length)return;
  try{await control.publish({resource:"cargo:running-source-digest-mismatch:"+JSON.stringify(record),mode:"shared",elapsedMs:0});}catch{}
}

/** 🔭️ Uses file events and a rolling metadata scan as hints to compare stable bytes against the admitted plan during compilation.
 * A callback returning false declines the mismatch and keeps the watcher active.
 * @see ./🔣️.json */
export function watchCargoSourceDriftV1(inputs:Iterable<CargoAdmittedSourceV1>,admissionStartedMs:number,onDrift:(mismatch:CargoSourceDriftV1)=>boolean|void,eligible:(path:string)=>boolean=()=>true):(()=>Promise<void>)&{check(path:string):void;add(input:CargoAdmittedSourceV1):void}{
  const directories=new Map<string,Map<string,CargoAdmittedSourceV1>>();
  const paths=new Map<string,CargoAdmittedSourceV1>(),watchers=new Set<FSWatcher>(),queued=new Set<CargoAdmittedSourceV1>(),initial=new Set<string>();
  let stopped=false,selected=0,timer:ReturnType<typeof setTimeout>|undefined,reading:Promise<void>|undefined;
  let metadataTimer:ReturnType<typeof setTimeout>|undefined,scanning:Promise<void>|undefined,offset=0;
  for(const input of inputs){
    if(selected++===limits.maximumInputs)break;
    if(paths.has(input.path))continue;
    paths.set(input.path,input);
    const directory=dirname(input.path),name=basename(input.path).normalize("NFC");
    let files=directories.get(directory);
    if(!files){
      if(directories.size===limits.maximumDirectories)continue;
      directories.set(directory,files=new Map());
    }
    if(!files.has(name))files.set(name,input);
  }
  const roster=[...paths.values()],metadataCutoff=admissionStartedMs-limits.metadataClockToleranceMs;
  function enqueue(input:CargoAdmittedSourceV1):void{
    if(stopped||!eligible(input.path)||queued.size>=limits.maximumQueuedInputs)return;
    queued.add(input);
    schedule();
  }
  function scheduleMetadata():void{
    if(stopped||!roster.length)return;
    metadataTimer=setTimeout(()=>{
      metadataTimer=undefined;
      scanning=scanMetadata().finally(()=>{scanning=undefined;scheduleMetadata();});
    },limits.millisecondsBetweenMetadataBatches);
    metadataTimer.unref();
  }
  async function scanMetadata():Promise<void>{
    for(let count=0;count<Math.min(limits.metadataBatchSize,roster.length)&&!stopped;count++){
      const input=roster[offset]!;
      offset=(offset+1)%roster.length;
      const stat=await lstat(input.path).catch(()=>undefined);
      if(initial.has(input.path)||stat?.isFile()&&Math.max(stat.mtimeMs,stat.ctimeMs)>=metadataCutoff)enqueue(input);
    }
  }
  function schedule():void{
    if(stopped||timer||reading||!queued.size)return;
    timer=setTimeout(()=>{
      timer=undefined;
      const input=queued.values().next().value!;
      queued.delete(input);
      reading=check(input).finally(()=>{reading=undefined;schedule();});
    },limits.millisecondsBetweenReads);
    timer.unref();
  }
  async function check(input:CargoAdmittedSourceV1):Promise<void>{
    initial.delete(input.path);
    const end=performance.now()+limits.millisecondsPerRead;
    const claim=await observePhysicalFileV1(input.path,{
      maxBytes:limits.maximumReadBytes,
      maxWork:Math.ceil(limits.maximumReadBytes/limits.readChunkBytes)+5,
      chunkBytes:limits.readChunkBytes,
      cancelled:()=>stopped,
      remainingMs:()=>end-performance.now(),
      onProgress:()=>{},
    }).catch(()=>undefined);
    if(!stopped&&claim&&claim.sha256!==input.digest&&onDrift({path:input.path,expected:input.digest,observed:claim.sha256})!==false)close();
  }
  function close():void{
    stopped=true;
    if(timer)clearTimeout(timer);
    if(metadataTimer)clearTimeout(metadataTimer);
    queued.clear();
    for(const watcher of watchers)watcher.close();
    watchers.clear();
  }
  function watchDirectory(directory:string,files:Map<string,CargoAdmittedSourceV1>):void{
    try{
      const watcher=watch(directory,{persistent:false},(_event,name)=>{
        if(stopped||!name)return;
        const input=files.get(name.normalize("NFC"));
        if(input)enqueue(input);
      });
      watchers.add(watcher);
      watcher.on("error",()=>{watchers.delete(watcher);watcher.close();});
    }catch{}
  }
  for(const [directory,files] of directories)watchDirectory(directory,files);
  scheduleMetadata();
  return Object.assign(async()=>{close();await Promise.all([reading,scanning]);},{check:(path:string)=>{const input=paths.get(path);if(input){initial.add(path);enqueue(input);}},add:(input:CargoAdmittedSourceV1)=>{if(stopped||paths.has(input.path)||paths.size>=limits.maximumInputs)return;paths.set(input.path,input);roster.push(input);const directory=dirname(input.path),name=basename(input.path).normalize("NFC");let files=directories.get(directory);if(!files&&directories.size<limits.maximumDirectories){directories.set(directory,files=new Map());watchDirectory(directory,files);}files?.set(name,input);initial.add(input.path);enqueue(input);if(!metadataTimer&&!scanning)scheduleMetadata();}});
}

/** 🔒️ Maps the selected workspace lock only when its regular-file digest is in the authenticated snapshot. */
export function selectedLiveCargoWorkspaceLockV1(origin:Readonly<{workspace:string}>|undefined,snapshot:string,workspace:string|undefined,resolverLock:boolean,rows:ReadonlyMap<string,string>):CargoAdmittedSourceV1|undefined{
 if(!origin||!workspace||resolverLock)return;
 const tail=relative(resolve(snapshot),join(resolve(workspace),"Cargo.lock"));
 if(!tail||isAbsolute(tail)||tail===".."||tail.startsWith(".."+sep))return;
 const digest=rows.get(tail.split(sep).join("/"));
 if(!digest)return;
 return Object.freeze({path:join(resolve(origin.workspace),tail),digest});
}

/** 🎯️ Selects only an announced fresh workspace target backed by the admitted snapshot roster. */
export function announcedLiveCargoSourceV1(origin:Readonly<{workspace:string}>|undefined,snapshot:string,build:string,target:string,admitted:ReadonlyMap<string,string>,rows:ReadonlyMap<string,string>,message:any):CargoAdmittedSourceV1|undefined{
 if(!origin||message.reason!=="compiler-artifact"||message.fresh!==false||typeof message.package_id!=="string"||!message.package_id.startsWith("path+file:")||!Array.isArray(message.target?.kind)||message.target.kind.includes("custom-build")||typeof message.target.src_path!=="string"||!isAbsolute(message.target.src_path)||!Array.isArray(message.filenames)||!message.filenames.every((file:unknown)=>typeof file==="string"))return;
 const inside=(root:string,path:string)=>{const tail=relative(root,path);return tail!==""&&!isAbsolute(tail)&&tail!==".."&&!tail.startsWith(".."+sep);};
 let packagePath:string;try{packagePath=resolve(fileURLToPath(message.package_id.slice(5).split("#")[0]!));}catch{return;}
 const source=resolve(message.target.src_path),tail=relative(snapshot,source),digest=admitted.get(source);
 if(!inside(snapshot,packagePath)||!inside(snapshot,source)||inside(build,source)||inside(target,source)||!digest||rows.get(tail.split(sep).join("/"))!==digest)return;
 return Object.freeze({path:join(resolve(origin.workspace),tail),digest});
}

type FailedCargoUnitV1=Readonly<{id:string;packageId:string;provenance:Readonly<{kind:string}>;sourceInputs:readonly CargoAdmittedSourceV1[];dependencies:readonly Readonly<{unit:string}>[]}>;

/** 🧭️ Accepts only actual Cargo compiler error package IDs already present in the admitted workspace graph. */
export function recordFailedCargoPackageV1(message:any,units:readonly FailedCargoUnitV1[],failed:Set<string>):void{
 if(message?.reason==="compiler-message"&&message.message?.level==="error"&&typeof message.package_id==="string"&&units.some(unit=>unit.provenance.kind==="workspace"&&unit.packageId===message.package_id))failed.add(message.package_id);
}

/** 🔍️ Checks authenticated admitted sources after an ordinary failed compiler exit. */
export async function failedLiveCargoSourceV1(snapshot:string,origin:string,admitted:ReadonlyMap<string,string>,rows:ReadonlyMap<string,string>,units:readonly FailedCargoUnitV1[],failed:ReadonlySet<string>,cancelled:()=>boolean,observe:(path:string)=>Promise<{sha256:string}>):Promise<CargoSourceDriftV1|undefined>{
 const byId=new Map(units.map(unit=>[unit.id,unit])),queue=units.filter(unit=>unit.provenance.kind==="workspace"&&failed.has(unit.packageId)),visited=new Set<string>(),priority:string[]=[];
 for(let index=0;index<queue.length;index++){
  const unit=queue[index]!;if(visited.has(unit.id))continue;visited.add(unit.id);
  if(unit.provenance.kind==="workspace")for(const input of unit.sourceInputs)priority.push(input.path);
  for(const edge of unit.dependencies){const next=byId.get(edge.unit);if(next&&!visited.has(next.id))queue.push(next);}
 }
 let checked=0;const seen=new Set<string>();
 function* candidates():Iterable<string>{yield* priority;yield* admitted.keys();}
 for(const source of candidates()){
  if(cancelled()||checked>=limits.maximumInputs)return;
  if(seen.has(source))continue;seen.add(source);
  const digest=admitted.get(source);if(digest===undefined)continue;
  const tail=relative(resolve(snapshot),resolve(source));
  if(!tail||isAbsolute(tail)||tail===".."||tail.startsWith(".."+sep)||rows.get(tail.split(sep).join("/"))!==digest)continue;
  checked++;
  const path=join(resolve(origin),tail);
  let claim:{sha256:string};try{claim=await observe(path);}catch{continue;}
  if(cancelled())return;
  if(claim.sha256!==digest)return {path,expected:digest,observed:claim.sha256};
 }
}

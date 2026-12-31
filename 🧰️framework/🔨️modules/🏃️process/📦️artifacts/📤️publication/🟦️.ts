import { REAL_REPLACE_FILESYSTEM_V1,processAliveV1,replaceFileV1,type ReplaceHostV1 } from "./⚛️replace/🟦️.ts";
import { existsSync, lstatSync, readdirSync, constants, mkdirSync, rmSync, renameSync } from "node:fs";
import { createHash } from "node:crypto";
import { open,lstat,realpath,opendir,rmdir } from "node:fs/promises";
import{withArtifactSourceCaptureV1,artifactCaptureEntriesV1,artifactCaptureDirectoryV1,recheckArtifactCaptureV1,withArtifactCapturedFileV1,commitArtifactCaptureV1,commitArtifactCaptureInPlaceV1,prepareArtifactCaptureCommitV1,drainArtifactCaptureV1,writeArtifactCaptureManifestV1,type ArtifactSourceCaptureV1}from"./📥️sources/📦️capture/🟦️.ts";
import{withArtifactDescriptorSlotV1}from"./📥️sources/🟦️.ts";
import{readArtifactPublicationManifestV1,type ArtifactPublicationManifestV1}from"./📋️manifest/🟦️.ts";
import { waitingDelayV1 as delay } from "../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import { basename, dirname, resolve, join, isAbsolute, relative } from "node:path";
import { acquireResourceLease, captureResourceLeaseWriterProofV1, requireResourceLeaseWriterProofV1, requireResourceLeaseReadCustodyV1, resourceLeasePathV1, checkResourceLeaseControl, ResourceLeaseTimeoutErrorV1, type ResourceLease, type ResourceLeaseAdmissionTimeoutV1, type ResourceLeaseControl, type ResourceLeaseWriterProofV1, type LeaseWait } from "../../🔒️leases/🟦️.ts";

import{requireIssuedResourceControlV1,requireIssuedResourceControlInvocationV1,requireAcceptedPhysicalCleanupControlV1,readAcceptedPhysicalCleanupV1,beginAcceptedPhysicalCleanupV1,checkAcceptedPhysicalCleanupV1}from"../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import type{ScriptInvocation}from"../../🧭️routing/📥️invocation/🟦️.ts";
import type{AcceptedPhysicalCleanupV1}from"../../🧭️routing/📥️invocation/🏃️process/🧹️cleanup/🟦️.ts";
import {refuseProcessV1,PROCESS_TEXTS_V1} from "../../📖️texts/🟦️.ts";
import {textV1} from "../../🏗️build/🗣️language/📖️catalog/🟦️.ts";
import freshAdmission from "./🧬️schema/🚪️fresh-admission.json" with {type:"json"};

export type PublishedArtifactGenerationV1=Readonly<{path:string;owner:string;files:readonly Readonly<{path:string;sha256:string;bytes:number}>[]}>;
declare const publishedProofBrand:unique symbol;
export type PublishedArtifactProofV1=Readonly<{readonly [publishedProofBrand]:true}>;
const publishedProofs=new WeakMap<object,{live:boolean;control:ResourceLeaseControl;generation:PublishedArtifactGenerationV1}>();
/** 🪪️ Resolves only the original live publisher callback under its issued invocation. */
export function requirePublishedArtifactGenerationV1(proof:unknown,invocation:ScriptInvocation):PublishedArtifactGenerationV1{const scope=proof&&typeof proof==="object"?publishedProofs.get(proof):undefined;if(!scope?.live)throw Error("Live published generation proof required");requireIssuedResourceControlInvocationV1(scope.control,invocation);checkResourceLeaseControl(scope.control);return scope.generation;}
declare const settledProofBrand:unique symbol;
/** 🧾️ Observes the inspected generation only during the original held publication callback. */
export type SettledArtifactProofV1=Readonly<{readonly [settledProofBrand]:true}>;
const settledProofs=new WeakMap<object,{live:boolean;control:ResourceLeaseControl;generation:PublishedArtifactGenerationV1}>();
/** 🔐️ Resolves only a live post-inspection observation under its issued invocation. */
export function requireSettledArtifactGenerationV1(proof:unknown,invocation:ScriptInvocation):PublishedArtifactGenerationV1{const scope=proof&&typeof proof==="object"?settledProofs.get(proof):undefined;if(!scope?.live)throw Error("Live settled generation observation required");requireIssuedResourceControlInvocationV1(scope.control,invocation);checkResourceLeaseControl(scope.control);return scope.generation;}
export type ArtifactPublicationOptions = { readonly control?: ResourceLeaseControl; readonly signal?: AbortSignal; readonly leaseDirectory: string; readonly timeoutMs?: number; readonly immutable?: boolean; readonly onWait?: (progress: LeaseWait) => void; readonly beforeCommit?: () => Promise<void>; readonly onPublished?: (generation:PublishedArtifactGenerationV1,proof:PublishedArtifactProofV1)=>Promise<void>; readonly onSettled?: (generation:PublishedArtifactGenerationV1,proof:SettledArtifactProofV1)=>Promise<void> };

/** 🧮️ Compares file bytes in bounded async chunks while honoring publication cancellation. */
async function haveIdenticalBytes(capture:ArtifactSourceCaptureV1,name:string,destination:string,signal:AbortSignal,control?:ResourceLeaseControl):Promise<boolean>{
 return withArtifactCapturedFileV1(capture,name,async(read,entry)=>withArtifactDescriptorSlotV1(async()=>{const before=await lstat(destination,{bigint:true});if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size!==BigInt(entry.byteLength))return false;const right=await open(destination,constants.O_RDONLY|(constants.O_NOFOLLOW??0)),same=(row:typeof before)=>row.isFile()&&row.dev===before.dev&&row.ino===before.ino&&row.size===before.size&&row.mode===before.mode&&row.nlink===1n&&row.mtimeNs===before.mtimeNs&&row.ctimeNs===before.ctimeNs;let identical=false,failed=false,primary:unknown;try{if(!same(await right.stat({bigint:true})))throw Error("Published artifact descriptor changed during comparison");identical=await(async()=>{const rightBytes=Buffer.allocUnsafe(65536);let offset=0;while(offset<entry.byteLength){signal.throwIfAborted();if(control)checkResourceLeaseControl(control);const length=Math.min(rightBytes.length,entry.byteLength-offset),[left,result]=await Promise.all([read(offset,length),right.read(rightBytes,0,length,offset)]);if(result.bytesRead!==length||!Buffer.from(left).equals(rightBytes.subarray(0,length)))return false;offset+=length;}return(await right.read(rightBytes,0,1,offset)).bytesRead===0;})();if(!same(await right.stat({bigint:true}))||!same(await lstat(destination,{bigint:true})))throw Error("Published artifact identity changed during comparison");}catch(error){failed=true;primary=error;}let closeFailed=false,closeFailure:unknown;try{await right.close();}catch(error){closeFailed=true;closeFailure=error;}if(failed){if(closeFailed)throw new AggregateError([primary,closeFailure],"Artifact comparison and close failed");throw primary;}if(closeFailed)throw closeFailure;return identical;}));
}

/** 🔍️ Recognizes identical owned files without replacing resources already open in consumers. */
async function hasIdenticalArtifacts(staging: string, marker: string, owner: string, capture: ArtifactSourceCaptureV1, metadata:ArtifactPublicationManifestV1|undefined, signal: AbortSignal, control?: ResourceLeaseControl): Promise<boolean> {
  if (!metadata) return false;
  const entries=artifactCaptureEntriesV1(capture),names = entries.map(row=>row.name).sort();
  if (metadata.version !== 1 || metadata.owner !== owner || JSON.stringify(metadata.files) !== JSON.stringify(names)) return false;
  const paths = new Set([marker]);
  for (const name of names) {
    const destination = resolve(staging, name);
    for (let path = destination; path !== resolve(staging); path = dirname(path)) paths.add(relative(staging, path).replaceAll("\\", "/"));
  }
  const inspect = (directory: string): boolean => readdirSync(directory, { withFileTypes: true }).every(entry => {
    signal.throwIfAborted(); if (control) checkResourceLeaseControl(control);
    const path = join(directory, entry.name), name = relative(staging, path).replaceAll("\\", "/");
    return paths.has(name) && !entry.isSymbolicLink() && (entry.isDirectory() ? inspect(path) : entry.isFile());
  });
  if (!inspect(staging)) return false;
  for (const authored of entries) {
    const name=authored.name;
    signal.throwIfAborted(); if (control) checkResourceLeaseControl(control);
    const destination = join(staging, name);
    if (!existsSync(destination)) return false;
    const published = lstatSync(destination);
    if (!published.isFile() || published.isSymbolicLink() || published.nlink!==1 || published.size !== authored.byteLength || (published.mode & 0o777) !== authored.mode || !await haveIdenticalBytes(capture,name,destination,signal,control)) return false;
  }
  return true;
}


/** 🚚️ Waits for transient directory contention while preserving cancellation and bounded recovery. */
async function renameArtifactDirectory(source: string, destination: string, signal: AbortSignal, onWait?: (elapsedMs: number) => void, control?: ResourceLeaseControl, beforeAttempt?: () => Promise<void>): Promise<void> {
  const started = Date.now();
  for (let attempt = 0; ; attempt++) {
    signal.throwIfAborted(); if (control) checkResourceLeaseControl(control);
    await beforeAttempt?.();
    signal.throwIfAborted(); if (control) checkResourceLeaseControl(control);
    try { renameSync(source, destination); return; }
    catch (error) {
      const elapsedMs = Date.now() - started;
      if (!["EPERM", "EACCES", "EBUSY"].includes((error as NodeJS.ErrnoException).code ?? "") || elapsedMs >= 5000) throw error;
      onWait?.(elapsedMs);
      signal.throwIfAborted(); if (control) checkResourceLeaseControl(control);
      try { await delay(Math.min(25 * 2 ** Math.min(attempt, 3), 5000 - elapsedMs, control ? checkResourceLeaseControl(control) ?? 5000 : 5000), undefined, { signal }); }
      catch (error) { signal.throwIfAborted(); if (control) checkResourceLeaseControl(control); throw error; }
    }
  }
}

/** 🧱️ Reuses identical owned artifacts or replaces their tree with rollback on publication failure. */
export function stageArtifacts(staging:string,owner:string,files:ReadonlyMap<string,string>,options:ArtifactPublicationOptions):Promise<void>{return withArtifactSourceCaptureV1(resolve(staging),files,{...options,owner},capture=>executeArtifactPublicationV1(staging,owner,capture,options));}

/** 🔏️ Publishes only a retained source capture that matches the verified compiler observation. */
export function stageVerifiedArtifactsV1(staging:string,owner:string,files:ReadonlyMap<string,string>,expected:ReadonlyMap<string,string>,options:ArtifactPublicationOptions):Promise<void>{
 const hashes=new Map(expected);
 return withArtifactSourceCaptureV1(resolve(staging),files,{...options,owner},capture=>{
  for(const row of artifactCaptureEntriesV1(capture)){
   if(!hashes.has(row.name))throw Error("Captured publication file lacks a verified digest: "+row.name);
   if(hashes.get(row.name)!==row.sha256)throw Error("Artifact publication bytes differ from verified compiler observation: "+row.name);
   hashes.delete(row.name);
  }
  if(hashes.size)throw Error("Verified compiler observation lacks a captured publication file");
  return executeArtifactPublicationV1(staging,owner,capture,options);
 });
}

type ArtifactPublicationWritersV1 = Readonly<{capture:ResourceLeaseWriterProofV1;destination:ResourceLeaseWriterProofV1}>;
type StageWithPublicationWritersV1 = (owner:string,files:ReadonlyMap<string,string>,options:ArtifactPublicationOptions&{control:ResourceLeaseControl})=>Promise<void>;

/** 🗝️ Retains both fresh publication writers with a bounded directory wait and a single destination lock attempt. */
export async function withFreshArtifactPublicationWritersV1<T>(destination:string,leaseDirectory:string,control:ResourceLeaseControl,body:(stage:StageWithPublicationWritersV1)=>Promise<T>):Promise<T>{
  requireIssuedResourceControlV1(control);
  if(!isAbsolute(leaseDirectory)||!isAbsolute(destination)||resolve(destination)!==destination)throw Error("Exact fresh publication destination required");
  leaseDirectory=resolve(leaseDirectory);
  const leases:ResourceLease[]=[],failures:unknown[]=[];
  const acquire=async(resource:string)=>{
    for (let attempt = 1; ; attempt++) {
      try {
        const lease = await acquireResourceLease({
          directory: leaseDirectory, resource, mode: "exclusive", control,
          signal: control.signal, timeoutMs: 0,
          admissionPatienceMs: freshAdmission.const.directoryPatienceMilliseconds,
        });
        leases.push(lease);
        return captureResourceLeaseWriterProofV1(lease, leaseDirectory, resource, control);
      } catch (error) {
        if (!(error instanceof ResourceLeaseTimeoutErrorV1) || attempt >= freshAdmission.const.directoryAttempts) throw error;
        const admission: ResourceLeaseAdmissionTimeoutV1 | undefined = Object.getOwnPropertyDescriptor(error, "resourceLeaseAdmission")?.value;
        if (admission?.operation !== "open" || admission.resource !== resource || admission.mode !== "shared") throw error;
      }
    }
  };
  let accepting=true,stage:Promise<void>|undefined,value:T|undefined;
  try{
    const writers={capture:await acquire("artifact-capture:"+destination),destination:await acquire("artifact:"+destination)};
    value=await body((owner,files,options)=>{
      if(!accepting||stage||resolve(options.leaseDirectory)!==leaseDirectory)throw Error("Live originally declared publication destination required");
      stage=stageArtifactsWithWritersV1(destination,owner,files,Object.freeze({...options}),writers);
      void stage.catch(()=>undefined);
      return stage;
    });
  }catch(error){failures.push(error);}
  accepting=false;
  try{await stage;}catch(error){if(!failures.some(value=>Object.is(value,error)))failures.push(error);}
  for(const lease of leases.reverse())try{lease.release();}catch(error){failures.push(error);}
  if(failures.length>1)throw new AggregateError(failures,"Artifact publication and writer release failed");
  if(failures.length)throw failures[0];
  return value as T;
}

/** 🔑️ Publishes through the original capture and destination transactions before their shared owner releases either. */
function stageArtifactsWithWritersV1(staging:string,owner:string,files:ReadonlyMap<string,string>,options:ArtifactPublicationOptions&{control:ResourceLeaseControl},writers:ArtifactPublicationWritersV1):Promise<void>{
  staging=resolve(staging);
  const resource="artifact:"+staging;
  requireResourceLeaseWriterProofV1(writers.destination,{directory:options.leaseDirectory,resource,path:resourceLeasePathV1(options.leaseDirectory,resource)},options.control);
  return withArtifactSourceCaptureV1(staging,files,{...options,owner},capture=>executeArtifactPublicationV1(staging,owner,capture,options,undefined,writers.destination),writers.capture);
}

/** 🛟️ Requires the exact pre-funded token and body authority before accepting the actual publication writer. */
export function stageOwnedArtifactsV1(staging:string,owner:string,files:ReadonlyMap<string,string>,options:ArtifactPublicationOptions&Readonly<{control:ResourceLeaseControl;cleanup:AcceptedPhysicalCleanupV1}>):Promise<void>{const captured=Object.freeze({...options}),facts=readAcceptedPhysicalCleanupV1(captured.cleanup);requireAcceptedPhysicalCleanupControlV1(captured.cleanup,captured.control);if(facts.kind!=="artifact-scratch"||facts.resource!=="artifact:"+resolve(staging))throw Error("Exact artifact publication cleanup enrollment required");return withArtifactSourceCaptureV1(resolve(staging),files,{...captured,owner,cleanup:captured.cleanup},capture=>executeArtifactPublicationV1(staging,owner,capture,captured,captured.cleanup));}

/** 📍️ Recognises the owner marker of a relocated worktree: the same owner below a different absolute root, judged by the relative tail both owners share, so a moved checkout re-owns its artifact directories instead of refusing them. */
export function artifactOwnerRelocatedV1(markerOwner:string,owner:string):boolean{
 if(!isAbsolute(markerOwner)||!isAbsolute(owner))return false;
 const left=markerOwner.split("/"),right=owner.split("/");let shared=0;
 while(shared<left.length&&shared<right.length&&left[left.length-1-shared]===right[right.length-1-shared])shared++;
 return shared>=4&&shared<left.length&&shared<right.length;
}

/** 🧊️ Whether a content-addressed destination already holds exactly these bytes: judged under the shared lease every reader holds too, so an intact generation is reused without ever asking for the exclusive lease a long-lived reader would block. */
async function immutablePublicationSettledV1(staging:string,owner:string,capture:ArtifactSourceCaptureV1,options:ArtifactPublicationOptions,signal:AbortSignal,control?:ResourceLeaseControl):Promise<boolean>{
 const marker=".semio-artifact.json";if(!existsSync(join(staging,marker)))return false;
 const lease=await acquireResourceLease({directory:options.leaseDirectory,resource:"artifact:"+staging,mode:"shared",signal,control,onWait:options.onWait});
 let handed=false;try{const metadata=await readArtifactPublicationManifestV1(staging,{control,signal});if(metadata.owner!==owner||!await hasIdenticalArtifacts(staging,marker,owner,capture,metadata,signal,control))return false;await recheckArtifactCaptureV1(capture);if(options.onPublished||options.onSettled){handed=true;await reportPublishedGenerationV1(staging,owner,artifactCaptureEntriesV1(capture),signal,control!,options.onPublished,options.onSettled,"shared");}return true;}
 catch(error){if(handed)throw error;signal.throwIfAborted();if(control)checkResourceLeaseControl(control);return false;}
 finally{lease.release();}
}

/** ♻️ Whether an unmarked directory is only the leftover of an earlier publication of this very artifact: every entry (no link, no other kind) is one of the files this publication writes or a directory on the way to one, so nothing foreign lives in it. Input that holds any other name stays foreign. */
function supersededUnmarkedLeftoverV1(staging:string,names:readonly string[]):boolean{
 const known=new Set<string>();for(const name of names)for(let path=name;path!=="."&&path!=="";path=dirname(path))known.add(path.replaceAll("\\","/"));
 const inspect=(directory:string):boolean=>readdirSync(directory,{withFileTypes:true}).every(entry=>{const path=join(directory,entry.name),name=relative(staging,path).replaceAll("\\","/");return known.has(name)&&!entry.isSymbolicLink()&&(entry.isDirectory()?inspect(path):entry.isFile());});
 return inspect(staging);
}

/** ♻️ Retires such a leftover under the exclusive lease the publisher holds: an atomic rename into the retire area beside it (the same volume), then the deletion, announced in English and German. The directory is never half-removed in place. */
function retireUnmarkedLeftoverV1(staging:string):void{
 const retired=join(dirname(staging),".retired-"+basename(staging)+"-"+createHash("sha256").update(staging+"\0"+process.pid+"\0"+Date.now()).digest("hex").slice(0,12));
 renameSync(staging,retired);
 process.stderr.write(["en","de"].map(language=>textV1(PROCESS_TEXTS_V1.catalog,"publication.unowned-retired",language,{directory:staging})).join(" | ")+"\n");
 rmSync(retired,{recursive:true,force:true});
}

/** ⚛️ Replaces each published file of an existing artifact directory by renaming a sibling temporary file over it in the same directory, the manifest last, so a reader that opens or executes a name sees the complete old or the complete new bytes and the directory never disappears; files the new set drops are removed afterwards. */
function replaceArtifactFilesInPlaceV1(temporary:string,staging:string,marker:string,names:readonly string[],previous:readonly string[]):void{
 const host:ReplaceHostV1={platform:process.platform,pid:process.pid,alive:processAliveV1,filesystem:REAL_REPLACE_FILESYSTEM_V1};
 for(const name of names)replaceFileV1(join(temporary,name),join(staging,name),host);
 replaceFileV1(join(temporary,marker),join(staging,marker),host);
 for(const name of previous)if(!names.includes(name))rmSync(join(staging,name),{force:true});
 rmSync(temporary,{recursive:true,force:true});
}

/** 🧹️ Removes only empty directories outside the new file ancestry while the destination writer is held. */
async function pruneRetiredArtifactDirectoriesV1(staging:string,names:readonly string[],signal:AbortSignal,control?:ResourceLeaseControl):Promise<void>{
 const keep=new Set<string>();for(const name of names)for(let path=dirname(name);path!=="."&&path!=="";path=dirname(path))keep.add(path.replaceAll("\\","/"));
 let visited=0;
 const visit=async(directory:string):Promise<void>=>{
  signal.throwIfAborted();if(control)checkResourceLeaseControl(control);
  const stream=await opendir(directory);
  for await(const entry of stream){
   signal.throwIfAborted();if(control)checkResourceLeaseControl(control);
   if(!entry.isDirectory()||entry.isSymbolicLink())continue;
   const path=join(directory,entry.name);await visit(path);
   if(!keep.has(relative(staging,path).replaceAll("\\","/"))){
    try{await rmdir(path);}catch(error){if(!["ENOTEMPTY","EEXIST"].includes((error as NodeJS.ErrnoException).code??""))throw error;}
   }
   if(control&&++visited%64===0){await control.publish({resource:"artifact:"+staging,mode:"exclusive",elapsedMs:0});await control.yieldContinuation();checkResourceLeaseControl(control);}
  }
 };
 await visit(staging);
}

/** 🔎️ Observes exactly the committed captured inventory under its retained destination lease. */
async function publishedGenerationV1(staging:string,owner:string,entries:readonly Readonly<{name:string;sha256:string;byteLength:number}>[],signal:AbortSignal,control:ResourceLeaseControl,mode:"shared"|"exclusive"):Promise<Readonly<{value:PublishedArtifactGenerationV1;identities:readonly string[]}>>{
 const identities:string[]=[];const manifest=await readArtifactPublicationManifestV1(staging,{control,signal}),names=entries.map(row=>row.name).sort();
 if(manifest.owner!==owner||JSON.stringify(manifest.files)!==JSON.stringify(names))throw Error("Published generation manifest disagrees");
 const paths=new Set([".semio-artifact.json"]);for(const name of names)for(let p=name;p!=="."&&p!=="";p=dirname(p))paths.add(p.replaceAll("\\","/"));
 const visit=async(dir:string):Promise<void>=>{const stat=await lstat(dir,{bigint:true});if(!stat.isDirectory()||stat.isSymbolicLink())throw Error("Published generation directory changed");identities.push("directory:"+relative(staging,dir)+":"+[stat.dev,stat.ino,stat.mode,stat.mtimeNs].join(":"));const directory=await opendir(dir);for await(const entry of directory){checkResourceLeaseControl(control);const full=join(dir,entry.name),name=relative(staging,full).replaceAll("\\","/");if(!paths.delete(name)||entry.isSymbolicLink())throw Error("Published generation inventory changed");if(entry.isDirectory())await visit(full);else if(!entry.isFile())throw Error("Published generation requires regular files");}};
 await visit(staging);if(paths.size)throw Error("Published generation inventory incomplete");
 const result:Readonly<{path:string;sha256:string;bytes:number}>[]=[];
 for(const entry of [{name:".semio-artifact.json",sha256:undefined,byteLength:undefined},...entries]){
  signal.throwIfAborted();checkResourceLeaseControl(control);const path=join(staging,entry.name),before=await lstat(path,{bigint:true});
  if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size>BigInt(entry.byteLength??16777216))throw Error("Bounded published generation file required");
  const file=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)),hash=createHash("sha256"),buffer=Buffer.allocUnsafe(65536);let size=0,nextProgress=4194304;
  const same=(row:typeof before)=>row.isFile()&&row.dev===before.dev&&row.ino===before.ino&&row.size===before.size&&row.mode===before.mode&&row.mtimeNs===before.mtimeNs&&row.ctimeNs===before.ctimeNs&&row.nlink===1n;
  try{if(!same(await file.stat({bigint:true})))throw Error("Published generation identity changed");for(;;){signal.throwIfAborted();checkResourceLeaseControl(control);const {bytesRead}=await file.read(buffer,0,buffer.length,null);if(!bytesRead)break;size+=bytesRead;if(size>Number(before.size))throw Error("Published generation extent changed");hash.update(buffer.subarray(0,bytesRead));if(size>=nextProgress){await control.publish({resource:"artifact:"+staging,mode,elapsedMs:0});await control.yieldContinuation();nextProgress=size+4194304;}}if(size!==Number(before.size)||!same(await file.stat({bigint:true}))||!same(await lstat(path,{bigint:true})))throw Error("Published generation changed while reading");}finally{await file.close();}
  identities.push("file:"+entry.name+":"+[before.dev,before.ino,before.mode,before.size,before.mtimeNs,before.ctimeNs].join(":"));const sha256=hash.digest("hex");if(entry.sha256!==undefined&&(sha256!==entry.sha256||size!==entry.byteLength))throw Error("Published bytes differ from captured generation");result.push(Object.freeze({path:entry.name,sha256,bytes:size}));
 }
 result.sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);identities.sort();return Object.freeze({value:Object.freeze({path:staging,owner,files:Object.freeze(result)}),identities:Object.freeze(identities)});
}

/** 🧷️ Keeps a generation provisional until its callback and final identity inspection both settle. */
async function reportPublishedGenerationV1(staging:string,owner:string,entries:readonly Readonly<{name:string;sha256:string;byteLength:number}>[],signal:AbortSignal,control:ResourceLeaseControl,report:ArtifactPublicationOptions["onPublished"],settled:ArtifactPublicationOptions["onSettled"],mode:"shared"|"exclusive"):Promise<void>{
 const generation=await publishedGenerationV1(staging,owner,entries,signal,control,mode);
 if(report){const proof=Object.freeze({}) as PublishedArtifactProofV1,scope={live:true,control,generation:generation.value};publishedProofs.set(proof,scope);try{await report(generation.value,proof)}finally{scope.live=false;publishedProofs.delete(proof)}}
 signal.throwIfAborted();checkResourceLeaseControl(control);
 if(JSON.stringify(await publishedGenerationV1(staging,owner,entries,signal,control,mode))!==JSON.stringify(generation))throw Error("Published generation changed during callback");
 signal.throwIfAborted();checkResourceLeaseControl(control);
 if(settled){const proof=Object.freeze({}) as SettledArtifactProofV1,scope={live:true,control,generation:generation.value};settledProofs.set(proof,scope);try{await settled(generation.value,proof)}finally{scope.live=false;settledProofs.delete(proof)}}
}

async function executeArtifactPublicationV1(staging:string,owner:string,capture:ArtifactSourceCaptureV1,options:ArtifactPublicationOptions,cleanup?:AcceptedPhysicalCleanupV1,retainedWriter?:ResourceLeaseWriterProofV1):Promise<void>{
 options=Object.freeze({...options});if(options.onPublished!==undefined||options.onSettled!==undefined){if(options.onPublished!==undefined&&typeof options.onPublished!=="function"||options.onSettled!==undefined&&typeof options.onSettled!=="function"||!options.control)throw Error("Issued publication control required");requireIssuedResourceControlV1(options.control);}if(!isAbsolute(options.leaseDirectory))throw refuseProcessV1("invalid","publication.lease-directory-required");staging=resolve(staging);const control=options.control,signal=control?.signal??options.signal??new AbortController().signal;if(control){checkResourceLeaseControl(control);if(options.signal&&options.signal!==signal)throw Error("Artifact publication requires original signal");}const resource="artifact:"+staging,started=Date.now(),settled=options.immutable===true&&!options.beforeCommit&&!retainedWriter&&await immutablePublicationSettledV1(staging,owner,capture,options,signal,control),lease=retainedWriter||settled?undefined:await acquireResourceLease({directory:options.leaseDirectory,resource,mode:"exclusive",signal,control,onWait:options.onWait,...options.timeoutMs===undefined?{}:{timeoutMs:options.timeoutMs}});let guardLive=true,temporary:string|undefined,previous:string|undefined,published=false,cleanupStarted=false,parentIdentity:ReturnType<typeof lstatSync>|undefined,temporaryIdentity:ReturnType<typeof lstatSync>|undefined,previousIdentity:ReturnType<typeof lstatSync>|undefined;const failures:unknown[]=[];
 const same=(path:string,identity:ReturnType<typeof lstatSync>|undefined)=>{const value=lstatSync(path);if(!identity||!value.isDirectory()||value.isSymbolicLink()||value.dev!==identity.dev||value.ino!==identity.ino)throw Error("Exact retained artifact directory inode required");};
 const cleanupSignal=async():Promise<AbortSignal>=>{try{await drainArtifactCaptureV1(capture);}catch(error){if(!failures.some(value=>Object.is(value,error)))failures.push(error);}if(!cleanup)return new AbortController().signal;if(!guardLive)throw Error("Actual retained artifact writer required");if(!cleanupStarted){cleanupStarted=true;try{await beginAcceptedPhysicalCleanupV1(cleanup);}catch(error){if(!failures.some(value=>Object.is(value,error)))failures.push(error);}}checkAcceptedPhysicalCleanupV1(cleanup);if(parentIdentity)same(dirname(staging),parentIdentity);return readAcceptedPhysicalCleanupV1(cleanup).cleanupSignal;};
 try{
  if(!settled){
  if(cleanup){const proof=captureResourceLeaseWriterProofV1(lease!,options.leaseDirectory,resource,control!);requireResourceLeaseWriterProofV1(proof,{directory:options.leaseDirectory,resource,path:resourceLeasePathV1(options.leaseDirectory,resource)},control!);}
  const files=artifactCaptureEntriesV1(capture),generationEntries=options.onPublished||options.onSettled?files:undefined,marker=".semio-artifact.json";for(let parent=staging;dirname(parent)!==parent;parent=dirname(parent))if(existsSync(parent)&&lstatSync(parent).isSymbolicLink())throw Error(`Symlink artifact destination: ${parent}`);
  let metadata:ArtifactPublicationManifestV1|undefined;if(existsSync(staging)){const markerPath=join(staging,marker);if(!existsSync(markerPath)){if(!supersededUnmarkedLeftoverV1(staging,files.map(row=>row.name)))throw refuseProcessV1("failed","artifacts.unowned-artifact-directory",{staging:String(staging)});retireUnmarkedLeftoverV1(staging);}else{metadata=await readArtifactPublicationManifestV1(staging,{control,signal});if(metadata.owner!==owner&&!artifactOwnerRelocatedV1(metadata.owner,owner))throw refuseProcessV1("failed","artifacts.unowned-artifact-directory",{staging:String(staging)});}}
  const identical=await hasIdenticalArtifacts(staging,marker,owner,capture,metadata,signal,control);if(identical){await recheckArtifactCaptureV1(capture);await options.beforeCommit?.();}signal.throwIfAborted();if(control)checkResourceLeaseControl(control);
  if(!identical){mkdirSync(dirname(staging),{recursive:true});parentIdentity=lstatSync(dirname(staging));temporary=artifactCaptureDirectoryV1(capture);temporaryIdentity=lstatSync(temporary);previous=temporary+".previous";await writeArtifactCaptureManifestV1(capture,owner);signal.throwIfAborted();if(control)checkResourceLeaseControl(control);const commit=await prepareArtifactCaptureCommitV1(capture,retainedWriter??(control?captureResourceLeaseWriterProofV1(lease!,options.leaseDirectory,resource,control):undefined));const onWait=()=>options.onWait?.({resource,mode:"exclusive",elapsedMs:Date.now()-started});if(metadata&&existsSync(staging)){try{await options.beforeCommit?.();replaceArtifactFilesInPlaceV1(temporary,staging,marker,files.map(row=>row.name),metadata.files);await pruneRetiredArtifactDirectoriesV1(staging,files.map(row=>row.name),signal,control);commitArtifactCaptureInPlaceV1(commit);published=true;}catch(error){failures.push(error);}}else{if(existsSync(staging)){previousIdentity=lstatSync(staging);await renameArtifactDirectory(staging,previous,signal,onWait,control,options.beforeCommit);}try{await renameArtifactDirectory(temporary,staging,signal,onWait,control,options.beforeCommit);commitArtifactCaptureV1(commit);published=true;}catch(error){failures.push(error);try{if(existsSync(previous)){const settledSignal=await cleanupSignal();if(cleanup)same(previous,previousIdentity);await renameArtifactDirectory(previous,staging,settledSignal,onWait);}}catch(rollback){failures.push(rollback);}}}}
  if((options.onPublished||options.onSettled)&&failures.length===0){
   await reportPublishedGenerationV1(staging,owner,generationEntries!,signal,control!,options.onPublished,options.onSettled,"exclusive");
  }
  }
 }catch(error){failures.push(error);}
 try{await cleanupSignal();if(published&&previous&&existsSync(previous)){if(cleanup)same(previous,previousIdentity);rmSync(previous,{recursive:true,force:true});}if(cleanup)checkAcceptedPhysicalCleanupV1(cleanup);}catch(error){failures.push(error);}finally{guardLive=false;try{lease?.release();}catch(error){failures.push(error);}}
 if(failures.length>1)throw new AggregateError(failures,"Artifact publication and retained cleanup failed");if(failures.length)throw failures[0];
}

/** 🧊️ Acquires immutable executable bytes before releasing the publisher's shared lease. */
export async function pinExecutableArtifact(source: string, cacheDirectory: string, owner: string, options: ArtifactPublicationOptions&Readonly<{control:ResourceLeaseControl}>): Promise<string> {
  options=Object.freeze({...options});const control=options.control;requireIssuedResourceControlV1(control);checkResourceLeaseControl(control);
  if (!isAbsolute(source) || !isAbsolute(cacheDirectory) || !isAbsolute(options.leaseDirectory)) throw refuseProcessV1("invalid","artifacts.explicit-absolute-executable-publication-paths-required");
  if(options.signal&&options.signal!==control.signal)throw refuseProcessV1("failed","artifacts.executable-acquisition-requires-original-signal");const signal=control.signal,lease=await acquireResourceLease({directory:options.leaseDirectory,resource:`artifact:${dirname(source)}`,mode:"shared",signal,control,onWait:options.onWait});let failed=false,primary:unknown;
  try {
    checkResourceLeaseControl(control);const digest=await executableDigest(source,signal,control);checkResourceLeaseControl(control);const name=basename(source),directory=join(cacheDirectory,digest);
    await stageExecutableDigestV1(directory,owner,source,digest,options);checkResourceLeaseControl(control);
    const executable=join(directory,name);
    if(await executableDigest(executable,signal,control)!==digest)throw refuseProcessV1("failed","artifacts.executable-artifact-changed-during-acquisition");checkResourceLeaseControl(control);return executable;
  }catch(error){failed=true;primary=error;throw error;}finally{try{lease.release();}catch(error){if(!failed)throw error;if(primary instanceof Error&&Object.isExtensible(primary))try{Object.defineProperty(primary,"executablePinCleanupError",{value:error});}catch{}}}
}

/** 🧷️ Holds and rechecks the exact published executable identity throughout one consumer. */
export async function withPinnedExecutableArtifactV1<T>(path:string,owner:string,options:Readonly<{control:ResourceLeaseControl;leaseDirectory:string}>,body:(digest:string)=>Promise<T>):Promise<T>{
 const {control,leaseDirectory}=options,signal=control.signal,directory=dirname(path),digest=basename(directory),name=basename(path),resource="artifact:"+directory;
 requireIssuedResourceControlV1(control);
 if(!isAbsolute(path)||!isAbsolute(leaseDirectory)||!/^[a-f0-9]{64}(?![\s\S])/u.test(digest))throw refuseProcessV1("invalid","artifacts.explicit-absolute-executable-publication-paths-required");
 const lease=await acquireResourceLease({directory:leaseDirectory,resource,mode:"shared",signal,control});
 try{
  requireResourceLeaseReadCustodyV1(lease,leaseDirectory,resource,control);
  const original=await lstat(path,{bigint:true});
  const check=async()=>{
   requireResourceLeaseReadCustodyV1(lease,leaseDirectory,resource,control);
   const same=async()=>{
    const now=await lstat(path,{bigint:true});
    return now.isFile()&&now.nlink===1n&&now.dev===original.dev&&now.ino===original.ino&&now.size===original.size&&
     now.mode===original.mode&&now.mtimeNs===original.mtimeNs&&now.ctimeNs===original.ctimeNs;
   };
   const manifest=await readArtifactPublicationManifestV1(directory,{control,signal});
   if(manifest.owner!==owner||manifest.files.length!==1||manifest.files[0]!==name||await realpath(path)!==path||
      !await same()||await executableDigest(path,signal,control)!==digest||!await same())throw refuseProcessV1("failed","artifacts.executable-artifact-changed-during-acquisition");
   requireResourceLeaseReadCustodyV1(lease,leaseDirectory,resource,control);
  };
  await check();
  const result=await body(digest);
  await check();
  return result;
 }finally{lease.release();}
}

/** 🔭️ Whether the digest directory already holds exactly the owned executable its name promises; read under the shared lease every runner of it holds too, so a running process never conflicts with this check. */
async function holdsExecutableDigestV1(directory:string,owner:string,name:string,digest:string,options:ArtifactPublicationOptions):Promise<boolean>{
 const control=options.control,signal=control?.signal??options.signal??new AbortController().signal,marker=".semio-artifact.json",executable=join(directory,name);
 if(!existsSync(executable))return false;
 const lease=await acquireResourceLease({directory:options.leaseDirectory,resource:"artifact:"+directory,mode:"shared",signal,control,onWait:options.onWait});
 try{
  const facts=lstatSync(executable),metadata=await readArtifactPublicationManifestV1(directory,{control,signal});
  return JSON.stringify(readdirSync(directory).sort())===JSON.stringify([marker,name].sort())&&metadata.version===1&&metadata.owner===owner&&JSON.stringify(metadata.files)===JSON.stringify([name])&&facts.isFile()&&!facts.isSymbolicLink()&&facts.nlink===1&&(process.platform==="win32"||(facts.mode&0o111)!==0)&&await executableDigest(executable,signal,control)===digest;
 }catch(error){signal.throwIfAborted();if(control)checkResourceLeaseControl(control);return false;}
 finally{lease.release();}
}

/** 🏷️ Publishes an executable under the directory of its own content digest and never replaces one a process may run: an intact digest is only read under a shared lease, a new digest is a new path nobody holds, and only an absent or damaged digest takes the exclusive lease, as a non-waiting try-lock that re-reads instead of waiting behind a holder. */
export async function stageExecutableDigestV1(directory:string,owner:string,source:string,digest:string,options:ArtifactPublicationOptions):Promise<void>{
 directory=resolve(directory);const name=basename(source),control=options.control,signal=control?.signal??options.signal??new AbortController().signal,resource="artifact:"+directory,started=Date.now(),busy=(error:unknown):boolean=>error instanceof AggregateError?error.errors.some(busy):error instanceof Error&&error.message===`Resource lease timed out: ${resource}`;
 for(let attempt=0;;attempt++){
  if(await holdsExecutableDigestV1(directory,owner,name,digest,options))return;
  try{await stageArtifacts(directory,owner,new Map([[name,source]]),{...options,timeoutMs:0});return;}catch(error){if(!busy(error))throw error;}
  signal.throwIfAborted();if(control)checkResourceLeaseControl(control);options.onWait?.({resource,mode:"exclusive",elapsedMs:Date.now()-started});
  try{await delay(Math.min(25*2**Math.min(attempt,4),400),undefined,{signal});}catch(error){signal.throwIfAborted();if(control)checkResourceLeaseControl(control);throw error;}
 }
}

/** 🧹️ Reclaims content-addressed directories that no process holds: each is claimed with a non-waiting exclusive lease, so a running executable or reader (which holds the shared lease of its directory) keeps its directory and is reported as held; a claimed one is renamed out of its namespace and then deleted. */
export async function retireArtifactDirectoriesV1(directories:readonly string[],options:Readonly<{leaseDirectory:string;signal:AbortSignal;control?:ResourceLeaseControl;admit?:(directory:string)=>Promise<boolean>}>):Promise<Readonly<{retired:readonly string[];held:readonly string[]}>>{
 if(!isAbsolute(options.leaseDirectory))throw refuseProcessV1("invalid","publication.lease-directory-required");const retired:string[]=[],held:string[]=[];
 for(const entry of directories){
  options.signal.throwIfAborted();if(options.control)checkResourceLeaseControl(options.control);const directory=resolve(entry),resource="artifact:"+directory;let lease;
  try{lease=await acquireResourceLease({directory:options.leaseDirectory,resource,mode:"exclusive",signal:options.signal,control:options.control,timeoutMs:0});}catch(error){if(error instanceof Error&&error.message===`Resource lease timed out: ${resource}`){held.push(directory);continue;}throw error;}
  try{
   if(!existsSync(directory))continue;if(options.admit&&!await options.admit(directory)){held.push(directory);continue;}options.signal.throwIfAborted();if(options.control)checkResourceLeaseControl(options.control);const gone=`${directory}.retired-${process.pid}-${Date.now().toString(36)}`;
   try{renameSync(directory,gone);}catch(error){if(["EPERM","EACCES","EBUSY"].includes((error as NodeJS.ErrnoException).code??"")){held.push(directory);continue;}throw error;}
   rmSync(gone,{recursive:true,force:true});retired.push(directory);
  }finally{lease.release();}
 }
 return Object.freeze({retired,held});
}

/** 🔏️ Hashes executable bytes in bounded cancellable reads. */
async function executableDigest(path: string, signal: AbortSignal, control?: ResourceLeaseControl): Promise<string> {
  signal.throwIfAborted();if(control)checkResourceLeaseControl(control);
  const file=await open(path,"r"),hash=createHash("sha256"),bytes=Buffer.allocUnsafe(65536),started=Date.now();let chunks=0,lastProgress=-Infinity,failed=false,primary:unknown;
  try {
    signal.throwIfAborted();if(control)checkResourceLeaseControl(control);for(;;){signal.throwIfAborted();if(control)checkResourceLeaseControl(control);const {bytesRead}=await file.read(bytes,0,bytes.length,null);signal.throwIfAborted();if(control)checkResourceLeaseControl(control);if(!bytesRead)return hash.digest("hex");hash.update(bytes.subarray(0,bytesRead));if(control&&++chunks%64===0){const now=Date.now();if(now-lastProgress>=1000){lastProgress=now;await control.publish({resource:`artifact:${path}`,mode:"shared",elapsedMs:now-started});checkResourceLeaseControl(control);}await control.yieldContinuation();checkResourceLeaseControl(control);}}
  }catch(error){failed=true;primary=error;throw error;}finally{try{await file.close();}catch(error){if(!failed)throw error;if(primary instanceof Error&&Object.isExtensible(primary))try{Object.defineProperty(primary,"executableDigestCloseError",{value:error});}catch{}}if(!failed){signal.throwIfAborted();if(control)checkResourceLeaseControl(control);}}
}

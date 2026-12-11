import {chmod,copyFile,mkdir,readFile,rename,rm,writeFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {dirname,join} from "node:path";
import {codeDirectoryV1,listStoreCodeForUpgradeV1,runSelfCheckV1,verifyCodeSnapshotV1,type SealedCodeV1} from "../../🛡️resilience/🟦️.ts";
import {adoptV1,planAdoptV1} from "../🧲️adopt/🟦️.ts";
import {settleBootstrapV1} from "../🥾️bootstrap/🟦️.ts";
import type {ReplicaOptionsV1} from "../🟦️.ts";

/** 🔁️ Attempts of one recovery are paced by these pauses; after the last the record says `exhausted` and only a new daemon boot tries again. */
export const NEWER_CODE_BACKOFF_MILLISECONDS_V1:readonly number[]=[60_000,300_000,1_800_000];

/** 📋️ The record of a recovery: `<worktree>/.cache/f/newer-code.json` and, for the fleet, `origins/<origin>/newer-code.json`. */
export type NewerCodeRecordV1=Readonly<{version:1;originId:string;state:"recovering"|"recovered"|"waiting"|"exhausted";attempt:number;step:string;reason:string;error:string|null;atMs:number;nextMs:number|null;snapshot?:string|null}>;

/** 🪜️ The steps of one recovery in order; each throws to fail the attempt. `restart` runs once all others succeeded. */
export type NewerCodeStepsV1=Readonly<{fetch:()=>Promise<unknown>;validate:()=>Promise<void>;apply:()=>Promise<void>;settle:()=>Promise<void>;dryRun:()=>Promise<void>;adopt:()=>Promise<void>;restart:()=>Promise<void>}>;

/** 🔎️ Whether a follow error means "this code cannot read an event of the fleet": the closed shape or the version check refused it. */
export function needsNewerCodeV1(message:string):boolean{return /unsupported event version|Closed fleet event/u.test(message);}

/** 🔁️ Recovers a reader that stalls on an event it cannot validate: fetch, validate (nothing written), apply the sealed fleet code, bootstrap-settle, adopt dry run, adopt, restart. Attempts are bounded by `backoff`; every change of state is written to `record`. Returns the final state. */
export async function recoverNewerCodeV1(options:Readonly<{originId:string;reason:string;steps:NewerCodeStepsV1;record:(record:NewerCodeRecordV1)=>Promise<void>;previous?:NewerCodeRecordV1;snapshot?:()=>string|null;backoff?:readonly number[];now?:()=>number;sleep?:(milliseconds:number)=>Promise<void>}>):Promise<NewerCodeRecordV1["state"]>{
 const backoff=options.backoff??NEWER_CODE_BACKOFF_MILLISECONDS_V1,now=options.now??Date.now,sleep=options.sleep??(milliseconds=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds)));
 let attempt=options.previous?.state==="exhausted"?0:options.previous?.attempt??0;
 const write=(state:NewerCodeRecordV1["state"],step:string,error:string|null,nextMs:number|null)=>options.record({version:1,originId:options.originId,state,attempt,step,reason:options.reason.slice(0,512),error,atMs:now(),nextMs,snapshot:options.snapshot?.()??null});
 const order:readonly (keyof NewerCodeStepsV1)[]=["fetch","validate","apply","settle","dryRun","adopt","restart"];
 while(attempt<=backoff.length){
  attempt+=1;let step="fetch";
  try{
   for(const name of order){step=name;await write("recovering",name,null,null);await options.steps[name]();}
   await write("recovered","restart",null,null);return "recovered";
  }catch(error){
   const message=error instanceof Error?error.message:String(error),last=attempt>backoff.length;
   const wait=backoff[attempt-1];
   await write(last?"exhausted":"waiting",step,message.slice(0,512),last||wait===undefined?null:now()+wait);
   if(last||wait===undefined)return "exhausted";
   await sleep(wait);
  }
 }
 return "exhausted";
}

async function digestOf(path:string):Promise<string|undefined>{return createHash("sha256").update(await readFile(path)).digest("hex");}

/** 🔌️ The real steps over a store: the newest intact code snapshot of the group server's bootstrap area is verified against its seal, its files replace the differing ones of the worktree (old bytes to `.cache/f/lost/newer-code-<stamp>/`), then settle and adopt run in the order of the manual recovery. */
export function newerCodeStepsV1(options:ReplicaOptionsV1,restart:()=>Promise<void>,now:()=>number=Date.now,agrees?:(path:string,sha256:string)=>boolean,adopted?:(digest:string)=>void):NewerCodeStepsV1{
 let snapshot:{directory:string;seal:SealedCodeV1}|undefined;
 const sink=()=>{},adopt=(dryRun:boolean)=>adoptV1(options,{dryRun,force:false,sample:5},undefined,sink).then(()=>undefined);
 return {
  fetch:async()=>{
   for(const candidate of await listStoreCodeForUpgradeV1(options.storeRoot)){
    if(await verifyCodeSnapshotV1(candidate.directory)!==null||!await carriesReplicaV1(candidate.directory))continue;
    snapshot={directory:candidate.directory,seal:JSON.parse(await readFile(join(candidate.directory,"sealed.json"),"utf8")) as SealedCodeV1};adopted?.(candidate.digest);return;
   }
   throw new Error("The store offers no intact sealed fleet code");
  },
  validate:async()=>{
   if(snapshot===undefined)throw new Error("No sealed fleet code fetched");
   const broken=await verifyCodeSnapshotV1(snapshot.directory);if(broken!==null)throw new Error(broken);
  },
  apply:async()=>{
   const stamp=new Date(now()).toISOString().replace(/[^0-9]/gu,""),aside=join(options.worktree,".cache","f","lost",`newer-code-${stamp}`);
   for(const file of snapshot!.seal.files){
    if(agrees!==undefined&&!agrees(file.path,file.sha256))continue;
    const parts=file.path.split("/"),target=join(options.worktree,...parts),source=join(snapshot!.directory,"files",...parts);
    if(await digestOf(target).catch(()=>undefined)===file.sha256)continue;
    if(await digestOf(target).catch(()=>undefined)!==undefined){const kept=join(aside,...parts);await mkdir(dirname(kept),{recursive:true});await copyFile(target,kept);}
    await mkdir(dirname(target),{recursive:true});
    const temporary=`${target}.${process.pid}.newer-code`;
    try{await copyFile(source,temporary);await rename(temporary,target);}catch(error){await rm(temporary,{force:true});throw error;}
   }
  },
  settle:async()=>{await settleBootstrapV1({worktree:options.worktree,storeRoot:options.storeRoot},undefined,sink);},
  dryRun:async()=>{await planAdoptV1({...options},{sample:5},undefined,sink);},
  adopt:()=>adopt(false),
  restart
 };
}

/** 💾️ Writes the record next to the worktree state and, best effort, into the origin folder of the store. */
export async function writeNewerCodeRecordV1(options:Readonly<{worktree:string;storeRoot:string}>,record:NewerCodeRecordV1):Promise<void>{
 const body=JSON.stringify(record),local=join(options.worktree,".cache","f","newer-code.json"),remote=join(options.storeRoot,"v1","origins",record.originId,"newer-code.json");
 for(const target of [local,remote]){
  try{await mkdir(dirname(target),{recursive:true});const temporary=`${target}.${process.pid}.tmp`;await writeFile(temporary,body);await rename(temporary,target);}catch(error){if(target===local)throw error;}
 }
}

/** 🛰️ The steps of a routine upgrade onto a sealed snapshot of the store, complete and independent of what the replica knows: `apply` installs the snapshot content-addressed into `.cache/f/code/<digest>` (verified file by file, the worktree is never written), `dryRun` runs the self-check of that copy, `adopt` leaves the one-shot request `.cache/f/boot/sealed-run.json` and `restart` ends the daemon so that the boot stage runs the sealed copy until the worktree code starts again. `settle` does nothing. */
export function stagedUpgradeStepsV1(options:ReplicaOptionsV1,restart:()=>Promise<void>,adopted:(digest:string)=>void,selfCheckMilliseconds:number=180_000):NewerCodeStepsV1{
 const nothing=async():Promise<void>=>{};
 let snapshot:{directory:string;seal:SealedCodeV1}|undefined,local:string|undefined;
 const steps=newerCodeStepsV1(options,restart,Date.now,undefined,adopted);
 return {
  ...steps,
  fetch:async()=>{await steps.fetch();},
  apply:async()=>{
   for(const candidate of await listStoreCodeForUpgradeV1(options.storeRoot)){
    if(await verifyCodeSnapshotV1(candidate.directory)!==null||!await carriesReplicaV1(candidate.directory))continue;
    snapshot={directory:candidate.directory,seal:JSON.parse(await readFile(join(candidate.directory,"sealed.json"),"utf8")) as SealedCodeV1};break;
   }
   if(snapshot===undefined)throw new Error("The store offers no intact sealed fleet code");
   const target=join(codeDirectoryV1(options.worktree),snapshot.seal.digest);
   if(await verifyCodeSnapshotV1(target)!==null){
    const temporary=`${target}.${process.pid}.tmp`;
    await rm(temporary,{recursive:true,force:true});
    try{
     for(const file of snapshot.seal.files){const parts=file.path.split("/"),destination=join(temporary,"files",...parts);await mkdir(dirname(destination),{recursive:true});await copyFile(join(snapshot.directory,"files",...parts),destination);if(file.executable)await chmod(destination,0o755);}
     await copyFile(join(snapshot.directory,"sealed.json"),join(temporary,"sealed.json"));
     await rm(target,{recursive:true,force:true});await rename(temporary,target);
    }catch(error){await rm(temporary,{recursive:true,force:true});throw error;}
    const broken=await verifyCodeSnapshotV1(target);if(broken!==null)throw new Error(broken);
   }
   local=target;
  },
  settle:nothing,
  dryRun:async()=>{
   if(snapshot===undefined||local===undefined)throw new Error("No sealed fleet code installed");
   const result=await runSelfCheckV1({command:process.execPath,args:[join(local,"files",...snapshot.seal.moduleRoot.split("/"),"🔁️replica","📜️script.ts"),"self-check","--boot-seconds",String(Math.max(1,Math.floor(selfCheckMilliseconds*2/3000)))],cwd:options.worktree,timeoutMs:selfCheckMilliseconds});
   if(!result.ok)throw new Error(`self-check of the sealed code failed: ${result.reason}`.slice(0,500));
  },
  adopt:async()=>{
   if(snapshot===undefined)throw new Error("No sealed fleet code installed");
   const file=join(options.worktree,".cache","f","boot","sealed-run.json"),temporary=`${file}.${process.pid}.tmp`;
   await mkdir(dirname(file),{recursive:true});await writeFile(temporary,JSON.stringify({version:1,digest:snapshot.seal.digest,wallMs:Date.now()}));await rename(temporary,file);
  }
 };
}

/** 🧱️ Whether a sealed snapshot holds the replica script of its module root: a snapshot that only delivers files (a bridge for daemons that cannot yet take a whole snapshot) is no code to run and never a candidate of a new daemon. */
export async function carriesReplicaV1(directory:string):Promise<boolean>{
 try{
  const seal=JSON.parse(await readFile(join(directory,"sealed.json"),"utf8")) as SealedCodeV1,script=`${seal.moduleRoot}/🔁️replica/📜️script.ts`;
  return seal.files.some(file=>file.path===script);
 }catch{return false;}
}

/** 🔎️ The intact snapshot a running daemon should move to: the best snapshot of the store (the pin of the highest event version first) whose digest is not the running one and that was sealed after the daemon started; `undefined` when the daemon is on it, newer than it or the store offers none. A snapshot sealed before the daemon started can never pull it back, so a restart onto the snapshot ends the upgrade. */
export async function upgradeCandidateV1(storeRoot:string,runningDigest:string,startedMs:number):Promise<Readonly<{digest:string;createdMs:number}>|undefined>{
 for(const candidate of await listStoreCodeForUpgradeV1(storeRoot)){
  if(candidate.digest===runningDigest||candidate.createdMs<=startedMs)continue;
  if(await verifyCodeSnapshotV1(candidate.directory)!==null)continue;
  if(!await carriesReplicaV1(candidate.directory))continue;
  return {digest:candidate.digest,createdMs:candidate.createdMs};
 }
 return undefined;
}

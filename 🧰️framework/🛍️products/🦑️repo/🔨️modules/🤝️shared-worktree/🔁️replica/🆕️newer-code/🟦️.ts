import {chmod,copyFile,mkdir,readFile,rename,rm,writeFile} from "node:fs/promises";
import {existsSync} from "node:fs";
import {dirname,join} from "node:path";
import {codeSnapshotDirectoryV1,listStoreCodeForUpgradeV1,runSelfCheckV1,verifyCodeSnapshotV1,type SealedCodeV1} from "../../🛡️resilience/🟦️.ts";
import {REBASELINE_POLICY_V1} from "../../🎣️tiers/🟦️.ts";
import type {ReplicaOptionsV1} from "../🟦️.ts";

/** 🔁️ Attempts of one recovery are paced by these pauses; after the last the record says `exhausted` and the bounded escalation of `exhaustedEscalationV1` takes over. */
export const NEWER_CODE_BACKOFF_MILLISECONDS_V1:readonly number[]=[60_000,300_000,1_800_000];

/** ⏱️ The deadline of every step of a recovery: a step that has not finished by then is abandoned (its signal aborts, the attempt fails as `waiting`) and the next attempt starts after the pause. A step on a wedged volume can never hold the recovery, and with it the daemon's upgrade check, for ever. */
export const NEWER_CODE_STEP_DEADLINES_MILLISECONDS_V1:Readonly<Record<"fetch"|"validate"|"apply"|"settle"|"check"|"arm"|"restart",number>>={fetch:120_000,validate:120_000,apply:900_000,settle:300_000,check:300_000,arm:120_000,restart:60_000};

/** 🪓️ The pause after which a daemon that was asked to exit for a restart and is still alive is killed. */
export const NEWER_CODE_EXIT_GRACE_MILLISECONDS_V1=15_000;

/** 📋️ The record of a recovery: `<worktree>/.cache/f/newer-code.json` and, for the fleet, `origins/<origin>/newer-code.json`. `deadlineMs` is the wall time by which the open `step` is abandoned; every state change rewrites `atMs`, so a record that stays `recovering` past its deadline is a dead recovery. */
export type NewerCodeRecordV1=Readonly<{version:1;originId:string;state:"recovering"|"recovered"|"waiting"|"exhausted"|"cancelled";attempt:number;step:string;reason:string;error:string|null;atMs:number;nextMs:number|null;snapshot?:string|null;deadlineMs?:number|null}>;

/** 🪜️ The steps of one recovery in order; each throws to fail the attempt and stops working when its `signal` aborts (deadline or cancellation). `restart` runs once all others succeeded. */
export type NewerCodeStepsV1=Readonly<{fetch:(signal:AbortSignal)=>Promise<unknown>;validate:(signal:AbortSignal)=>Promise<void>;apply:(signal:AbortSignal)=>Promise<void>;settle:(signal:AbortSignal)=>Promise<void>;check:(signal:AbortSignal)=>Promise<void>;arm:(signal:AbortSignal)=>Promise<void>;restart:(signal:AbortSignal)=>Promise<void>}>;

/** ⏱️ Arms one timer and returns its cancellation (injected by tests). */
export type NewerCodeScheduleV1=(fire:()=>void,milliseconds:number)=>()=>void;

const realSchedule:NewerCodeScheduleV1=(fire,milliseconds)=>{const timer=setTimeout(fire,milliseconds);timer.unref?.();return ()=>clearTimeout(timer);};

/** 🏁️ Runs one step under its deadline and cancellation: resolves with the step, or rejects when the deadline passes (the step's signal aborts, the work is abandoned) or `cancel` aborts. */
async function boundStepV1(name:string,work:(signal:AbortSignal)=>Promise<unknown>,milliseconds:number,cancel:AbortSignal|undefined,schedule:NewerCodeScheduleV1):Promise<void>{
 const controller=new AbortController(),onCancel=()=>controller.abort(new Error("cancelled"));
 let disarm:(()=>void)|undefined;
 if(cancel?.aborted)throw new Error("cancelled");
 cancel?.addEventListener("abort",onCancel,{once:true});
 try{
  await Promise.race([
   work(controller.signal),
   new Promise<never>((_,reject)=>{
    disarm=schedule(()=>{const error=new Error(`step ${name} exceeded its deadline of ${milliseconds} ms / Schritt ${name} überschritt seine Frist von ${milliseconds} ms`);controller.abort(error);reject(error);},milliseconds);
    controller.signal.addEventListener("abort",()=>reject(controller.signal.reason instanceof Error?controller.signal.reason:new Error("cancelled")),{once:true});
   })
  ]);
 }finally{disarm?.();cancel?.removeEventListener("abort",onCancel);}
}

/** 🔌️ The restart step of a daemon: ends the process with exit code 75 so that the boot stage runs the new code. A process whose exit handlers hang is killed after `graceMilliseconds`, so the step can never leave the old daemon running with the upgrade marked as open. */
export async function exitForRestartV1(ports:Readonly<{exit:(code:number)=>void;kill:()=>void;schedule?:NewerCodeScheduleV1;graceMilliseconds?:number}>):Promise<void>{
 (ports.schedule??realSchedule)(ports.kill,ports.graceMilliseconds??NEWER_CODE_EXIT_GRACE_MILLISECONDS_V1);
 ports.exit(75);
}

/** 🪜️ The bounded escalation of an upgrade that ended `exhausted`: after `afterMilliseconds` of the record, and then at most once per `everyMilliseconds`, the daemon asks its boot stage for the receive-only start of the code of the store instead of retrying the same steps for ever.
 * @see ../🛟️supervisor/🧬️schema/🔣️.json `ExhaustedEscalationCase` */
export const NEWER_CODE_ESCALATION_V1:Readonly<{afterMilliseconds:number;everyMilliseconds:number}>={afterMilliseconds:1_800_000,everyMilliseconds:21_600_000};

/** ⚖️ Whether an exhausted upgrade escalates now (`ExhaustedEscalationCase` of the supervisor schema; the Rust twin `exhausted_escalation` and the Python oracle play the same fixture): the record is `exhausted` since `afterMilliseconds` and the last escalation (`undefined`: none) is `everyMilliseconds` old. */
export function exhaustedEscalationV1(state:string,atMs:number,escalatedMs:number|undefined,nowMs:number,policy:Readonly<{afterMilliseconds:number;everyMilliseconds:number}>=NEWER_CODE_ESCALATION_V1):boolean{
 return state==="exhausted"&&nowMs-atMs>=policy.afterMilliseconds&&(escalatedMs===undefined||nowMs-escalatedMs>=policy.everyMilliseconds);
}

/** 🪜️ Escalates the exhausted upgrade of this daemon (a record of an earlier daemon is history, so the code the escalation started never escalates again) when `exhaustedEscalationV1` says so and a boot program is installed (only it consumes the marker): the time is kept in `.cache/f/newer-code-escalated.json` before anything else, the order `adopt-store` of the boot stage is left as its markers (`.cache/f/boot/adopt-store.json` and the rebaseline marker, the files a directed restart writes) and `restart` ends the daemon. Resolves to whether it escalated. */
export async function escalateExhaustedV1(options:Readonly<{worktree:string;entryDirectory:string;startedMs:number;now?:()=>number}>,restart:()=>Promise<void>):Promise<boolean>{
 const nowMs=(options.now??Date.now)(),read=async(name:string):Promise<{state?:unknown;atMs?:unknown}|undefined>=>JSON.parse(await readFile(join(options.worktree,".cache","f",name),"utf8")) as {state?:unknown;atMs?:unknown};
 const record=await read("newer-code.json").catch(()=>undefined),escalated=await read("newer-code-escalated.json").catch(()=>undefined);
 if(typeof record?.state!=="string"||typeof record.atMs!=="number"||record.atMs<options.startedMs||!existsSync(join(options.entryDirectory,"entry.json")))return false;
 if(!exhaustedEscalationV1(record.state,record.atMs,typeof escalated?.atMs==="number"?escalated.atMs:undefined,nowMs))return false;
 const write=async(file:string,body:string):Promise<void>=>{await mkdir(dirname(file),{recursive:true});const temporary=`${file}.${process.pid}.tmp`;await writeFile(temporary,body);await rename(temporary,file);};
 await write(join(options.worktree,".cache","f","newer-code-escalated.json"),JSON.stringify({version:1,atMs:nowMs}));
 await write(join(options.worktree,".cache","f","boot","adopt-store.json"),JSON.stringify({version:1,sequence:Math.floor(nowMs/1000),by:"newer-code",atMs:nowMs}));
 await write(join(options.worktree,REBASELINE_POLICY_V1.file),JSON.stringify({version:1,sequence:0,atMs:nowMs,by:"newer-code",reason:"exhausted"}));
 await restart();return true;
}

/** 🔌️ The real exit ports of this process. */
export const processExitPortsV1:Parameters<typeof exitForRestartV1>[0]={exit:code=>{process.exit(code);},kill:()=>{process.kill(process.pid,"SIGKILL");}};

/** 🔎️ Whether a follow error means "this code cannot read an event of the fleet": the closed shape or the version check refused it. */
export function needsNewerCodeV1(message:string):boolean{return /unsupported event version|Closed fleet event/u.test(message);}

/** 🔁️ Recovers a reader that stalls on an event it cannot validate: fetch, validate (nothing written), apply the sealed fleet code beside the worktree, check it by its own self-check, arm what the restart runs, restart. Attempts are bounded by `backoff`, every step by its deadline (`deadlines`, default `NEWER_CODE_STEP_DEADLINES_MILLISECONDS_V1`) and the whole run by `signal` (state `cancelled`); a step that exceeds its deadline fails the attempt like a thrown error, so the next attempt starts after the pause instead of the recovery hanging in the step. Every step is recorded before it starts, with its deadline. Returns the final state.
 * @see ../🟦️.ts `upgradeToSnapshot` */
export async function recoverNewerCodeV1(options:Readonly<{originId:string;reason:string;steps:NewerCodeStepsV1;record:(record:NewerCodeRecordV1)=>Promise<void>;previous?:NewerCodeRecordV1;snapshot?:()=>string|null;backoff?:readonly number[];now?:()=>number;sleep?:(milliseconds:number)=>Promise<void>;deadlines?:Partial<typeof NEWER_CODE_STEP_DEADLINES_MILLISECONDS_V1>;signal?:AbortSignal;schedule?:NewerCodeScheduleV1}>):Promise<NewerCodeRecordV1["state"]>{
 const backoff=options.backoff??NEWER_CODE_BACKOFF_MILLISECONDS_V1,now=options.now??Date.now,schedule=options.schedule??realSchedule,limits={...NEWER_CODE_STEP_DEADLINES_MILLISECONDS_V1,...options.deadlines};
 const sleep=options.sleep??((milliseconds:number)=>new Promise<void>(resolve=>{const done=()=>{disarm();options.signal?.removeEventListener("abort",done);resolve();},disarm=schedule(done,milliseconds);options.signal?.addEventListener("abort",done,{once:true});}));
 let attempt=options.previous?.state==="exhausted"?0:options.previous?.attempt??0;
 const write=(state:NewerCodeRecordV1["state"],step:string,error:string|null,nextMs:number|null,deadlineMs:number|null=null)=>options.record({version:1,originId:options.originId,state,attempt,step,reason:options.reason.slice(0,512),error,atMs:now(),nextMs,snapshot:options.snapshot?.()??null,deadlineMs});
 const order:readonly (keyof NewerCodeStepsV1)[]=["fetch","validate","apply","settle","check","arm","restart"];
 while(attempt<=backoff.length){
  attempt+=1;let step="fetch";
  try{
   for(const name of order){step=name;await write("recovering",name,null,null,now()+limits[name]);await boundStepV1(name,signal=>options.steps[name](signal),limits[name],options.signal,schedule);}
   await write("recovered","restart",null,null);return "recovered";
  }catch(error){
   const message=error instanceof Error?error.message:String(error),last=attempt>backoff.length;
   if(options.signal?.aborted){await write("cancelled",step,message.slice(0,512),null);return "cancelled";}
   const wait=backoff[attempt-1];
   await write(last?"exhausted":"waiting",step,message.slice(0,512),last||wait===undefined?null:now()+wait);
   if(last||wait===undefined)return "exhausted";
   await sleep(wait);
   if(options.signal?.aborted){await write("cancelled",step,"cancelled",null);return "cancelled";}
  }
 }
 return "exhausted";
}

/** 💾️ Writes the record next to the worktree state and, best effort, into the origin folder of the store. */
export async function writeNewerCodeRecordV1(options:Readonly<{worktree:string;storeRoot:string}>,record:NewerCodeRecordV1):Promise<void>{
 const body=JSON.stringify(record),local=join(options.worktree,".cache","f","newer-code.json"),remote=join(options.storeRoot,"v1","origins",record.originId,"newer-code.json");
 for(const target of [local,remote]){
  try{await mkdir(dirname(target),{recursive:true});const temporary=`${target}.${process.pid}.tmp`;await writeFile(temporary,body);await rename(temporary,target);}catch(error){if(target===local)throw error;}
 }
}


/** 🧪️ How the self-check of a sealed snapshot runs: the script of the snapshot, started inside the snapshot with its own boot root and no inherited boot base, so every import resolves inside the snapshot and never in the worktree of the daemon. */
export function sealedSelfCheckV1(local:string,moduleRoot:string,selfCheckMilliseconds:number):Parameters<typeof runSelfCheckV1>[0]{
 const root=join(local,"files");
 return {command:process.execPath,args:[join(root,...moduleRoot.split("/"),"🔁️replica","📜️script.ts"),"self-check","--boot-seconds",String(Math.max(1,Math.floor(selfCheckMilliseconds*2/3000)))],cwd:root,timeoutMs:selfCheckMilliseconds,environment:{SEMIO_FLEET_BOOT_ROOT:root,SEMIO_FLEET_BOOT_BASE:"",SEMIO_FLEET_CODE_WATCH:""}};
}

/** 🛰️ The steps of an upgrade onto a sealed snapshot of the store, complete and independent of what the replica knows, for a routine upgrade and for a reader that stalls on an event of a newer protocol: `fetch` takes the newest intact snapshot that carries the replica script (the pin of the highest event version first), `apply` installs it content-addressed into `.cache/f/k/<first 12 hex of the digest>` (verified file by file, the worktree is never written, so a half-applied tree cannot hurt it and a joined tree has nothing to settle), `check` runs the self-check of that copy, `arm` leaves the one-shot request `.cache/f/boot/sealed-run.json` and `restart` ends the daemon so that the boot stage runs the sealed copy until the worktree code starts again. `settle` does nothing. */
export function stagedUpgradeStepsV1(options:ReplicaOptionsV1,restart:()=>Promise<void>,adopted:(digest:string)=>void,selfCheckMilliseconds:number=180_000):NewerCodeStepsV1{
 const nothing=async():Promise<void>=>{};
 let snapshot:{directory:string;seal:SealedCodeV1}|undefined,local:string|undefined;
 return {
  fetch:async(signal:AbortSignal)=>{
   for(const candidate of await listStoreCodeForUpgradeV1(options.storeRoot)){
    signal.throwIfAborted();
    if(await verifyCodeSnapshotV1(candidate.directory)!==null||!await carriesReplicaV1(candidate.directory))continue;
    snapshot={directory:candidate.directory,seal:JSON.parse(await readFile(join(candidate.directory,"sealed.json"),"utf8")) as SealedCodeV1};adopted(candidate.digest);return;
   }
   throw new Error("The store offers no intact sealed fleet code");
  },
  validate:async()=>{
   if(snapshot===undefined)throw new Error("No sealed fleet code fetched");
   const broken=await verifyCodeSnapshotV1(snapshot.directory);if(broken!==null)throw new Error(broken);
  },
  apply:async(signal:AbortSignal)=>{
   if(snapshot===undefined)throw new Error("No sealed fleet code fetched");
   const target=codeSnapshotDirectoryV1(options.worktree,snapshot.seal.digest);
   if(await verifyCodeSnapshotV1(target)!==null){
    const temporary=`${target}.${process.pid}.tmp`;
    await rm(temporary,{recursive:true,force:true});
    try{
     for(const file of snapshot.seal.files){signal.throwIfAborted();const parts=file.path.split("/"),destination=join(temporary,"files",...parts);await mkdir(dirname(destination),{recursive:true});await copyFile(join(snapshot.directory,"files",...parts),destination);if(file.executable)await chmod(destination,0o755);}
     await copyFile(join(snapshot.directory,"sealed.json"),join(temporary,"sealed.json"));
     await rm(target,{recursive:true,force:true});await rename(temporary,target);
    }catch(error){await rm(temporary,{recursive:true,force:true});throw error;}
    const broken=await verifyCodeSnapshotV1(target);if(broken!==null)throw new Error(broken);
   }
   local=target;
  },
  settle:nothing,
  check:async()=>{
   if(snapshot===undefined||local===undefined)throw new Error("No sealed fleet code installed");
   const result=await runSelfCheckV1(sealedSelfCheckV1(local,snapshot.seal.moduleRoot,selfCheckMilliseconds));
   if(!result.ok)throw new Error(`self-check of the sealed code failed: ${result.reason}`.slice(0,500));
  },
  arm:async()=>{
   if(snapshot===undefined)throw new Error("No sealed fleet code installed");
   const file=join(options.worktree,".cache","f","boot","sealed-run.json"),temporary=`${file}.${process.pid}.tmp`;
   await mkdir(dirname(file),{recursive:true});await writeFile(temporary,JSON.stringify({version:1,digest:snapshot.seal.digest,wallMs:Date.now()}));await rename(temporary,file);
  },
  restart
 };
}

/** 🧱️ Whether a sealed snapshot holds the replica script of its module root: a snapshot that only delivers files (a bridge for daemons that cannot yet take a whole snapshot) is no code to run and never a candidate of a new daemon. */
export async function carriesReplicaV1(directory:string):Promise<boolean>{
 try{
  const seal=JSON.parse(await readFile(join(directory,"sealed.json"),"utf8")) as SealedCodeV1,script=`${seal.moduleRoot}/🔁️replica/📜️script.ts`;
  return seal.files.some(file=>file.path===script);
 }catch{return false;}
}

/** ⏱️ The debounce of the snapshot upgrade: a newer snapshot of the fleet code is adopted only after the newest candidate has stayed the same for `quietMilliseconds` (peers seal a new snapshot on every edit of the module, so an upgrade at the first sighting restarted this machine on every one of them, seven times in an hour on 2026-12-11, each restart followed by a start-up pass) and the daemon has run for `minimumUptimeMilliseconds`. The newest code still arrives: at the latest one uptime period plus one quiet period after the last edit. */
export const SNAPSHOT_UPGRADE_POLICY_V1:Readonly<{quietMilliseconds:number;minimumUptimeMilliseconds:number}>={quietMilliseconds:180_000,minimumUptimeMilliseconds:900_000};

/** 👁️ The newest snapshot candidate and when it was first seen unchanged. */
export type SnapshotSightingV1=Readonly<{digest:string;sinceMs:number}>|undefined;

/** ⚖️ Pure verdict of the debounce: `none` without a candidate, `wait` while the candidate is new or the daemon is young, `upgrade` once the same candidate has been the newest for the quiet time and the daemon has run for the minimum uptime. Returns the sighting to keep for the next check. */
export function snapshotUpgradeVerdictV1(seen:SnapshotSightingV1,candidate:string|undefined,nowMs:number,startedMs:number,policy:Readonly<{quietMilliseconds:number;minimumUptimeMilliseconds:number}>=SNAPSHOT_UPGRADE_POLICY_V1):Readonly<{verdict:"none"|"wait"|"upgrade";seen:SnapshotSightingV1}>{
 if(candidate===undefined)return {verdict:"none",seen:undefined};
 const sighting=seen?.digest===candidate?seen:{digest:candidate,sinceMs:nowMs};
 const ready=nowMs-sighting.sinceMs>=policy.quietMilliseconds&&nowMs-startedMs>=policy.minimumUptimeMilliseconds;
 return {verdict:ready?"upgrade":"wait",seen:sighting};
}

/** 🛰️ The time and cadence of the upgrade check: it runs on a timer of its own (the heartbeat of the daemon), never inside the follow loop, so a loop that sits for hours in a long follow never starves it. */
export const SNAPSHOT_UPGRADE_CHECK_MILLISECONDS_V1=300_000;

/** ⏱️ Whether the upgrade check is due: it never ran or `intervalMs` passed since the last one. Pure; the Rust twin and the Python oracle play the same fixture.
 * @see ../🛟️supervisor/🧪️tests/🧫️fixtures/🔣️.json `upgradeTimer` */
export function upgradeCheckDueV1(lastMs:number|undefined,nowMs:number,intervalMs:number=SNAPSHOT_UPGRADE_CHECK_MILLISECONDS_V1):boolean{return lastMs===undefined||nowMs-lastMs>=intervalMs;}

/** 🏷️ Where the running code came from (`SEMIO_FLEET_BOOT_SOURCE` of the boot stage): `worktree` or a sealed `snapshot` / `store` generation. */
export type RunningCodeSourceV1="worktree"|"snapshot"|"store";

/** 🔎️ The first candidate (in list order: pin first, then newest) a running daemon moves to: not the running digest and sealed after the baseline. The baseline is the start of the daemon when it runs the code of its worktree (a snapshot sealed before it started can never pull it back, so a restart ends the upgrade) or when the age of the snapshot it runs is unknown; for a daemon on a sealed snapshot it is the sealed time of that snapshot, so a lagging machine on old code moves to a generation that was sealed before its daemon started. Pure; the Rust twin and the Python oracle play the same fixture.
 * @see ../🛟️supervisor/🧪️tests/🧫️fixtures/🔣️.json `upgradeBaseline` */
export function pickUpgradeCandidateV1(source:RunningCodeSourceV1,startedMs:number,runningDigest:string,runningCreatedMs:number|undefined,candidates:readonly Readonly<{digest:string;createdMs:number}>[]):string|undefined{
 const baseline=source==="worktree"?startedMs:runningCreatedMs??startedMs;
 return candidates.find(item=>item.digest!==runningDigest&&item.createdMs>baseline)?.digest;
}

/** 🕰️ The sealed time of the snapshot the daemon runs: its local copy, else the copy of the store; `undefined` when neither is readable. */
export async function runningSealedMsV1(worktree:string,storeRoot:string,digest:string):Promise<number|undefined>{
 for(const directory of [codeSnapshotDirectoryV1(worktree,digest),join(storeRoot,"v1","bootstrap","code",digest)]){
  try{const seal=JSON.parse(await readFile(join(directory,"sealed.json"),"utf8")) as {digest?:unknown;createdMs?:unknown};if(seal.digest===digest&&typeof seal.createdMs==="number")return seal.createdMs;}catch{}
 }
 return undefined;
}

/** 🔎️ The intact snapshot a running daemon should move to: the best snapshot of the store (the pin of the highest event version first) that `pickUpgradeCandidateV1` admits, that is intact and that carries the replica script; `undefined` when the daemon is on it, newer than it or the store offers none. */
export async function upgradeCandidateV1(storeRoot:string,runningDigest:string,startedMs:number,running:Readonly<{source:RunningCodeSourceV1;sealedMs?:number}>={source:"worktree"}):Promise<Readonly<{digest:string;createdMs:number}>|undefined>{
 const listed=await listStoreCodeForUpgradeV1(storeRoot),admitted=new Set<string>();
 for(;;){
  const digest=pickUpgradeCandidateV1(running.source,startedMs,runningDigest,running.sealedMs,listed.filter(item=>!admitted.has(item.digest)));
  if(digest===undefined)return undefined;
  const candidate=listed.find(item=>item.digest===digest)!;
  admitted.add(digest);
  if(await verifyCodeSnapshotV1(candidate.directory)!==null)continue;
  if(!await carriesReplicaV1(candidate.directory))continue;
  return {digest:candidate.digest,createdMs:candidate.createdMs};
 }
}

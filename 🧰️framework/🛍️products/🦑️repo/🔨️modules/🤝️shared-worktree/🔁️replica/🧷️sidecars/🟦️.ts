import {spawn,spawnSync,type ChildProcess} from "node:child_process";
import {createHash,randomBytes} from "node:crypto";
import {closeSync,fstatSync,mkdirSync,openSync,readFileSync,readSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {readdir,readFile} from "node:fs/promises";
import {dirname,join,relative,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {compileJsonSchemaSubset,type CompiledJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {processHolderAliveV1} from "../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {machinePathV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {rotateLogV1} from "../../🛡️resilience/🟦️.ts";
import {followRepoInstallationEnvironmentV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🔁️reexec/🟦️.ts";

/** 🧷️ One child the replica daemon supervises, as the topology declares it: a script below `root` (`worktree`: the replicated checkout, `code`: the tree of the code this daemon runs, see `sidecarCodeRootV1`) with its arguments, the machines it runs on (`member`: every machine, `server`: the group server only) and what it needs (`platform-peer`: at least one other machine of the same platform has attested). */
export type SidecarChildV1=Readonly<{name:string;script:string;arguments:readonly string[];roles:readonly ("member"|"server")[];requires:"none"|"platform-peer";enabled:boolean;root:"worktree"|"code";onRetired:"stop"|"run"|"execute-only";outlives:boolean}>;

/** 🚦️ The retirement of the origin as the supervisor sees it: `none`, `record` (retired.json in force while the checkout follows the fleet) or `held` (sync switched off or the retirement not read yet, so the checkout may be stale). The modes that start in each are the `Retirement` table of the schema. */
export type SidecarRetirementV1="none"|"record"|"held";

/** 🚀️ Whether a child of `onRetired` mode `mode` starts under `retirement`: always without retirement, otherwise when the `Retirement` table of the schema lists the retirement for the mode. */
export const sidecarStartsWhileV1=(mode:SidecarChildV1["onRetired"],retirement:SidecarRetirementV1):boolean=>retirement==="none"||(schema.definitions.Retirement.const.starts[mode] as readonly string[]).includes(retirement);

/** 🌳️ The root of the code this daemon runs: the worktree, or the `files` tree of the sealed snapshot it was started from, so a `code` child runs the same generation as the daemon even while the worktree lags. */
export const sidecarCodeRootV1=resolve(dirname(fileURLToPath(import.meta.url)),"..","..","..","..","..","..","..");

/** 🎚️ The `sidecars` setting of the topology: the master switch, how long a healthy daemon waits before starting children, the restart back-off (first delay, ceiling, and the run time after which the count of failures starts again), the grace a stopping child gets before it is killed, and the children. */
export type SidecarSettingsV1=Readonly<{enabled:boolean;startAfterSeconds:number;restart:Readonly<{initialMilliseconds:number;maximumMilliseconds:number;stableMilliseconds:number}>;graceSeconds:number;children:readonly SidecarChildV1[]}>;

/** 🩺️ What `health.json` reports about one child: `off` (not wanted here), `waiting` (wanted, not started yet), `running`, `backoff` (ended, restart scheduled), `stopped` (stopped with the daemon). */
export type SidecarStateV1=Readonly<{name:string;state:"off"|"waiting"|"running"|"backoff"|"stopped";pid:number|null;restarts:number;sinceMs:number;lastExit:string|null;nextStartMs:number|null}>;

/** 🛰️ The facts the daemon knows about its machine. */
export type SidecarFactsV1=Readonly<{worktree:string;storeRoot:string;originId:string;groupId:string;platform:"linux"|"macos"|"windows"}>;

/** 🔌️ The running supervisor: `tick` is called by the daemon on every round and never throws or blocks, `report` is what `health.json` carries, `stop` ends every child (SIGTERM, kill after the grace) and resolves when they are gone, `release` lets go of them without ending them so that the next daemon adopts them (the daemon restarts for new code or is ended by its watchdog). */
/** 🚪️ Whether the supervisor loop may tick: once the attester finished booting, or, when its code probe or first git observation hangs, after `Protocol.bootGraceMilliseconds` since the daemon started, so a wedged boot never leaves the roles unsupervised. */
export const sidecarGateOpenV1=(attesterReady:boolean,startedMs:number,nowMs:number,graceMs:number=sidecarProtocolV1.bootGraceMilliseconds):boolean=>attesterReady||nowMs-startedMs>=graceMs;

/** 🩺️ What the daemon publishes as `origins/<origin>/sidecars.json` (see `Health` of the schema). */
export type SidecarHealthV1=Readonly<{version:1;originId:string;wallMs:number;tickMs:number|null;ticks:number;gate:Readonly<{healthy:boolean;attesterReady:boolean;admitted:boolean;parked:boolean;store:string}>;roles:readonly Readonly<{name:string;state:SidecarStateV1["state"];pid:number|null;startedMs:number|null;recordAgeMs:number|null;lastExit:string|null;restarts:number;tail:readonly string[]}>[]}>;

export type SidecarsV1=Readonly<{tick:(healthy:boolean,retirement:SidecarRetirementV1)=>void;health:(gate:Readonly<{attesterReady:boolean;admitted:boolean;parked:boolean;store:string}>)=>SidecarHealthV1;report:()=>readonly SidecarStateV1[];stop:()=>Promise<void>;release:()=>void}>;

/** 🪪️ What the launcher of a sidecar keeps fresh in `.cache/f/sidecars/<name>.json` (see `🧬️schema/🔣️.json`): who runs, since when, when it last wrote, and the hash of the entry script it runs. */
export type SidecarRecordV1=Readonly<{version:1;name:string;pid:number;startMs:number;startedMs:number;wallMs:number;entrySha256:string}>;

/** 🎫️ What the daemon keeps fresh in `.cache/f/sidecars/<name>.lease` while it owns the sidecar. */
export type SidecarLeaseV1=Readonly<{version:1;pid:number;wallMs:number}>;

/** ⏳️ The times of the adoption protocol in milliseconds (and the bound of a log: a log file of a sidecar above `logMaximumBytes` keeps its last `logKeepBytes`, checked every `logCheckMilliseconds`, in place, so a launcher that runs for days never grows it): the daemon renews the lease every 5 s, the launcher writes its record every 2 s, a record counts as alive for 15 s and a launcher without a renewed lease ends itself after 2 h (a daemon that restarts within that time adopts the sidecar instead of starting another). */
export const sidecarProtocolV1=Object.freeze({renewMilliseconds:5_000,recordMilliseconds:2_000,aliveMilliseconds:15_000,leaseMilliseconds:7_200_000,logMaximumBytes:4*1048576,logKeepBytes:1048576,logCheckMilliseconds:60_000,staleMilliseconds:900_000,expireMilliseconds:1_800_000,heartbeatCheckMilliseconds:30_000,healthPublishMilliseconds:30_000,bootGraceMilliseconds:120_000,startDeadlineMilliseconds:600_000,tailLines:20,tailLineCharacters:240,tailBytes:16_384});

const validators=new Map<string,CompiledJsonSchemaSubset>();
const requireShape=(definition:"Record"|"Lease"|"Health",value:unknown):void=>{
 let validator=validators.get(definition);
 if(validator===undefined){validator=compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},schema);validators.set(definition,validator);}
 const errors=validator.validate(value);
 if(errors.length)throw Error(`Closed sidecar ${definition.toLowerCase()} required: ${errors[0]}`);
};

/** 📍️ The files of the adoption protocol of one sidecar below the worktree. */
export function sidecarFilesV1(worktree:string,name:string):Readonly<{record:string;lease:string}>{
 const directory=join(worktree,".cache","f","sidecars");
 return {record:join(directory,`${name}.json`),lease:join(directory,`${name}.lease`)};
}

/** #️⃣ The sha256 of an entry script and of every file it reaches through relative `import`, `export … from` and `import()` specifiers (modules, schemas, JSON), the identity of the code a launcher was started from: an edit of a module the entry imports retires the running sidecar like an edit of the entry; `undefined` when the entry cannot be read. */
export function sidecarEntryHashV1(file:string):string|undefined{
 const seen=new Map<string,Buffer>(),pending=[resolve(file)],pattern=/(?:\bfrom\s*|\bimport\s*\(?\s*)["'](\.{1,2}\/[^"']+)["']/gu;
 while(pending.length>0){
  const path=pending.pop() as string;
  if(seen.has(path))continue;
  let bytes:Buffer;try{bytes=readFileSync(path);}catch{if(seen.size===0)return undefined;continue;}
  seen.set(path,bytes);
  if(/\.(?:mjs|js|ts|mts)$/u.test(path))for(const match of bytes.toString("utf8").matchAll(pattern))pending.push(resolve(dirname(path),match[1]));
 }
 const hash=createHash("sha256"),entry=resolve(file);
 for(const path of [...seen.keys()].sort())hash.update(path===entry?"entry":relative(dirname(entry),path)).update("\0").update(seen.get(path) as Buffer).update("\0");
 return hash.digest("hex");
}

function writeAtomicV1(file:string,text:string):void{
 mkdirSync(dirname(file),{recursive:true});
 const temporary=`${file}.${process.pid}.${randomBytes(4).toString("hex")}.tmp`;
 try{writeFileSync(temporary,text);renameSync(temporary,file);}catch(error){rmSync(temporary,{force:true});throw error;}
}

/** ✍️ Replaces the record of a sidecar (tmp + rename), validated against the schema. */
export function writeSidecarRecordV1(file:string,record:SidecarRecordV1):void{requireShape("Record",record);writeAtomicV1(file,JSON.stringify(record));}

/** 📖️ Reads a record; `undefined` when there is none or it is not closed. */
export function readSidecarRecordV1(file:string):SidecarRecordV1|undefined{
 try{const value=JSON.parse(readFileSync(file,"utf8")) as unknown;requireShape("Record",value);return value as SidecarRecordV1;}catch{return undefined;}
}

/** 🎫️ The lease file of one launcher: the base path of the record with the launcher's own pid (`<name>.<pid>.lease`), so a launcher that a newer one replaced never has its lease renewed and leaves by itself. */
export function sidecarLeaseOfV1(base:string,pid:number):string{return base.endsWith(".lease")?`${base.slice(0,-6)}.${pid}.lease`:`${base}.${pid}`;}

/** ✍️ Renews the lease of a sidecar for the process `pid`. */
export function writeSidecarLeaseV1(file:string,pid:number,now:number):void{const lease:SidecarLeaseV1={version:1,pid,wallMs:now};requireShape("Lease",lease);writeAtomicV1(file,JSON.stringify(lease));}

/** ⌛️ Whether the lease of a sidecar ran out: the file is missing or unreadable and `sinceMs` (the start of the asking launcher) is more than `expireMilliseconds` ago, or its last renewal is. A clock that moved back does not expire a lease. */
export function sidecarLeaseExpiredV1(file:string,now:number,expireMilliseconds:number,sinceMs:number):boolean{
 try{const value=JSON.parse(readFileSync(file,"utf8")) as unknown;requireShape("Lease",value);return now-(value as SidecarLeaseV1).wallMs>expireMilliseconds;}
 catch{return now-sinceMs>expireMilliseconds;}
}

/** 🫀️ Whether the launcher named by a record still lives (pid with creation time; a reused pid is another process). */
export function sidecarRecordLivesV1(record:Readonly<{pid:number;startMs:number}>):boolean{return processHolderAliveV1(record);}

/** 🛟️ The launchers of the children that outlive their daemon (`outlives`) and live now, by their records below `worktree`: the processes a termination of the daemon tree must spare, because the next daemon adopts them and their roles keep serving (a build agent that is ended with the daemon leaves the roster of the scheduler until the next daemon has started it again).
 * @see ../../🗺️topology/🧬️schema/🔣️.json */
export function outlivingLaunchersV1(worktree:string,children:readonly Readonly<{name:string;outlives:boolean}>[]):readonly Readonly<{pid:number;startMs:number}>[]{
 return children.flatMap(child=>{
  if(!child.outlives)return [];
  const record=readSidecarRecordV1(sidecarFilesV1(worktree,child.name).record);
  return record!==undefined&&sidecarRecordLivesV1(record)?[{pid:record.pid,startMs:record.startMs}]:[];
 });
}

/** ⏱️ The restart delay after `failures` consecutive failed runs: the first delay doubled per failure up to the ceiling. */
export function sidecarBackoffMillisecondsV1(restart:SidecarSettingsV1["restart"],failures:number):number{
 return Math.min(restart.maximumMilliseconds,restart.initialMilliseconds*2**Math.max(0,Math.min(failures-1,30)));
}

/** 🎯️ Which children a machine wants: enabled ones whose role matches the machine, that the `SEMIO_FLEET_SIDECARS` override names (`off` switches all off, a comma list keeps only those names), and (for `platform-peer`) only when `peers` other machines of its platform exist. */
export function wantedSidecarsV1(settings:SidecarSettingsV1,server:boolean,peers:number,override?:string):readonly SidecarChildV1[]{
 if(!settings.enabled||override==="off")return [];
 const names=override===undefined||override===""?undefined:new Set(override.split(",").map(name=>name.trim()));
 return settings.children.filter(child=>child.enabled&&child.roles.includes(server?"server":"member")&&(child.requires==="none"||peers>0)&&(names===undefined||names.has(child.name)));
}

/** 👥️ The number of other machines of the same platform that attested within ten minutes, read from the store (`origins/*\/attest.json`); a store that does not answer within `timeoutMilliseconds` counts as unknown (`undefined`). */
export async function countPlatformPeersV1(facts:Pick<SidecarFactsV1,"storeRoot"|"originId"|"platform">,nowMs:number,timeoutMilliseconds=5000):Promise<number|undefined>{
 const work=(async()=>{
  let count=0;
  for(const origin of await readdir(join(facts.storeRoot,"v1","origins"))){
   if(origin===facts.originId)continue;
   try{const value=JSON.parse(await readFile(join(facts.storeRoot,"v1","origins",origin,"attest.json"),"utf8")) as {platform?:unknown;wallMs?:unknown};if(value.platform===facts.platform&&typeof value.wallMs==="number"&&nowMs-value.wallMs<600_000)count++;}catch{}
  }
  return count;
 })();
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{return await Promise.race([work,new Promise<undefined>(done=>{timer=setTimeout(()=>{done(undefined);},timeoutMilliseconds);})]);}catch{return undefined;}finally{clearTimeout(timer);}
}

/** 💓️ The freshest heartbeat a child wrote, from the records `Heartbeats` of the schema declares for it below `<store>/v1/origins/<origin>/`: its age and file; `undefined` when none is declared or none is readable (a store that does not answer never ends a child). */
export function sidecarHeartbeatAgeV1(storeRoot:string,origin:string,name:string,nowMs:number):Readonly<{ageMs:number;file:string}>|undefined{
 const declared=(schema.definitions.Heartbeats.const as Readonly<Record<string,readonly Readonly<{file:string;field:string}>[]>>)[name];
 let best:{ageMs:number;file:string}|undefined;
 for(const row of declared??[])try{
  const at=(JSON.parse(readFileSync(join(storeRoot,"v1","origins",origin,row.file),"utf8")) as Record<string,unknown>)[row.field];
  if(typeof at!=="number"||!Number.isFinite(at))continue;
  const ageMs=Math.max(0,nowMs-at);
  if(best===undefined||ageMs<best.ageMs)best={ageMs,file:row.file};
 }catch{}
 return best;
}

/** 💓️ The beat file of a child: process, wall clock of the last write and age of its main loop then. */
export type SidecarBeatV1=Readonly<{file:string;pid:number;atMs:number;loopAgeMs:number}>;

/** 💓️ Reads the beat file the schema declares (`Beats`) for a child below the machine path of the worktree; `undefined` when none is declared, readable or a beat. */
export function readSidecarBeatV1(worktree:string,name:string):SidecarBeatV1|undefined{
 const declared=(schema.definitions.Beats.const as Readonly<Record<string,Readonly<{file:string;directory:readonly string[]}>>>)[name];
 if(declared===undefined)return undefined;
 try{
  const row=JSON.parse(readFileSync(machinePathV1(worktree,...declared.directory,declared.file),"utf8")) as Partial<SidecarBeatV1>&{version?:number};
  return row.version===1&&Number.isInteger(row.pid)&&Number.isFinite(row.atMs)&&Number.isFinite(row.loopAgeMs)?{file:declared.file,pid:row.pid!,atMs:row.atMs!,loopAgeMs:row.loopAgeMs!}:undefined;
 }catch{return undefined;}
}

/** ⌛️ The record a child must keep fresh (`Expiry` of the schema) and its age; `undefined` when none is declared or readable (a store that does not answer never ends a child). */
export function sidecarRecordAgeV1(storeRoot:string,origin:string,name:string,nowMs:number):Readonly<{ageMs:number;file:string}>|undefined{
 const declared=(schema.definitions.Expiry.const as Readonly<Record<string,Readonly<{file:string;field:string}>>>)[name];
 if(declared===undefined)return undefined;
 try{
  const at=(JSON.parse(readFileSync(join(storeRoot,"v1","origins",origin,declared.file),"utf8")) as Record<string,unknown>)[declared.field];
  return typeof at==="number"&&Number.isFinite(at)?{ageMs:Math.max(0,nowMs-at),file:declared.file}:undefined;
 }catch{return undefined;}
}

/** ⌛️ The verdict on a child whose required record expired, shared with the Rust twin through the language-agnostic fixture: `record-expired <file> <n> s old, bound <n> s` when the child runs for the bound and the record is as old as the bound, however alive its own process looks (its beat ticks); `undefined` otherwise. */
export function sidecarRecordExpiredNoteV1(input:Readonly<{startedMs:number;nowMs:number;expireMs:number;record:Readonly<{file:string;ageMs:number}>|null}>):string|undefined{
 if(input.nowMs-input.startedMs<input.expireMs||input.record===null||input.record.ageMs<input.expireMs)return undefined;
 return `record-expired ${input.record.file} ${Math.round(input.record.ageMs/1000)} s old, bound ${Math.round(input.expireMs/1000)} s`;
}

/** 🩺️ The verdict on a running child, a pure function shared with the Rust twin through the language-agnostic fixture: `heartbeat-stale <file> <n> s old, bound <n> s` when the child runs longer than the bound and its own launcher record has been silent (`record`), a beat written since it started (by it or by the process it supervises) is the proof of life: a record silent while that beat ticks is a busy child, left alone; the beat standing still (loop age grown by the time since the write) or the freshest of its declared records is as old as `staleMs`, in this order; `undefined` otherwise. */
export function sidecarStaleNoteV1(input:Readonly<{pid:number;startedMs:number;nowMs:number;staleMs:number;recordSilentMs:number|null;beat:SidecarBeatV1|null;heartbeat:Readonly<{file:string;ageMs:number}>|null}>):string|undefined{
 if(input.nowMs-input.startedMs<input.staleMs)return undefined;
 const own=input.beat!==null&&input.beat.atMs>=input.startedMs?{file:input.beat.file,ageMs:input.beat.loopAgeMs+Math.max(0,input.nowMs-input.beat.atMs)}:null;
 if(own!==null&&own.ageMs<input.staleMs)return undefined;
 const found=input.recordSilentMs!==null&&input.recordSilentMs>=input.staleMs?{file:"record",ageMs:input.recordSilentMs}:own!==null?own:input.heartbeat!==null&&input.heartbeat.ageMs>=input.staleMs?input.heartbeat:undefined;
 return found===undefined?undefined:`heartbeat-stale ${found.file} ${Math.round(found.ageMs/1000)} s old, bound ${Math.round(input.staleMs/1000)} s`;
}

/** 🪪️ What a daemon does with the record of a living sidecar process: `free` (silent for longer than alive but not yet stale: start another), `adopted` (alive and its entry script unchanged), `retire-stale` (silent for the stale bound: end it, noting why) or `retire` (end it for other code). A pure function shared with the Rust twin through the fixture. */
export function sidecarClaimVerdictV1(input:Readonly<{silentMs:number;entryMatches:boolean;aliveMs:number;staleMs:number}>):"free"|"adopted"|"retire"|"retire-stale"{
 if(input.silentMs>input.aliveMs&&input.silentMs<input.staleMs)return "free";
 if(input.silentMs<=input.aliveMs&&input.entryMatches)return "adopted";
 return input.silentMs>=input.staleMs?"retire-stale":"retire";
}

/** 🪓️ Signals a child and everything it started: on POSIX the child is its own process group leader (it was launched detached), so the signal goes to the whole group (`-pid`), which ends an install or compiler it left running instead of orphaning it with the locks it holds; on Windows `taskkill /T` ends the tree. Falls back to the single process when it is no group leader. */
export function signalSidecarTreeV1(pid:number,signal:NodeJS.Signals):void{
 if(process.platform==="win32"){try{spawnSync("taskkill",["/PID",String(pid),"/T",...signal==="SIGKILL"?["/F"]:[]],{stdio:"ignore",windowsHide:true});}catch{}return;}
 try{process.kill(-pid,signal);return;}catch{}
 try{process.kill(pid,signal);}catch{}
}

/** 🛑️ A child that never beat: `start-stalled no beat <n> s after start, bound <n> s` when it runs for the start deadline and no beat of its own (a declared record or its process beat) was written since it started (`beatMs` is the wall clock of the freshest one, `null` when none is readable); `undefined` otherwise. A pure function shared with the Rust twin through the fixture. */
export function sidecarStartStalledNoteV1(input:Readonly<{startedMs:number;nowMs:number;deadlineMs:number;beatMs:number|null}>):string|undefined{
 const ran=input.nowMs-input.startedMs;
 if(ran<input.deadlineMs||(input.beatMs!==null&&input.beatMs>=input.startedMs))return undefined;
 return `start-stalled no beat ${Math.round(ran/1000)} s after start, bound ${Math.round(input.deadlineMs/1000)} s`;
}

/** 📜️ The last lines of a log text: at most `lines`, each without control characters and cut to `characters`, empty lines dropped. A pure function shared with the Rust twin through the fixture. */
export function sidecarTailLinesV1(text:string,lines:number,characters:number):string[]{
 return text.split("\n").map(line=>line.replace(/[\u0000-\u001f\u007f]/gu,"").trim()).filter(line=>line!=="").map(line=>[...line].slice(0,characters).join("")).slice(-lines);
}

/** 📜️ The tail of a child's log file: the last `Protocol.tailBytes` read, then `sidecarTailLinesV1`; empty when the file is not there. */
export function readSidecarTailV1(file:string):string[]{
 try{
  const handle=openSync(file,"r");
  try{
   const size=fstatSync(handle).size,length=Math.min(size,sidecarProtocolV1.tailBytes),buffer=Buffer.alloc(length);
   readSync(handle,buffer,0,length,size-length);
   return sidecarTailLinesV1(buffer.toString("utf8"),sidecarProtocolV1.tailLines,sidecarProtocolV1.tailLineCharacters);
  }finally{closeSync(handle);}
 }catch{return [];}
}

type Slot={stalled?:boolean;spec:SidecarChildV1;state:SidecarStateV1["state"];proc?:ChildProcess;adopted?:ReturnType<typeof setInterval>;pid:number|null;startedMs:number;sinceMs:number;failures:number;restarts:number;lastExit:string|null;nextStartMs:number|null;checkedMs?:number;note?:string;ending?:Promise<void>;halt?:SidecarStateV1["state"]};

/** 🚀️ Starts the supervisor of the daemon. Children are crash-isolated from the daemon (own processes, their failures only schedule a restart with back-off and are visible in `report`), start only once `tick(true)` says the daemon is healthy and `startAfterSeconds` have passed, follow the wanted set as the number of platform peers changes, write their output to `.cache/f/sidecars/<name>.log` (kept below 4 MiB by rotating in place, a minute at most after it grew) and run detached, owned by a lease file (`SEMIO_FLEET_SIDECAR_LEASE`) that the daemon renews every 5 s: a child outlives the daemon, so a daemon that restarts for whatever reason (code switch, killed by its watchdog, crash) *adopts* a child whose record (`SEMIO_FLEET_SIDECAR_RECORD`, written by its launcher) is alive and whose entry script is unchanged, instead of stopping and starting it; a child whose entry script changed is ended and started again, and a child whose lease nobody renews for 2 hours ends itself. `launch` replaces the process start and `codeRoot` the root of `code` children in tests. */
export function createSidecarsV1(options:Readonly<{settings:SidecarSettingsV1;facts:SidecarFactsV1;environment?:Readonly<Record<string,string|undefined>>;now?:()=>number;peers?:()=>Promise<number|undefined>;launch?:(command:string,args:readonly string[],env:NodeJS.ProcessEnv,log:number)=>ChildProcess;peersMilliseconds?:number;codeRoot?:string;protocol?:Partial<Record<keyof typeof sidecarProtocolV1,number>>}>):SidecarsV1{
 const now=options.now??Date.now,environment=options.environment??process.env,server=options.facts.originId===`${options.facts.groupId}-server`,bootedMs=now(),restart=options.settings.restart;
 const slots=options.settings.children.map((spec):Slot=>({spec,state:"off",pid:null,startedMs:0,sinceMs:bootedMs,failures:0,restarts:0,lastExit:null,nextStartMs:null}));
 const directory=join(options.facts.worktree,".cache","f","sidecars"),read=options.peers??(()=>countPlatformPeersV1(options.facts,now()));
 let tickedMs:number|null=null,ticks=0,lastHealthy=false;
 let peers:number|undefined,peersAt=-Infinity,reading=false,stopping=false,lastTick=-Infinity,zeroReads=0;
 const set=(slot:Slot,state:Slot["state"]):void=>{if(slot.state!==state){slot.state=state;slot.sinceMs=now();}};
 const refreshPeers=():void=>{
  if(reading||now()-peersAt<(options.peersMilliseconds??60_000))return;
  reading=true;peersAt=now();
  void read().then(count=>{if(count!==undefined){zeroReads=count===0?zeroReads+1:0;peers=count;}},()=>{}).finally(()=>{reading=false;});
 };
 const logFile=(name:string):number=>{
  mkdirSync(directory,{recursive:true});
  const file=join(directory,`${name}.log`);
  return openSync(file,"a");
 };
 const launch=options.launch??((command,args,env,log)=>spawn(command,[...args],{env,stdio:["ignore",log,log],windowsHide:true,detached:true}));
 const protocol={...sidecarProtocolV1,...options.protocol},retiring=new Map<number,number>();
 let leasedAt=-Infinity,loggedAt=-Infinity;
 const entryOf=(slot:Slot):string=>join(slot.spec.root==="code"?options.codeRoot??sidecarCodeRootV1:options.facts.worktree,...slot.spec.script.split("/"));
 const settle=(slot:Slot,why:string):void=>{
  const ran=now()-slot.startedMs,ended=slot.pid;delete slot.proc;slot.pid=null;slot.lastExit=slot.note===undefined?why:`${slot.note} (${why})`;delete slot.note;revoke(slot,ended);
  if(slot.adopted!==undefined){clearInterval(slot.adopted);delete slot.adopted;}
  if(stopping||slot.halt!==undefined){set(slot,slot.halt??"stopped");delete slot.halt;slot.nextStartMs=null;}
  else{slot.failures=slot.stalled===true?slot.failures+1:ran>=restart.stableMilliseconds?1:slot.failures+1;slot.restarts++;slot.nextStartMs=now()+sidecarBackoffMillisecondsV1(restart,slot.failures);set(slot,"backoff");}
  delete slot.stalled;
 };
 const renew=(slot:Slot):void=>{if(slot.pid===null)return;try{writeSidecarLeaseV1(sidecarLeaseOfV1(sidecarFilesV1(options.facts.worktree,slot.spec.name).lease,slot.pid),process.pid,Date.now());}catch{}};
 const revoke=(slot:Slot,pid:number|null):void=>{const base=sidecarFilesV1(options.facts.worktree,slot.spec.name).lease;try{rmSync(base,{force:true});if(pid!==null)rmSync(sidecarLeaseOfV1(base,pid),{force:true});}catch{}};
 const begin=(slot:Slot):void=>{
  let log=-1;
  try{
   log=logFile(slot.spec.name);
   const files=sidecarFilesV1(options.facts.worktree,slot.spec.name);
   rmSync(files.record,{force:true});revoke(slot,null);
   const env:NodeJS.ProcessEnv={...followRepoInstallationEnvironmentV1({...environment}),SEMIO_FLEET_ROOT:options.facts.worktree,SEMIO_WORKSPACE_ROOT:options.facts.worktree,SEMIO_FLEET_ORIGIN:options.facts.originId,SEMIO_FLEET_GROUP:options.facts.groupId,SEMIO_FLEET_STORE_ROOT:options.facts.storeRoot,SEMIO_FLEET_SIDECAR:slot.spec.name,SEMIO_FLEET_SIDECAR_RECORD:files.record,SEMIO_FLEET_SIDECAR_LEASE:files.lease,SEMIO_FLEET_SIDECAR_LEASE_MS:String(protocol.leaseMilliseconds)};
   const proc=launch(process.execPath,[entryOf(slot),...slot.spec.arguments],env,log);
   slot.proc=proc;slot.pid=proc.pid??null;slot.startedMs=now();slot.nextStartMs=null;set(slot,"running");renew(slot);
   const done=new Promise<void>(finish=>{
    let settled=false;
    const end=(why:string):void=>{
     if(settled)return;settled=true;
     settle(slot,why);
     finish();
    };
    proc.on("error",error=>{end(`could not run: ${error.message}`);});
    proc.on("exit",(code,signal)=>{end(signal!==null?`signal ${signal}`:`exit ${code}`);});
   });
   slot.ending=done;
  }catch(error){
   slot.failures++;slot.restarts++;slot.lastExit=`could not start: ${(error as Error).message}`;slot.nextStartMs=now()+sidecarBackoffMillisecondsV1(restart,slot.failures);set(slot,"backoff");
  }finally{if(log>=0)try{closeSync(log);}catch{}}
 };
 const adopt=(slot:Slot,record:SidecarRecordV1):void=>{
  slot.pid=record.pid;slot.startedMs=record.startedMs;slot.nextStartMs=null;slot.lastExit=null;set(slot,"running");revoke(slot,null);renew(slot);
  slot.ending=new Promise<void>(finish=>{
   slot.adopted=setInterval(()=>{if(!sidecarRecordLivesV1(record)){settle(slot,"adopted process ended");finish();}},200);
   slot.adopted.unref?.();
  });
 };
 const claim=(slot:Slot,at:number):"adopted"|"waiting"|"free"=>{
  const record=readSidecarRecordV1(sidecarFilesV1(options.facts.worktree,slot.spec.name).record);
  if(record===undefined||record.name!==slot.spec.name||!sidecarRecordLivesV1(record))return "free";
  const silent=Date.now()-record.wallMs,verdict=sidecarClaimVerdictV1({silentMs:silent,entryMatches:record.entrySha256===sidecarEntryHashV1(entryOf(slot)),aliveMs:protocol.aliveMilliseconds,staleMs:protocol.staleMilliseconds});
  if(verdict==="free")return "free";
  if(verdict==="adopted"){adopt(slot,record);return "adopted";}
  if(verdict==="retire-stale")slot.lastExit=`heartbeat-stale record ${Math.round(silent/1000)} s old, bound ${Math.round(protocol.staleMilliseconds/1000)} s (process ${record.pid} alive, ended before the restart)`;
  const first=retiring.get(record.pid);
  if(first===undefined){retiring.set(record.pid,at);signalSidecarTreeV1(record.pid,"SIGTERM");}
  else if(at-first>=options.settings.graceSeconds*1000)signalSidecarTreeV1(record.pid,"SIGKILL");
  slot.nextStartMs=at+250;
  return "waiting";
 };
 const letGo=(slot:Slot):void=>{if(slot.adopted!==undefined){clearInterval(slot.adopted);delete slot.adopted;}slot.proc?.unref();};
 const end=(slot:Slot):Promise<void>=>{
  const proc=slot.proc,done=slot.ending;
  if(done===undefined)return Promise.resolve();
  const pid=proc?.pid??slot.pid;
  if(proc===undefined&&pid===null)return Promise.resolve();
  const send=(signal:NodeJS.Signals):void=>{if(pid!==null&&pid!==undefined)signalSidecarTreeV1(pid,signal);else try{proc?.kill(signal);}catch{}};
  send("SIGTERM");
  const timer=setTimeout(()=>{send("SIGKILL");},options.settings.graceSeconds*1000);
  return done.finally(()=>{clearTimeout(timer);});
 };
 return Object.freeze({
  tick:(healthy:boolean,retirement:SidecarRetirementV1):void=>{
   try{
    const at=now();
    if(stopping||at-lastTick<200)return;
    lastTick=at;tickedMs=at;ticks++;lastHealthy=healthy;refreshPeers();
    const ready=healthy&&at-bootedMs>=options.settings.startAfterSeconds*1000,wanted=new Set(wantedSidecarsV1(options.settings,server,peers??0,environment.SEMIO_FLEET_SIDECARS).map(child=>child.name));
    const renewing=at-leasedAt>=protocol.renewMilliseconds;
    if(renewing)leasedAt=at;
    if(at-loggedAt>=protocol.logCheckMilliseconds){loggedAt=at;for(const slot of slots)void rotateLogV1(join(directory,`${slot.spec.name}.log`),{maxBytes:protocol.logMaximumBytes,keepBytes:protocol.logKeepBytes}).catch(()=>false);}
    for(const slot of slots){
     const name=slot.spec.name,keep=wanted.has(name)||slot.spec.requires==="platform-peer"&&slot.state==="running"&&zeroReads<3&&wantedSidecarsV1(options.settings,server,1,environment.SEMIO_FLEET_SIDECARS).some(child=>child.name===name);
     if(slot.state==="running"){
      if(!keep){slot.halt="off";void end(slot);continue;}
      if(renewing)renew(slot);
      if(slot.note===undefined&&at-(slot.checkedMs??-Infinity)>=protocol.heartbeatCheckMilliseconds){
       slot.checkedMs=at;
       const own=readSidecarRecordV1(sidecarFilesV1(options.facts.worktree,name).record),young=at-slot.startedMs<protocol.staleMilliseconds;
       const beat=readSidecarBeatV1(options.facts.worktree,name)??null,heartbeat=sidecarHeartbeatAgeV1(options.facts.storeRoot,options.facts.originId,name,at)??null;
       const beatMs=Math.max(...[heartbeat===null?-Infinity:at-heartbeat.ageMs,beat!==null?beat.atMs:-Infinity,own===undefined?-Infinity:own.wallMs]);
       const never=sidecarStartStalledNoteV1({startedMs:slot.startedMs,nowMs:at,deadlineMs:protocol.startDeadlineMilliseconds,beatMs:Number.isFinite(beatMs)?beatMs:null});
       if(never!==undefined)slot.stalled=true;
       const note=never??(young||slot.pid===null?undefined:sidecarRecordExpiredNoteV1({startedMs:slot.startedMs,nowMs:at,expireMs:protocol.expireMilliseconds,record:sidecarRecordAgeV1(options.facts.storeRoot,options.facts.originId,name,at)??null})??sidecarStaleNoteV1({pid:slot.pid,startedMs:slot.startedMs,nowMs:at,staleMs:protocol.staleMilliseconds,recordSilentMs:own===undefined?null:Date.now()-own.wallMs,beat,heartbeat}));
       if(note!==undefined){slot.note=note;void end(slot);}
      }
      continue;
     }
     if(slot.state==="stopped")continue;
     if(!wanted.has(name)){if(slot.state!=="off"){set(slot,"off");slot.nextStartMs=null;}continue;}
     if(slot.nextStartMs!==null&&at<slot.nextStartMs)continue;
     if(slot.state==="off")set(slot,"waiting");
     if(claim(slot,at)!=="free")continue;
     if(!ready||!sidecarStartsWhileV1(slot.spec.onRetired,retirement))continue;
     begin(slot);
    }
   }catch{}
  },
  health:(gate):SidecarHealthV1=>{
   const wall=now(),value:SidecarHealthV1={version:1,originId:options.facts.originId,wallMs:wall,tickMs:tickedMs,ticks,gate:{healthy:lastHealthy,...gate},roles:slots.map(slot=>{
    const record=readSidecarRecordV1(sidecarFilesV1(options.facts.worktree,slot.spec.name).record);
    return {name:slot.spec.name,state:slot.state,pid:slot.pid,startedMs:slot.pid===null?null:slot.startedMs,recordAgeMs:record===undefined?null:Math.max(0,Date.now()-record.wallMs),lastExit:slot.lastExit===null?null:slot.lastExit.slice(0,300),restarts:slot.restarts,tail:readSidecarTailV1(join(directory,`${slot.spec.name}.log`))};
   })};
   requireShape("Health",value);return value;
  },
  report:():readonly SidecarStateV1[]=>slots.map(slot=>({name:slot.spec.name,state:slot.state,pid:slot.pid,restarts:slot.restarts,sinceMs:slot.sinceMs,lastExit:slot.lastExit,nextStartMs:slot.nextStartMs})),
  stop:async():Promise<void>=>{stopping=true;await Promise.all(slots.map(slot=>slot.spec.outlives?Promise.resolve(letGo(slot)):end(slot).catch(()=>{})));},
  release:():void=>{stopping=true;for(const slot of slots)letGo(slot);},
 });
}

/** 🚑️ The fleet healer: every machine watches the peers assigned to it, probes them over the mesh (`../🕸️mesh`) and repairs what the policy allows (paused agents, zombies, a stuck or old-code replica, a full disk, a sleeping machine), one action per peer and round, each under a lease in the store, bounded and audited. Also the sidecar entry of mesh and healer (`sidecar`). Rust twin of the pure rules: `🦀️.rs`; oracle: `🧪️tests/🐍️oracle/🐍️.py`.
 * @see ./🧬️schema/🔣️.json
 * @see ../🕸️mesh/🟨️.mjs
 */
import {createHash,randomBytes} from "node:crypto";
import {createSocket} from "node:dgram";
import {appendFileSync,existsSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {meshAdoptStdinV1,meshCallV1,meshReadStoreV1,meshPausedHealV1,meshMacVerdictV1,meshDirectoryV1,meshNoticeV1,meshPlatformV1,meshPolicyV1,meshProvisionV1,meshProbeRoundV1,meshSchemaV1,meshServeReportV1,meshStorePathsV1,meshUsableRosterV1} from "../🕸️mesh/🟨️.mjs";

import healSchemaDocument from "./🧬️schema/🔣️.json" with {type:"json"};
import {heldReleaseNoticeV1,heldReleasePolicyV1,heldReleaseRoundV1} from "./🩹️held-release/🟨️.mjs";
import {heldRestoreRoundV1} from "./🩹️held-release/↩️restore/🟨️.mjs";
import {headsHealRoundV1} from "./🪞️heads/🟨️.mjs";
import {diskSweepNoticeV1,diskSweepPolicyV1,diskSweepRoundV1} from "./🧹️disk-sweep/🟨️.mjs";
import {HEADS_POLICY_V1,headsNoticeV1} from "../../../🎣️tiers/🪞️heads/🟨️.mjs";
import {healLoopEvidenceV1,healLoopMemoryV1,healLoopNoticeV1,healLoopPlanV1,healLoopPolicyV1,healLoopReadV1,healLoopRestartOutcomeV1,healLoopRowsV1,healLoopWriteV1} from "./🔁️loop/🟨️.mjs";

/** 🧬️ The healer schema. */
export const healSchemaV1=healSchemaDocument;

/** 📐️ The healer policy (`Policy` of the schema). */
export const healPolicyV1=Object.freeze(healSchemaV1.definitions.Policy.const);

/** 🗣️ A typed healer notice, both languages filled in. */
export function healNoticeV1(key,params={}){
 const row=healSchemaV1.definitions.Messages.const[key],strings=Object.fromEntries(Object.entries(params).map(([name,value])=>[name,String(value)]));
 const fill=text=>text.replace(/\{([a-z]+)\}/gu,(whole,name)=>strings[name]??whole);
 return {key,params:strings,en:fill(row.en),de:fill(row.de)};
}

/** 🎯️ The healers assigned to a peer: the `count` healers (never the peer itself) with the smallest sha256 of `<peer>|<healer>` (rendezvous hashing, so every machine computes the same answer and a healer that leaves moves only its own peers). A pure function shared with the Rust twin through the fixture. */
export function healAssigneesV1(target,healers,count){
 return healers.filter(healer=>healer!==target).map(healer=>({healer,rank:createHash("sha256").update(`${target}|${healer}`).digest("hex")})).sort((left,right)=>left.rank<right.rank?-1:left.rank>right.rank?1:0).slice(0,count).map(row=>row.healer);
}

/** 🎫️ The verdict on the lease of a peer: `acquire` (none or expired), `renew` (held by this healer) or `held` (another healer acts). A pure function shared with the Rust twin through the fixture. */
export const healLeaseVerdictV1=(lease,nowMs,self)=>lease===null||lease.untilMs<=nowMs?"acquire":lease.holder===self?"renew":"held";

/** 📦️ Whether and why a peer adopts the pinned snapshot: `stuck` (it attests no daemon digest, or its upgrade record is in one of `stuckStates` for `stuckMilliseconds`), `boot` (it has no upgrade record and its boot program, reported by the gate, is older than the pinned snapshot's), else `null`. Only the code is delivered: nothing here reads or writes a retirement, so a retired peer stays retired. A pure function shared with the Rust twin through the fixture. */
export function healAdoptVerdictV1(target,pinned,pinnedBootVersion,rule=healPolicyV1.actions["adopt-code"]){
 if(pinned===null||target.attest===null||target.attest.digest===pinned)return null;
 if(target.attest.digest==="")return "stuck";
 if(target.attest.kind==="native")return rule.olderBootWithoutRecord&&pinnedBootVersion!==null&&pinnedBootVersion!==undefined&&Number.isInteger(target.status?.bootVersion)&&target.status.bootVersion<pinnedBootVersion?"boot":null;
 if(target.newerCode!==null)return rule.stuckStates.includes(target.newerCode.state)&&target.newerCode.ageMs>=rule.stuckMilliseconds?"stuck":null;
 return rule.olderBootWithoutRecord&&pinnedBootVersion!==null&&pinnedBootVersion!==undefined&&Number.isInteger(target.status?.bootVersion)&&target.status.bootVersion<pinnedBootVersion?"boot":null;
}

/** 📈️ The `{ageMs, stalledMs}` of the activity record of `origin` at `nowMs` (`null` when there is none or it is not of this origin): the age of the record in the clock of the store host and the time the loop stood still by the clock of the machine. */
export function healActivityV1(activity,origin,nowMs){
 const stalledMs=healStalledV1(activity,origin);
 return stalledMs===null?null:{ageMs:Math.max(0,nowMs-activity.wallMs),stalledMs};
}

/** 🧭️ How long the loop of a daemon made no progress by its own `activity.json` (`null` when there is none or it is not of this origin): the time from the later of the entry into the current stage (`sinceMs`) and the last change of `done` (`progressMs`) to the `wallMs` of the same file, both of the machine itself, so a clock difference between machines does not matter. A heartbeat of the thread of the duties keeps the attestation fresh while a loop hangs; this is what shows the hang. */
export function healStalledV1(activity,origin){
 if(activity===undefined||activity===null||activity.version!==1||activity.originId!==origin||![activity.wallMs,activity.sinceMs,activity.progressMs].every(Number.isSafeInteger))return null;
 return Math.max(0,activity.wallMs-Math.max(activity.sinceMs,activity.progressMs));
}

/** 📉️ The bounded summary of a collect result that is kept in a failed audit row: freed bytes, free space before and after, the floor, the steps that freed something and the four largest blockers. */
export function healCollectSummaryV1(result){
 return {freedBytes:result.freedBytes??null,freeBeforeBytes:result.freeBeforeBytes??null,freeAfterBytes:result.freeAfterBytes??null,floorBytes:result.floorBytes??null,steps:(result.steps??[]).filter(row=>row.bytes>0).slice(0,8).map(row=>({name:row.name,tier:row.tier,bytes:row.bytes})),blocked:(result.blocked??[]).slice(0,4).map(row=>({name:row.name,bytes:row.bytes,reason:row.reason}))};
}

/** 🧾️ The failure text of a collect that did not reach the floor: what it freed, the free space before and after against the floor and the largest remaining categories with the reason nothing more is removed (`CollectResult` of the mesh schema). */
export function healCollectBlockedV1(result){
 const gib=bytes=>bytes===null||bytes===undefined?"?":(bytes/1073741824).toFixed(1);
 const blocked=(result.blocked??[]).slice(0,4).map(row=>`${row.name} ${gib(row.bytes)} GiB (${row.reason})`).join(", ");
 return `freed ${gib(result.freedBytes)} GiB, free ${gib(result.freeBeforeBytes)} -> ${gib(result.freeAfterBytes)} GiB of floor ${gib(result.floorBytes)} GiB; blocked by: ${blocked===""?"nothing named":blocked}`;
}

/** 🚨️ The notices for the boot faults of the store (`origins/<origin>/boot-fault.json`, written by the boot program of a machine whose last identical failed ends repeat) younger than `maxAgeMs`, sorted by origin: a machine that loops on the same end shows up here instead of looping silently. */
export function healFaultsV1(storeRoot,nowMs=Date.now(),maxAgeMs=3_600_000){
 const root=join(storeRoot,"v1","origins"),rows=[];
 let names=[];try{names=readdirSync(root);}catch{}
 for(const name of names.sort()){
  const fault=readJson(join(root,name,"boot-fault.json"));
  if(fault===undefined||fault.version!==1||fault.originId!==name||!Number.isSafeInteger(fault.count)||!Number.isSafeInteger(fault.wallMs)||nowMs-fault.wallMs>maxAgeMs)continue;
  rows.push({peer:name,count:fault.count,notice:healNoticeV1("heal.boot-fault",{peer:name,count:fault.count,reason:String(fault.reason??"").slice(0,200),minutes:Math.max(0,Math.floor((nowMs-fault.wallMs)/60000))})});
 }
 return rows;
}

/** 🌱️ Whether a machine is alive and advancing by its own `activity.json` (`{ageMs, stalledMs}`, `null` without one): the record is younger than `limitMs` (the activity writer runs from before the lock, so a first pass that loads state or reads the journals shows here before any attestation) and the loop did not stand still for `limitMs`. Such a machine is never restarted or made to adopt code, the first pass is never thrown away. */
export function healProgressingV1(activity,limitMs){
 return activity!==undefined&&activity!==null&&Number.isSafeInteger(activity.ageMs)&&Number.isSafeInteger(activity.stalledMs)&&activity.ageMs<limitMs&&activity.stalledMs<limitMs;
}

/** 🪢️ Whether the replica of a peer is wedged: its process lives (`replicaPid`) but the health record of the daemon is at least `restart-wedged.healthStaleMilliseconds` old while no beat of the daemon is younger than that (a daemon that loads a big state beats without writing health). A pure function shared with the Rust twin and the Python oracle through the fixture.
 * @see ../../🧬️schema/🔣️.json Policy.actions */
export function healWedgedV1(status,rule=healPolicyV1.actions["restart-wedged"]){
 const facts=status?.boot?.facts,limit=rule.healthStaleMilliseconds;
 if(!Number.isInteger(status?.replicaPid))return null;
 if(status.boot===null&&status.blocked?.step==="boot")return limit;
 if(!Number.isSafeInteger(facts?.health?.ageMs)||facts.health.ageMs<limit)return null;
 return Number.isSafeInteger(facts.beat?.ageMs)&&facts.beat.ageMs<limit?null:facts.health.ageMs;
}

/** ⏳️ The start hang phase of a peer (`consent-pending`, `start-hung`: one of `startHangPhases`, written by its service shim for a start that wrote nothing), `null` for any other state. A peer whose start hangs is never restarted, rebaselined or escalated by the plan; the loop rule bounds its restarts and reports it once. A pure function shared with the Rust twin and the Python oracle through the fixture. */
export const healStartHangV1=(status,policy=healPolicyV1)=>{const phase=status?.boot?.state?.phase;return policy.startHangPhases.includes(phase)?phase:null;};

/** 🩺️ The plan of one round: for every assigned peer the first applicable action (resume stopped processes the warden does not hold, reap zombies, end orphans, restart a silent replica whose start does not hang, adopt the pinned code, collect a full disk; wake an unreachable silent peer; `escalate` a peer that stays unproductive for the operators) that is allowed and out of its cool-down, at most `maximumPerHour - hourCount` actions. A pure function shared with the Rust twin through the fixture. */
export function healPlanV1(input,policy=healPolicyV1,mesh=meshPolicyV1){
 const plan=[];let budget=policy.maximumPerHour-input.hourCount;
 for(const target of input.targets){
  if(budget<=0)break;
  const rule=policy.actions,candidates=[],attestAge=target.attest===null?null:target.attest.ageMs,stalled=target.attest?.stalledMs??null,progressing=healProgressingV1(target.activity,rule["restart-replica"].attestStaleMilliseconds),minutes=attestAge===null?"unknown":String(Math.floor(Math.max(attestAge,stalled??0)/60000));
  if(!target.reachable){if(target.macs.length>0&&(attestAge===null||attestAge>=rule.wake.attestStaleMilliseconds))candidates.push({action:"wake",args:target.macs,reason:{key:"heal.wake",params:{peer:target.origin,minutes}}});}
  else if(target.status!==null){
   const status=target.status,paused=status.stopped.filter(row=>row.stoppedForMs>=mesh.resumeAfterSeconds*1000&&row.heldByWarden!==true);
   if(paused.length>0)candidates.push({action:"resume-agents",args:paused.map(row=>String(row.pid)),reason:{key:"heal.resume-agents",params:{peer:target.origin,count:String(paused.length),seconds:String(mesh.resumeAfterSeconds),names:[...new Set(paused.map(row=>row.comm))].join(",")}}});
   const parents=status.zombies.reduce((counts,row)=>({...counts,[row.ppid]:(counts[row.ppid]??0)+1}),{}),crowded=Object.values(parents).filter(count=>count>=rule["reap-zombies"].minimum);
   if(crowded.length>0)candidates.push({action:"reap-zombies",args:[],reason:{key:"heal.reap-zombies",params:{peer:target.origin,count:String(status.zombies.length)}}});
   if((status.orphans??0)>=rule["end-orphans"].minimum)candidates.push({action:"end-orphans",args:[],reason:{key:"heal.end-orphans",params:{peer:target.origin,count:String(status.orphans)}}});
   const hung=healStartHangV1(status,policy)!==null,wedged=hung?null:healWedgedV1(status,rule["restart-wedged"]);
   if(wedged!==null){
    const last=input.history[`${target.origin}|restart-wedged`],age=String(Math.floor(wedged/60000));
    if(last!==undefined&&input.nowMs-last>=rule.rebaseline.settleMilliseconds)candidates.push({action:"rebaseline",args:[],reason:{key:"heal.rebaseline",params:{peer:target.origin,minutes:age}}});
    candidates.push({action:"restart-wedged",args:[],reason:{key:"heal.restart-wedged",params:{peer:target.origin,minutes:age}}});
   }
   if(!hung&&!progressing&&(attestAge===null||attestAge>=rule["restart-replica"].attestStaleMilliseconds||stalled!==null&&stalled>=rule["restart-replica"].attestStaleMilliseconds))candidates.push({action:"restart-replica",args:[],reason:{key:"heal.restart-replica",params:{peer:target.origin,minutes}}});
   const adopt=progressing?null:healAdoptVerdictV1(target,input.pinned,input.pinnedBootVersion??null,rule["adopt-code"]);
   if(adopt!==null)candidates.push({action:"adopt-code",args:[input.pinned],reason:adopt==="boot"?{key:"heal.adopt-boot",params:{peer:target.origin,running:String(status.bootVersion),pinned:String(input.pinnedBootVersion)}}:{key:"heal.adopt-code",params:{peer:target.origin,running:target.attest.digest===""?"none":target.attest.digest.slice(0,12),pinned:input.pinned.slice(0,12)}}});
   if(status.diskFreeBytes!==null&&status.diskFreeBytes<rule["collect-disk"].floorBytes)candidates.push({action:"collect-disk",args:[],reason:{key:"heal.collect-disk",params:{peer:target.origin,free:String(Math.floor(status.diskFreeBytes/1073741824)),floor:String(Math.floor(rule["collect-disk"].floorBytes/1073741824))}}});
  }
  if(!progressing&&healStartHangV1(target.status,policy)===null&&(attestAge===null||attestAge>=rule.escalate.attestStaleMilliseconds||stalled!==null&&stalled>=rule.escalate.attestStaleMilliseconds)){
   const tried=[...new Set(Object.keys(input.history).filter(key=>key.startsWith(`${target.origin}|`)).map(key=>key.slice(target.origin.length+1)).filter(action=>action!=="escalate"))].sort();
   candidates.push({action:"escalate",args:[],reason:{key:"heal.escalate",params:{peer:target.origin,minutes,actions:tried.length===0?"none":tried.join(",")}}});
  }
  const chosen=candidates.find(candidate=>rule[candidate.action].enabled&&(input.history[`${target.origin}|${candidate.action}`]===undefined||input.nowMs-input.history[`${target.origin}|${candidate.action}`]>=rule[candidate.action].cooldownMilliseconds));
  if(chosen!==undefined){plan.push({peer:target.origin,...chosen});budget--;}
 }
 return plan;
}

const readJson=file=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};
const writeAtomic=(file,text)=>{mkdirSync(dirname(file),{recursive:true});const temporary=`${file}.${process.pid}.${randomBytes(4).toString("hex")}.tmp`;try{writeFileSync(temporary,text);renameSync(temporary,file);}catch(error){rmSync(temporary,{force:true});throw error;}};
const sleep=milliseconds=>new Promise(done=>{setTimeout(done,milliseconds);});

/** 🗂️ The store paths of the healer below `<store>/v1/fleet/heal`. */
export function healStorePathsV1(storeRoot){
 const root=join(storeRoot,"v1","fleet","heal");
 return {root,lease:peer=>join(root,"leases",`${peer}.json`),wedged:peer=>join(root,"wedged",`${peer}.json`),audit:healer=>join(root,"audit",`${healer}.jsonl`)};
}

/** 🎫️ Takes the lease of a peer for an action: exclusive create, or replacing an expired lease (or renewing an own one), then reads it back after a settle time and keeps it only when the token is its own (two healers that replace the same expired lease: the last writer wins, the other reads a foreign token and steps back). Resolves to the token or to the holder that keeps it. */
export async function healAcquireLeaseV1(storeRoot,peer,self,action,nowMs=Date.now(),policy=healPolicyV1,settleMs=400){
 const file=healStorePathsV1(storeRoot).lease(peer),token=randomBytes(16).toString("hex"),lease={version:1,holder:self,token,action,untilMs:nowMs+policy.leaseMilliseconds};
 mkdirSync(dirname(file),{recursive:true});
 const current=readJson(file)??null,verdict=healLeaseVerdictV1(current,nowMs,self);
 if(verdict==="held")return {ok:false,holder:current.holder};
 if(current===null&&!existsSync(file)){try{writeFileSync(file,JSON.stringify(lease),{flag:"wx"});}catch{return {ok:false,holder:readJson(file)?.holder??"unknown"};}}
 else writeAtomic(file,JSON.stringify(lease));
 await sleep(settleMs);
 const back=readJson(file);
 return back?.token===token?{ok:true,token}:{ok:false,holder:back?.holder??"unknown"};
}

/** 📒️ Appends one audit row to the named audit file of the store (`<store>/v1/fleet/heal/audit/<name>.jsonl`), apart from the healer's own file so that a burst of rows never pushes the starts that cool-downs read out of its bounded tail. */
export function healAuditFileV1(storeRoot,name,row){
 try{const file=healStorePathsV1(storeRoot).audit(name);mkdirSync(dirname(file),{recursive:true});appendFileSync(file,`${JSON.stringify(row)}\n`);}catch{}
}

/** 🔄️ The receive-only rebaseline of origins that keep re-asserting older content (`offenders` of the restore round: origin and count in the window): at most one per round, never self or an origin out of the roster, only when `rebaseline` is enabled, the origin is out of its cool-down and the hour budget has room; under the lease of the peer, audited as `rebaseline` (`started`, `done` or `failed`) like every other healer action. Resolves to the audit rows. */
export async function healRebaselineOffendersV1(input){
 const policy=input.policy??healPolicyV1,rule=policy.actions.rebaseline,nowMs=input.nowMs??Date.now(),call=input.call??meshCallV1,rows=[];
 if(!rule.enabled)return rows;
 const {history,hourCount}=healHistoryV1(input.directory,nowMs,input.storeRoot);
 if(hourCount>=policy.maximumPerHour)return rows;
 for(const offender of input.offenders){
  const entry=input.roster.find(row=>row.originId===offender.origin),last=history[`${offender.origin}|rebaseline`];
  if(entry===undefined||offender.origin===input.self||(last!==undefined&&nowMs-last<rule.cooldownMilliseconds))continue;
  const audit=(outcome,notice,detail)=>{const row={version:1,atMs:Date.now(),healer:input.self,peer:offender.origin,action:"rebaseline",outcome,notice,...detail===undefined?{}:{detail}};if(input.dryRun!==true)healAuditV1(input.storeRoot,input.directory,row);rows.push(row);input.log?.(row);};
  const reason=healNoticeV1("heal.rebaseline-reasserting",{peer:offender.origin,count:offender.count});
  if(input.dryRun===true){audit("planned",reason,{count:offender.count,dry:true});break;}
  const lease=await healAcquireLeaseV1(input.storeRoot,offender.origin,input.self,"rebaseline",nowMs,policy,input.settleMs);
  if(!lease.ok){audit("held",healNoticeV1("heal.held",{peer:offender.origin,action:"rebaseline",holder:lease.holder}));continue;}
  audit("started",reason,{count:offender.count});
  try{
   const outcome=await call({peer:entry,verb:"rebaseline",args:[],directory:input.directory});
   if(outcome.status!==0||outcome.answer?.ok!==true)throw Error(healCallFailureV1(outcome));
   audit("done",healNoticeV1("heal.done",{peer:offender.origin,action:"rebaseline"}),outcome.answer.result);
  }catch(error){const failed=healNoticeV1("heal.failed",{peer:offender.origin,action:"rebaseline",error:String(error.message??error).slice(0,240)});audit("failed",failed,{reason:{en:failed.en.slice(0,400),de:failed.de.slice(0,400)}});}
  finally{healReleaseLeaseV1(input.storeRoot,offender.origin,lease.token);}
  break;
 }
 return rows;
}

/** 🔓️ Releases a lease only when it still carries the own token. */
export function healReleaseLeaseV1(storeRoot,peer,token){const file=healStorePathsV1(storeRoot).lease(peer);if(readJson(file)?.token===token)rmSync(file,{force:true});}

/** 📒️ Appends one audit row locally and to the healer's own audit file in the store. */
export function healAuditV1(storeRoot,directory,row){
 const line=`${JSON.stringify(row)}\n`;
 for(const file of [join(directory,"heal.jsonl"),healStorePathsV1(storeRoot).audit(row.healer)])try{mkdirSync(dirname(file),{recursive:true});appendFileSync(file,line);}catch{}
}

/** 🕰️ The history of the audits: the last start per peer and action over EVERY healer of the fleet (`<store>/v1/fleet/heal/audit/*.jsonl`, the newest `auditRows` rows of each), so that a peer one healer just acted on is out of its cool-down for all the others; the number of actions the own healer started in the last hour, and the last own refusal per peer and action (a refused action is audited once per cool-down, never started). */
export function healHistoryV1(directory,nowMs=Date.now(),storeRoot=undefined,auditRows=400){
 const read=(file,count)=>{try{return readFileSync(file,"utf8").trimEnd().split("\n").slice(-count).map(line=>{try{return JSON.parse(line);}catch{return undefined;}}).filter(Boolean);}catch{return [];}};
 const history={},refused={};let hourCount=0;
 if(storeRoot!==undefined){
  let files=[];try{const audits=dirname(healStorePathsV1(storeRoot).audit("x"));files=readdirSync(audits).filter(name=>name.endsWith(".jsonl")).map(name=>join(audits,name));}catch{}
  for(const file of files)for(const row of read(file,auditRows))if(row.outcome==="started"&&Number.isFinite(row.atMs)&&(history[`${row.peer}|${row.action}`]===undefined||row.atMs>history[`${row.peer}|${row.action}`]))history[`${row.peer}|${row.action}`]=row.atMs;
 }
 for(const row of read(join(directory,"heal.jsonl"),2000)){if(row.outcome==="started"){if(history[`${row.peer}|${row.action}`]===undefined||row.atMs>history[`${row.peer}|${row.action}`])history[`${row.peer}|${row.action}`]=row.atMs;if(nowMs-row.atMs<3_600_000)hourCount++;}else if(row.outcome==="refused")refused[`${row.peer}|${row.action}`]=row.atMs;}
 return {history,hourCount,refused};
}

/** 🧬️ What kind of code a daemon digest names, read from the sealed snapshot of that digest in the store: `native` for a snapshot that carries only native binaries (`bin/repo-<target>`), `script` for one that carries the replica script, `unknown` for any other digest (a worktree that runs its own code). A native worker is never compared with the pin of script snapshots: the digest of a binary can never equal it, so the comparison would always report a difference. */
export function healDigestKindV1(storeRoot,digest){
 if(typeof digest!=="string"||!/^[0-9a-f]{64}$/u.test(digest))return "unknown";
 const sealed=readJson(join(storeRoot,"v1","bootstrap","code",digest,"sealed.json"));
 if(!Array.isArray(sealed?.files))return "unknown";
 if(sealed.files.some(file=>/\/🔁️replica\/📜️script\.ts$/u.test(file.path)))return "script";
 return sealed.files.length>0&&sealed.files.every(file=>/^bin\/repo-/u.test(file.path))?"native":"unknown";
}

/** 📌️ The pinned code snapshot a peer adopts: the first pin of `bootstrap/event-pins.json` that is a complete daemon snapshot (carries the replica script, i.e. no bridge), else the newest such snapshot of the store; only a snapshot that landed in the store at least `pinStableMilliseconds` ago counts (the later of its seal time and the time its directory last changed: a snapshot sealed from an old capture is as new as the moment it was published), so a store that publishes a new snapshot every few minutes does not move the target of every worker mid-way through its first pass (`nowMs` of the round). */
export function healPinnedV1(storeRoot,nowMs=Date.now(),stableMs=healPolicyV1.pinStableMilliseconds){
 const code=join(storeRoot,"v1","bootstrap","code"),landed=(digest,sealed)=>{let mtime=0;try{mtime=statSync(join(code,digest)).mtimeMs;}catch{}return Math.max(Number(sealed.createdMs)||0,mtime);},complete=digest=>{const sealed=readJson(join(code,digest,"sealed.json"));return sealed!==undefined&&sealed.digest===digest&&nowMs-landed(digest,sealed)>=stableMs&&sealed.files.some(file=>file.path===`${sealed.moduleRoot}/🔁️replica/📜️script.ts`)?sealed:undefined;};
 for(const digest of Object.values(readJson(join(storeRoot,"v1","bootstrap","event-pins.json"))?.pins??{}))if(typeof digest==="string"&&complete(digest)!==undefined)return digest;
 let best;try{for(const digest of readdirSync(code)){if(!/^[0-9a-f]{64}$/u.test(digest))continue;const sealed=complete(digest);if(sealed!==undefined&&(best===undefined||sealed.createdMs>best.createdMs))best=sealed;}}catch{}
 return best?.digest??null;
}

/** 🥾️ The boot program version of a snapshot: the `bootVersionV1` constant of its sealed `🥾️entry/🟨️.mjs`, or `null` when the snapshot has no boot program or none that names its version. */
export function healPinnedBootVersionV1(storeRoot,digest){
 if(digest===null)return null;
 const root=join(storeRoot,"v1","bootstrap","code",digest),sealed=readJson(join(root,"sealed.json")),file=sealed?.files?.find(row=>/\/🥾️entry\/🟨️\.mjs$/u.test(row.path));
 if(file===undefined)return null;
 try{const match=readFileSync(join(root,"files",file.path),"utf8").match(/^export const bootVersionV1=(\d+);/mu);return match===null?null:Number(match[1]);}catch{return null;}
}

/** 📣️ Sends wake-on-LAN magic packets (six 0xff and sixteen times the MAC) to the broadcast address on port 9; an address that is not `usable` (`meshMacVerdictV1`: the macOS placeholder, locally administered, multicast, zero, malformed) is never sent and answers `false`. */
export function healWakeV1(macs){
 return Promise.all(macs.map(mac=>new Promise(done=>{
  if(meshMacVerdictV1(mac)!=="usable"){done(false);return;}
  const bytes=Buffer.from(mac.split(":").map(part=>Number.parseInt(part,16))),packet=Buffer.concat([Buffer.alloc(6,0xff),...Array.from({length:16},()=>bytes)]),socket=createSocket("udp4");
  socket.once("error",()=>{socket.close();done(false);});
  socket.bind(()=>{socket.setBroadcast(true);socket.send(packet,9,"255.255.255.255",error=>{socket.close();done(error===null||error===undefined);});});
 })));
}

/** 🧾️ The origins the fleet enrolled: every origin folder of the store whose attestation or address row is younger than `rosterStaleDays`, with the age of its attestation (`null` without one) and the age of its hybrid clock (`null` without one). The enrollment is the store itself, never a list in code. */
export function healEnrolledV1(storeRoot,nowMs=Date.now(),mesh=meshPolicyV1){
 const root=join(storeRoot,"v1","origins"),rows=[];
 let names=[];try{names=readdirSync(root);}catch{}
 for(const name of names.sort()){
  if(!/^[a-z0-9][a-z0-9-]{0,39}$/u.test(name))continue;
  const attest=readJson(join(root,name,"attest.json")),addresses=readJson(join(root,name,"addresses.json")),attestMs=Number.isInteger(attest?.wallMs)?attest.wallMs:null,seenMs=Math.max(attestMs??0,Number.isInteger(addresses?.observedAtMs)?addresses.observedAtMs:0),clock=Number.parseInt(String(attest?.hlc??"").split("-")[0],10);
  if(seenMs>0&&nowMs-seenMs<=mesh.rosterStaleDays*86_400_000)rows.push({originId:name,shapeRefused:healShapeRefusedV1(readJson(join(root,name,"supervisor-restart.json")),readJson(join(root,name,"supervisor-outcome.json"))),digest:typeof attest?.daemonDigest==="string"?attest.daemonDigest:null,attestAgeMs:attestMs===null?null:Math.max(0,nowMs-attestMs),clockAgeMs:Number.isFinite(clock)?Math.max(0,nowMs-clock):null,activity:healActivityV1(readJson(join(root,name,"activity.json")),name,nowMs)});
 }
 return rows;
}

/** 🕳️ The enrolled origins the mesh cannot reach: without a usable roster entry (`no-roster-entry`) or with one whose own sidecar stopped refreshing it for `entryStaleMilliseconds` (`stale-entry`; a live sidecar refreshes at least every `entryRefreshMilliseconds` of the mesh policy). A pure function. */
export function healUnmeshedV1(enrolled,roster,nowMs,policy=healPolicyV1){
 const entries=new Map(roster.map(entry=>[entry.originId,entry])),limit=policy.actions["direct-restart"].entryStaleMilliseconds,rows=[];
 for(const row of enrolled){
  const entry=entries.get(row.originId);
  if(entry===undefined)rows.push({...row,reason:"no-roster-entry"});
  else if(nowMs-entry.wallMs>=limit)rows.push({...row,reason:"stale-entry"});
 }
 return rows;
}

/** 🧱️ Whether the boot stage of a peer refused the last order because of its shape: the outcome is `refused` with reason `shape` for the sequence of the order, and the order carried a `mode`. A boot stage older than the modes takes only the closed order without `mode`, so the next order to it falls back from `adopt-store` to a plain restart (a `rebaseline` stays, because its staleness forbids a plain restart). A pure function. */
export function healShapeRefusedV1(order,outcome){
 return order!==undefined&&outcome!==undefined&&typeof order?.mode==="string"&&outcome?.state==="refused"&&outcome?.reason==="shape"&&outcome?.sequence===order?.sequence;
}

/** 🧾️ The text of a failed provisioning round for the notice the sidecar logs and publishes (`sidecars.json` tail, `mesh.json`): the message and the first frame of the stack that names a file (path below the module and line), at most 300 characters, so a peer reading the store sees where the round broke instead of guessing. A pure function. */
export function healCallFailureV1(outcome){
 const text=outcome.answer?.notice?.en||outcome.error;
 return text?String(text):`exit ${outcome.status}${outcome.answer===undefined?" without an answer (timeout or connection lost) and without stderr":`, answer without text ${JSON.stringify(outcome.answer).slice(0,160)}`}`;
}

/** 🧯️ The failure text of an error with the first frame of its stack. */
export function healFailureTextV1(error){
 const message=String(error?.message??error),frame=String(error?.stack??"").split("\n").map(line=>line.trim()).find(line=>/\.m?[jt]s:\d+/u.test(line));
 return `${message}${frame===undefined?"":` @ ${frame.replace(/^at\s+/u,"").replace(/(\(|^)[^()]*?(🔁️replica\/)/u,"$1$2")}`}`.slice(0,300);
}

/** 🧭️ The mode of a directed restart for a peer out of progress for `ageMs` (null: never attested): `rebaseline` when it is unknown or at least `rebaselineAfterMilliseconds`, the staleness horizon past which its local tree is not trusted to publish on the shared mesh (a stale tree republished as edits reverts the work of everyone since), else `restart`. A pure function; the boot stage and the replica read the order through `DirectiveV1` of `../../🛟️supervisor`. */
export function healDirectModeV1(ageMs,policy=healPolicyV1,behind=false){
 if(behind&&ageMs!==null&&ageMs>=policy.actions["direct-restart"].adoptStoreAfterMilliseconds)return "adopt-store";
 return ageMs===null||ageMs>=policy.actions["direct-restart"].rebaselineAfterMilliseconds?"rebaseline":"restart";
}

/** 🩺️ The restarts through the store for the unmeshed origins assigned to `self` (the freshest attestation first, none of the `busy` peers the mesh plan already acts on): only those without progress (an attestation older than `attestStaleMilliseconds` or none, or a hybrid clock older than `hlcStaleMilliseconds`), allowed, out of their cool-down and within `budget`. A pure function. */
export function healDirectPlanV1(input,policy=healPolicyV1){
 const rule=policy.actions["direct-restart"],plan=[];let budget=input.budget;
 for(const row of input.unmeshed.slice().sort((left,right)=>(left.attestAgeMs??Infinity)-(right.attestAgeMs??Infinity))){
  if(budget<=0)break;
  if(row.originId===input.self||(input.busy??[]).includes(row.originId)||!healAssigneesV1(row.originId,input.healers,policy.assignees).includes(input.self))continue;
  const stuck=!healProgressingV1(row.activity,rule.attestStaleMilliseconds)&&(row.attestAgeMs===null||row.attestAgeMs>=rule.attestStaleMilliseconds||row.clockAgeMs!==null&&row.clockAgeMs>=rule.hlcStaleMilliseconds),last=input.history[`${row.originId}|direct-restart`];
  if(!rule.enabled||!stuck||last!==undefined&&input.nowMs-last<rule.cooldownMilliseconds)continue;
  const age=row.clockAgeMs===null?row.attestAgeMs:row.attestAgeMs===null?row.clockAgeMs:Math.max(row.attestAgeMs,row.clockAgeMs);
  const mode=healDirectModeV1(age,policy,row.shapeRefused!==true&&input.pinned!=null&&row.digest!=null&&row.digest!==input.pinned);
  plan.push({peer:row.originId,action:"direct-restart",args:[],mode,reason:{key:mode==="adopt-store"?"heal.direct-adopt-store":mode==="rebaseline"?"heal.direct-rebaseline":"heal.direct-restart",params:{peer:row.originId,why:row.reason,minutes:age===null?"unknown":String(Math.floor(age/60000))}}});budget--;
 }
 return plan;
}

/** 📜️ Writes the directed restart order of the boot stage, with `mode` `rebaseline` for a receive-only restart (`supervisor-restart.json` of the origin folder, `DirectiveV1` of `../../🛟️supervisor`): the sequence is the epoch second, at least one above the one there, so the order runs once. Resolves to the sequence. */
export function healDirectV1(storeRoot,peer,by,nowMs,reason,policy=healPolicyV1,mode="restart"){
 const file=join(storeRoot,"v1","origins",peer,"supervisor-restart.json"),previous=readJson(file),sequence=Math.max(Math.floor(nowMs/1000),Number.isInteger(previous?.sequence)?previous.sequence+1:0);
 writeAtomic(file,JSON.stringify({version:1,originId:peer,by,sequence,wallMs:nowMs,reason:reason.slice(0,500),drainMs:policy.actions["direct-restart"].drainMilliseconds,...mode==="rebaseline"||mode==="adopt-store"?{mode}:{}}));
 return sequence;
}

/** 🔁️ One healer round of this machine: reads roster, attestations and pins, probes the assigned peers over the mesh, plans, and runs each planned action under the peer's lease with an audit row before and after; a peer whose start hangs (`healStartHangV1`) gets no directed restart either, its roster entry goes stale because no daemon runs its sidecar, and only the loop rule acts on it. Resolves to the audited rows. */
export async function healRoundV1(input){
 const nowMs=input.nowMs??Date.now(),policy=input.policy??healPolicyV1,call=input.call??meshCallV1,directory=input.directory??meshDirectoryV1(),rows=[];
 const roster=meshUsableRosterV1(input.roster,input.revocations,nowMs,undefined,input.originKeys),healers=roster.filter(entry=>{const state=readJson(meshStorePathsV1(input.storeRoot).state(entry.originId));return state!==undefined&&nowMs-state.wallMs<=600_000;}).map(entry=>entry.originId);
 if(!healers.includes(input.self))healers.push(input.self);
 const origin=name=>join(input.storeRoot,"v1","origins",name),targets=[];
 for(const entry of roster){
  if(entry.originId===input.self||!healAssigneesV1(entry.originId,healers,policy.assignees).includes(input.self))continue;
  const attest=readJson(join(origin(entry.originId),"attest.json")),newer=readJson(join(origin(entry.originId),"newer-code.json"));
  const probe=await call({peer:entry,verb:"status",args:[],directory,timeoutSeconds:policy.probeTimeoutSeconds});
  targets.push({origin:entry.originId,attest:attest===undefined?null:{ageMs:Math.max(0,nowMs-attest.wallMs),digest:attest.daemonDigest??"",kind:healDigestKindV1(input.storeRoot,attest.daemonDigest),stalledMs:healStalledV1(readJson(join(origin(entry.originId),"activity.json")),entry.originId)},activity:healActivityV1(readJson(join(origin(entry.originId),"activity.json")),entry.originId,nowMs),retired:readJson(join(origin(entry.originId),"retired.json"))?.retired===true,newerCode:newer===undefined?null:{state:String(newer.state),ageMs:Math.max(0,nowMs-(newer.atMs??newer.wallMs??0))},reachable:probe.status===0&&probe.answer?.ok===true,status:probe.status===0&&probe.answer?.ok===true?probe.answer.result:null,macs:entry.macs,entry,error:probe.error});
 }
 for(const target of targets){
  const file=healStorePathsV1(input.storeRoot).wedged(target.origin),age=target.status===null?null:healWedgedV1(target.status,policy.actions["restart-wedged"]);
  if(input.dryRun===true)continue;
  if(age===null)rmSync(file,{force:true});
  else writeAtomic(file,JSON.stringify({version:1,peer:target.origin,healer:input.self,atMs:nowMs,healthAgeMs:age,replicaPid:target.status.replicaPid}));
 }
 const {history,hourCount,refused}=healHistoryV1(directory,nowMs,input.storeRoot),pinned=input.pinned!==undefined?input.pinned:healPinnedV1(input.storeRoot,nowMs),pinnedBootVersion=input.pinnedBootVersion!==undefined?input.pinnedBootVersion:healPinnedBootVersionV1(input.storeRoot,pinned);
 const audit=(peer,action,outcome,notice,detail)=>{const row={version:1,atMs:Date.now(),healer:input.self,peer,action,outcome,notice,...detail===undefined?{}:{detail}};if(input.dryRun!==true)healAuditV1(input.storeRoot,directory,row);rows.push(row);input.log?.(row);};
 const unmeshed=healUnmeshedV1(healEnrolledV1(input.storeRoot,nowMs,meshPolicyV1).filter(row=>row.originId!==input.self),roster,nowMs,policy);
 const planned=healPlanV1({nowMs,pinned,pinnedBootVersion,hourCount,history,targets},policy);
 planned.push(...healDirectPlanV1({unmeshed,pinned,healers,self:input.self,history,nowMs,budget:policy.maximumPerHour-hourCount-planned.length,busy:[...planned.map(step=>step.peer),...targets.filter(target=>healStartHangV1(target.status,policy)!==null).map(target=>target.origin)]},policy));
 const loopInput={nowMs,targets:targets.map(target=>({origin:target.origin,retired:target.retired,reachable:target.reachable,error:target.error,status:target.status,evidence:healLoopEvidenceV1(input.storeRoot,target.origin,nowMs,target.status?.wallMs??null),memory:healLoopReadV1(input.storeRoot,target.origin)})),unmeshed:unmeshed.filter(row=>!targets.some(target=>target.origin===row.originId)&&healAssigneesV1(row.originId,healers,policy.assignees).includes(input.self)).map(row=>({originId:row.originId,evidence:healLoopEvidenceV1(input.storeRoot,row.originId,nowMs),memory:healLoopReadV1(input.storeRoot,row.originId)}))};
 if(input.dryRun!==true)for(const {peer,verdict} of healLoopRowsV1(loopInput)){const before=loopInput.targets.find(row=>row.origin===peer)?.memory??null;if(verdict.state==="ok"&&before!==null)healLoopWriteV1(input.storeRoot,peer,null);else if(verdict.state==="sync-held"&&(before===null||before.state!=="sync-held"||nowMs-before.atMs>=healLoopPolicyV1.heldRefreshMilliseconds))healLoopWriteV1(input.storeRoot,peer,healLoopMemoryV1(before,{peer,healer:input.self,state:"sync-held",nowMs,event:"held"}));}
 planned.push(...healLoopPlanV1({...loopInput,busy:planned.map(step=>step.peer),budget:policy.maximumPerHour-hourCount-planned.length}));
 const memories=new Map([...loopInput.targets,...loopInput.unmeshed.map(row=>({origin:row.originId,memory:row.memory}))].map(row=>[row.origin??row.originId,row.memory]));
 const reasonOf=step=>step.notice??healNoticeV1(step.reason.key,step.reason.params);
 const remember=(peer,state,event,detail={})=>{const record=healLoopMemoryV1(memories.get(peer)??null,{peer,healer:input.self,state,nowMs:Date.now(),event,...detail});memories.set(peer,record);healLoopWriteV1(input.storeRoot,peer,record);};
 for(const step of planned){
  const target=targets.find(row=>row.origin===step.peer);
  if(step.action==="wake"&&!step.args.some(mac=>meshMacVerdictV1(mac)==="usable")){
   const last=refused[`${step.peer}|wake`];
   if(last===undefined||nowMs-last>=policy.actions.wake.cooldownMilliseconds)audit(step.peer,"wake","refused",healNoticeV1(`heal.wake-${meshMacVerdictV1(step.args[0])}`,{peer:step.peer,mac:step.args[0]}),{macs:step.args});
   continue;
  }
  if(input.dryRun===true){audit(step.peer,step.action,"planned",reasonOf(step),{args:step.args,dry:true});continue;}
  if(step.action==="operator"){remember(step.peer,step.state,"report");audit(step.peer,"operator","refused",reasonOf(step),{state:step.state,operatorOnly:true});continue;}
  const lease=await healAcquireLeaseV1(input.storeRoot,step.peer,input.self,step.action,nowMs,policy,input.settleMs);
  if(!lease.ok){audit(step.peer,step.action,"held",healNoticeV1("heal.held",{peer:step.peer,action:step.action,holder:lease.holder}));continue;}
  audit(step.peer,step.action,"started",reasonOf(step),{args:step.args,...step.state===undefined?{}:{state:step.state}});
  if(step.state!==undefined)remember(step.peer,step.state,"attempt");
  try{
   let detail;
   if(step.action==="wake"){detail=await healWakeV1(step.args);if(!detail.some(Boolean))throw Error("no wake-on-LAN packet could be sent");}
   else if(step.action==="escalate")throw Error(healNoticeV1(step.reason.key,step.reason.params).en);
   else if(step.action==="direct-restart")detail={sequence:healDirectV1(input.storeRoot,step.peer,`heal-${input.self}`.slice(0,64),Date.now(),healNoticeV1(step.reason.key,step.reason.params).en,policy,step.mode)};
   else{
    const verb={"resume-agents":"resume","reap-zombies":"reap","end-orphans":"end-orphans","restart-replica":"restart-replica","restart-ready":"restart-ready","sync-on":"sync-on","restart-wedged":"restart-replica",rebaseline:"rebaseline","adopt-code":"adopt","collect-disk":"collect"}[step.action];
    const stream=step.action==="adopt-code"?meshAdoptStdinV1(input.storeRoot,step.args[0]):undefined;
    const outcome=await call({peer:target.entry,verb,args:step.action==="resume-agents"||step.action==="adopt-code"?step.args:[],directory,stdin:stream,...step.action==="restart-ready"?{timeoutSeconds:healLoopPolicyV1.restartReadyTimeoutSeconds}:{}});
    if(outcome.status!==0||outcome.answer?.ok!==true)throw Error(healCallFailureV1(outcome));
    detail=outcome.answer.result;
    const restart=step.action==="restart-ready"?healLoopRestartOutcomeV1(detail):undefined;
    if(restart?.event==="roles-off"){remember(step.peer,"roles-off","roles-off",{switch:restart.switch});audit(step.peer,"operator","refused",healLoopNoticeV1("roles-off",{peer:step.peer,switch:restart.switch,minutes:Math.floor((detail.recordAgeMs??0)/60000),hold:Math.floor(healLoopPolicyV1.rolesOffHoldMilliseconds/60000)}),{state:"roles-off",operatorOnly:true,restart:detail});}
    if(step.action==="collect-disk"&&detail?.reached===false)throw Object.assign(Error(healCollectBlockedV1(detail)),{collect:detail});
   }
   audit(step.peer,step.action,"done",healNoticeV1("heal.done",{peer:step.peer,action:step.action}),detail);
  }catch(error){const failed=healNoticeV1("heal.failed",{peer:step.peer,action:step.action,error:String(error.message??error).slice(0,240)});audit(step.peer,step.action,"failed",failed,{reason:{en:failed.en.slice(0,400),de:failed.de.slice(0,400)},...step.action==="collect-disk"&&error.collect!==undefined?{collect:healCollectSummaryV1(error.collect)}:{}});}
  finally{healReleaseLeaseV1(input.storeRoot,step.peer,lease.token);}
 }
 return {rows,unmeshed,targets:targets.map(({entry,...row})=>row)};
}

const say=line=>{process.stdout.write(`${new Date().toISOString()} ${line}\n`);};
const text=notice=>`${notice.en} / ${notice.de}`;

/** 🧷️ The sidecar of mesh and healer, as the replica daemon starts it (`SEMIO_FLEET_*` environment): resumes the stopped processes of the machine itself every `paused.intervalMilliseconds` ({@link meshPausedHealV1}, no coordinator needed), keeps its launcher record fresh and leaves when the daemon's lease runs out (adoption protocol of `../🟦️.ts`), provisions the mesh every `provisionMilliseconds`, publishes `origins/<origin>/mesh.json`, and runs a healer round every `roundMilliseconds` plus jitter. */
export async function healSidecarV1(environment=process.env){
 const storeRoot=environment.SEMIO_FLEET_STORE_ROOT,self=environment.SEMIO_FLEET_ORIGIN,worktree=environment.SEMIO_FLEET_ROOT;
 if(!storeRoot||!self){say("mesh sidecar needs SEMIO_FLEET_STORE_ROOT and SEMIO_FLEET_ORIGIN / Netz-Sidecar braucht SEMIO_FLEET_STORE_ROOT und SEMIO_FLEET_ORIGIN");return 2;}
 const protocol=await import("../🟦️.ts"),identity=await import("../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts"),validator=await import("../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts");
 const compiled=new Map(),validate=(definition,value)=>{let check=compiled.get(definition);if(check===undefined){check=validator.compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},meshSchemaV1);compiled.set(definition,check);}const errors=check.validate(value);validate.lastError=errors.length===0?undefined:JSON.stringify(errors[0]);return errors.length===0;};
 const record=environment.SEMIO_FLEET_SIDECAR_RECORD,base=environment.SEMIO_FLEET_SIDECAR_LEASE,startedMs=Date.now(),entry=fileURLToPath(import.meta.url),entrySha256=protocol.sidecarEntryHashV1(entry)??"0".repeat(64),name=environment.SEMIO_FLEET_SIDECAR??"fleet-mesh";
 let stopping=false;const abort=new AbortController(),stop=()=>{stopping=true;abort.abort();};
 for(const signal of ["SIGTERM","SIGINT"])process.once(signal,stop);
 if(record){
  const lease=base?protocol.sidecarLeaseOfV1(base,process.pid):undefined,expire=Number(environment.SEMIO_FLEET_SIDECAR_LEASE_MS)||protocol.sidecarProtocolV1.leaseMilliseconds;
  setInterval(()=>{try{const other=protocol.readSidecarRecordV1(record);if(other!==undefined&&other.pid!==process.pid&&other.startedMs>startedMs&&protocol.sidecarRecordLivesV1(other)){stop();return;}protocol.writeSidecarRecordV1(record,{version:1,name,...identity.ownProcessIdentityV1(),startedMs,wallMs:Date.now(),entrySha256});}catch{}if(lease!==undefined&&protocol.sidecarLeaseExpiredV1(lease,Date.now(),expire,startedMs))stop();},2000).unref();
 }
 try{const state=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts");const resolved=await state.machineStateResolveV1(worktree??"");if(resolved.notice!==undefined)say(resolved.notice);}catch{}
 const directory=meshDirectoryV1(environment),peers={},pausedState={};
 const selfHeal=setInterval(()=>{
  try{for(const event of meshPausedHealV1(directory,pausedState).events){say(`${event.outcome} ${text(event.notice)}`);healAuditV1(storeRoot,directory,{version:1,atMs:event.atMs,healer:self,peer:self,action:"self-resume",outcome:event.outcome==="resumed"?"done":"failed",notice:event.notice,detail:{pid:event.pid,comm:event.comm,pressure:event.pressure}});}}catch{}
 },meshPolicyV1.paused.intervalMilliseconds);
 selfHeal.unref?.();
 abort.signal.addEventListener("abort",()=>clearInterval(selfHeal),{once:true});
 let probes=readJson(meshStorePathsV1(storeRoot).state(self))?.probes??{};
 let provisioned,notice=null,unmeshed=[],nextRound=Date.now()+healPolicyV1.roundMilliseconds/4,nextHeld=Date.now()+60_000,nextHeads=Date.now()+90_000,nextDisk=Date.now()+120_000;
 while(!stopping){
  try{
   provisioned=meshProvisionV1({storeRoot,originId:self,worktree,validate});
   for(const row of provisioned.notices){notice=row;say(text(row));}
  }catch(error){notice=meshNoticeV1("mesh.service-failed",{service:meshPolicyV1.service[meshPlatformV1()],error:healFailureTextV1(error)});say(text(notice));}
  if(provisioned!==undefined&&Date.now()>=nextRound){
   nextRound=Date.now()+healPolicyV1.roundMilliseconds+Math.floor(Math.random()*healPolicyV1.jitterMilliseconds);
   try{const round=await healRoundV1({storeRoot,self,directory,roster:provisioned.roster,revocations:provisioned.revocations,originKeys:provisioned.originKeys,log:row=>{say(`${row.outcome} ${text(row.notice)}`);}});for(const fault of healFaultsV1(storeRoot))say(`boot-fault ${text(fault.notice)}`);unmeshed=round.unmeshed.map(row=>({originId:row.originId,reason:row.reason,attestAgeMs:row.attestAgeMs}));for(const target of round.targets)peers[target.origin]={reachable:target.reachable,atMs:Date.now(),...target.reachable||target.error===undefined?{}:{error:String(target.error).slice(0,300)}};}catch(error){say(`healer round failed / Heilrunde fehlgeschlagen: ${error.message??error}`);}
  }
  if(provisioned!==undefined&&!stopping&&Date.now()>=nextHeld&&heldReleasePolicyV1.origins.includes(self)){
   nextHeld=Date.now()+heldReleasePolicyV1.intervalMilliseconds;
   let refused=[];
   try{const result=await heldReleaseRoundV1({worktree,storeRoot,self,directory,call:meshCallV1,roster:meshUsableRosterV1(provisioned.roster,provisioned.revocations,Date.now(),undefined,provisioned.originKeys),signal:abort.signal,audit:row=>healAuditFileV1(storeRoot,`${self}-held`,row),log:row=>{if(row.error!==undefined)say(`held-release ${row.error}`);}});if(!result.idle){refused=result.refused;if(result.read>0||result.released>0||result.deferred>0)say(text(heldReleaseNoticeV1("heal.release-held-round",result)));}}catch(error){say(`held release failed / Freigabe gehaltener Änderungen fehlgeschlagen: ${error.message??error}`);}
   try{const result=await heldRestoreRoundV1({worktree,storeRoot,self,refused,signal:abort.signal,audit:row=>healAuditFileV1(storeRoot,`${self}-held`,row),log:row=>{if(row.error!==undefined)say(`held restore ${row.error}`);}});if(!result.idle&&(result.read>0||result.released>0||result.deferred>0))say(text(heldReleaseNoticeV1("heal.restore-reasserted-round",result)));
    if(!result.idle&&(result.requested>0||result.deferred>0))say(text(heldReleaseNoticeV1("heal.reassert-authority-round",result)));
    if(!result.idle&&result.offenders.length>0)await healRebaselineOffendersV1({storeRoot,self,directory,offenders:result.offenders,roster:meshUsableRosterV1(provisioned.roster,provisioned.revocations,Date.now(),undefined,provisioned.originKeys),log:row=>{say(`${row.outcome} ${text(row.notice)}`);}});}catch(error){say(`held restore failed / Wiederherstellung fehlgeschlagen: ${error.message??error}`);}
  }
  if(provisioned!==undefined&&!stopping&&Date.now()>=nextHeads&&HEADS_POLICY_V1.authorityOrigins.includes(self)){
   nextHeads=Date.now()+HEADS_POLICY_V1.healIntervalMilliseconds;
   try{const result=await headsHealRoundV1({worktree,storeRoot,self,audit:row=>healAuditFileV1(storeRoot,`${self}-held`,row),log:row=>{if(row.outcome==="requested")say(`${row.outcome} ${text(row.notice)}`);}});if(!result.idle&&result.findings>0)say(text(headsNoticeV1("heads.round",result)));}catch(error){say(`head check failed / Kopfprüfung fehlgeschlagen: ${error.message??error}`);}
  }
  if(provisioned!==undefined&&!stopping&&Date.now()>=nextDisk&&diskSweepPolicyV1.origins.includes(self)){
   nextDisk=Date.now()+diskSweepPolicyV1.intervalMilliseconds;
   try{const result=await diskSweepRoundV1({worktree,storeRoot,self,directory,call:meshCallV1,roster:meshUsableRosterV1(provisioned.roster,provisioned.revocations,Date.now(),undefined,provisioned.originKeys),signal:abort.signal,audit:row=>healAuditFileV1(storeRoot,`${self}-held`,row),log:row=>{if(row.error!==undefined)say(`disk sweep ${row.error}`);}});if(!result.idle&&(result.differing>0||result.failed>0))say(text(diskSweepNoticeV1("disk-sweep.round",result)));}catch(error){say(`disk sweep failed / Plattenprüfung fehlgeschlagen: ${error.message??error}`);}
  }
  if(provisioned!==undefined&&!stopping)try{probes=await meshProbeRoundV1({self,roster:meshUsableRosterV1(provisioned.roster,provisioned.revocations,Date.now(),undefined,provisioned.originKeys),probes,nowMs:Date.now(),directory,signal:AbortSignal.any([abort.signal,AbortSignal.timeout(healPolicyV1.probeRoundMaximumMilliseconds)])});}catch{}
  if(provisioned!==undefined)try{const state={version:1,originId:self,wallMs:Date.now(),service:provisioned.service,accepted:provisioned.accepted,known:provisioned.known,sshd:meshServeReportV1(directory),peers,probes,unmeshed,notice,diagnosis:provisioned.diagnosis.slice(0,8)};if(validate("MeshState",state))writeAtomic(meshStorePathsV1(storeRoot).state(self),`${JSON.stringify(state)}\n`);}catch{}
  for(let waited=0;waited<meshPolicyV1.provisionMilliseconds&&!stopping;waited+=1000)await sleep(1000);
 }
 return 0;
}

/** 🩹️ One round of the held release on this machine, by hand: a dry run unless `dryRun` is false (`🟨️.mjs held-release [dry|apply]`); prints the result as JSON and resolves to the exit code. */
export async function healHeldReleaseOnceV1(dryRun=true,environment=process.env){
 const directory=meshDirectoryV1(environment),origin=readJson(join(directory,"origin.json"));
 if(origin===undefined){process.stderr.write("no origin.json in the mesh directory / keine origin.json im Netzverzeichnis\n");return 2;}
 const store=meshReadStoreV1(origin.storeRoot),worktree=environment.SEMIO_FLEET_ROOT??origin.worktree;
 const result=await heldReleaseRoundV1({worktree,storeRoot:origin.storeRoot,self:origin.originId,directory,call:meshCallV1,roster:meshUsableRosterV1(store.roster,store.revocations,Date.now(),undefined,store.originKeys),dryRun,audit:row=>healAuditFileV1(origin.storeRoot,`${origin.originId}-held`,row)});
 const restored=await heldRestoreRoundV1({worktree,storeRoot:origin.storeRoot,self:origin.originId,refused:result.idle?[]:result.refused,dryRun,audit:row=>healAuditFileV1(origin.storeRoot,`${origin.originId}-held`,row)});
 const offenders=restored.idle?[]:await healRebaselineOffendersV1({storeRoot:origin.storeRoot,self:origin.originId,directory,offenders:restored.offenders,roster:meshUsableRosterV1(store.roster,store.revocations,Date.now(),undefined,store.originKeys),dryRun});
 process.stdout.write(`${JSON.stringify({release:{...result,rows:undefined,planned:result.planned?.slice(0,50)},restore:{...restored,rows:undefined,planned:restored.planned?.slice(0,50)},rebaseline:offenders.map(row=>row.notice.en)})}\n`);
 return 0;
}

const entryFile=process.argv[1];
if(entryFile!==undefined&&(()=>{try{return fileURLToPath(import.meta.url)===entryFile;}catch{return false;}})()){
 const [command]=process.argv.slice(2);
 process.exitCode=command==="sidecar"?await healSidecarV1():command==="held-release"?await healHeldReleaseOnceV1(process.argv[3]==="apply"?false:true):2;
 if(command!=="sidecar"&&command!=="held-release")process.stderr.write("usage: 🟨️.mjs sidecar | held-release [dry|apply]\n");
}

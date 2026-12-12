/** 🚑️ The fleet healer: every machine watches the peers assigned to it, probes them over the mesh (`../🕸️mesh`) and repairs what the policy allows (paused agents, zombies, a stuck or old-code replica, a full disk, a sleeping machine), one action per peer and round, each under a lease in the store, bounded and audited. Also the sidecar entry of mesh and healer (`sidecar`). Rust twin of the pure rules: `🦀️.rs`; oracle: `🧪️tests/🐍️oracle/🐍️.py`.
 * @see ./🧬️schema/🔣️.json
 * @see ../🕸️mesh/🟨️.mjs
 */
import {createHash,randomBytes} from "node:crypto";
import {createSocket} from "node:dgram";
import {appendFileSync,existsSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {meshAdoptStreamV1,meshCallV1,meshDirectoryV1,meshNoticeV1,meshPolicyV1,meshProvisionV1,meshSchemaV1,meshServeReportV1,meshStorePathsV1,meshUsableRosterV1} from "../🕸️mesh/🟨️.mjs";

import healSchemaDocument from "./🧬️schema/🔣️.json" with {type:"json"};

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

const agentLike=(comm,names)=>names.includes(comm);

/** 🩺️ The plan of one round: for every assigned peer the first applicable action (resume paused agents, reap zombies, restart a silent replica, adopt the pinned code, collect a full disk; wake an unreachable silent peer) that is allowed and out of its cool-down, at most `maximumPerHour - hourCount` actions. A pure function shared with the Rust twin through the fixture. */
export function healPlanV1(input,policy=healPolicyV1,mesh=meshPolicyV1){
 const plan=[];let budget=policy.maximumPerHour-input.hourCount;
 for(const target of input.targets){
  if(budget<=0)break;
  const rule=policy.actions,candidates=[],attestAge=target.attest===null?null:target.attest.ageMs,minutes=attestAge===null?"unknown":String(Math.floor(attestAge/60000));
  if(!target.reachable){if(target.macs.length>0&&(attestAge===null||attestAge>=rule.wake.attestStaleMilliseconds))candidates.push({action:"wake",args:target.macs,reason:{key:"heal.wake",params:{peer:target.origin,minutes}}});}
  else if(target.status!==null){
   const status=target.status,paused=status.stopped.filter(row=>row.stoppedForMs>=mesh.resumeAfterSeconds*1000&&agentLike(row.comm,mesh.agentNames));
   if(paused.length>0)candidates.push({action:"resume-agents",args:paused.map(row=>String(row.pid)),reason:{key:"heal.resume-agents",params:{peer:target.origin,count:String(paused.length),seconds:String(mesh.resumeAfterSeconds),names:[...new Set(paused.map(row=>row.comm))].join(",")}}});
   const parents=status.zombies.reduce((counts,row)=>({...counts,[row.ppid]:(counts[row.ppid]??0)+1}),{}),crowded=Object.values(parents).filter(count=>count>=rule["reap-zombies"].minimum);
   if(crowded.length>0)candidates.push({action:"reap-zombies",args:[],reason:{key:"heal.reap-zombies",params:{peer:target.origin,count:String(status.zombies.length)}}});
   if(attestAge===null||attestAge>=rule["restart-replica"].attestStaleMilliseconds)candidates.push({action:"restart-replica",args:[],reason:{key:"heal.restart-replica",params:{peer:target.origin,minutes}}});
   if(input.pinned!==null&&target.attest!==null&&target.attest.digest!==input.pinned&&(target.attest.digest===""||target.newerCode!==null&&["exhausted","recovering","failed"].includes(target.newerCode.state)&&target.newerCode.ageMs>=rule["adopt-code"].stuckMilliseconds))candidates.push({action:"adopt-code",args:[input.pinned],reason:{key:"heal.adopt-code",params:{peer:target.origin,running:target.attest.digest===""?"none":target.attest.digest.slice(0,12),pinned:input.pinned.slice(0,12)}}});
   if(status.diskFreeBytes!==null&&status.diskFreeBytes<rule["collect-disk"].floorBytes)candidates.push({action:"collect-disk",args:[],reason:{key:"heal.collect-disk",params:{peer:target.origin,free:String(Math.floor(status.diskFreeBytes/1073741824)),floor:String(Math.floor(rule["collect-disk"].floorBytes/1073741824))}}});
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
 return {root,lease:peer=>join(root,"leases",`${peer}.json`),audit:healer=>join(root,"audit",`${healer}.jsonl`)};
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

/** 🔓️ Releases a lease only when it still carries the own token. */
export function healReleaseLeaseV1(storeRoot,peer,token){const file=healStorePathsV1(storeRoot).lease(peer);if(readJson(file)?.token===token)rmSync(file,{force:true});}

/** 📒️ Appends one audit row locally and to the healer's own audit file in the store. */
export function healAuditV1(storeRoot,directory,row){
 const line=`${JSON.stringify(row)}\n`;
 for(const file of [join(directory,"heal.jsonl"),healStorePathsV1(storeRoot).audit(row.healer)])try{mkdirSync(dirname(file),{recursive:true});appendFileSync(file,line);}catch{}
}

/** 🕰️ The history of the own audit: the last start per peer and action, and the number of actions started in the last hour. */
export function healHistoryV1(directory,nowMs=Date.now()){
 let rows=[];try{rows=readFileSync(join(directory,"heal.jsonl"),"utf8").trimEnd().split("\n").slice(-2000).map(line=>{try{return JSON.parse(line);}catch{return undefined;}}).filter(Boolean);}catch{}
 const history={};let hourCount=0;
 for(const row of rows)if(row.outcome==="started"){history[`${row.peer}|${row.action}`]=row.atMs;if(nowMs-row.atMs<3_600_000)hourCount++;}
 return {history,hourCount};
}

/** 📌️ The pinned code snapshot a peer adopts: the first pin of `bootstrap/event-pins.json` that is a complete daemon snapshot (carries the replica script, i.e. no bridge), else the newest such snapshot of the store. */
export function healPinnedV1(storeRoot){
 const code=join(storeRoot,"v1","bootstrap","code"),complete=digest=>{const sealed=readJson(join(code,digest,"sealed.json"));return sealed!==undefined&&sealed.digest===digest&&sealed.files.some(file=>file.path===`${sealed.moduleRoot}/🔁️replica/📜️script.ts`)?sealed:undefined;};
 for(const digest of Object.values(readJson(join(storeRoot,"v1","bootstrap","event-pins.json"))?.pins??{}))if(typeof digest==="string"&&complete(digest)!==undefined)return digest;
 let best;try{for(const digest of readdirSync(code)){if(!/^[0-9a-f]{64}$/u.test(digest))continue;const sealed=complete(digest);if(sealed!==undefined&&(best===undefined||sealed.createdMs>best.createdMs))best=sealed;}}catch{}
 return best?.digest??null;
}

/** 📣️ Sends wake-on-LAN magic packets (six 0xff and sixteen times the MAC) to the broadcast address on port 9. */
export function healWakeV1(macs){
 return Promise.all(macs.map(mac=>new Promise(done=>{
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
  if(seenMs>0&&nowMs-seenMs<=mesh.rosterStaleDays*86_400_000)rows.push({originId:name,attestAgeMs:attestMs===null?null:Math.max(0,nowMs-attestMs),clockAgeMs:Number.isFinite(clock)?Math.max(0,nowMs-clock):null});
 }
 return rows;
}

/** 🕳️ The enrolled origins the mesh cannot reach: without a usable roster entry (`no-roster-entry`) or with one whose own sidecar stopped refreshing it for `entryStaleMilliseconds` (`stale-entry`; a live sidecar refreshes at least every ten provisioning rounds). A pure function. */
export function healUnmeshedV1(enrolled,roster,nowMs,policy=healPolicyV1){
 const entries=new Map(roster.map(entry=>[entry.originId,entry])),limit=policy.actions["direct-restart"].entryStaleMilliseconds,rows=[];
 for(const row of enrolled){
  const entry=entries.get(row.originId);
  if(entry===undefined)rows.push({...row,reason:"no-roster-entry"});
  else if(nowMs-entry.wallMs>=limit)rows.push({...row,reason:"stale-entry"});
 }
 return rows;
}

/** 🩺️ The restarts through the store for the unmeshed origins assigned to `self` (the freshest attestation first, none of the `busy` peers the mesh plan already acts on): only those without progress (an attestation older than `attestStaleMilliseconds` or none, or a hybrid clock older than `hlcStaleMilliseconds`), allowed, out of their cool-down and within `budget`. A pure function. */
export function healDirectPlanV1(input,policy=healPolicyV1){
 const rule=policy.actions["direct-restart"],plan=[];let budget=input.budget;
 for(const row of input.unmeshed.slice().sort((left,right)=>(left.attestAgeMs??Infinity)-(right.attestAgeMs??Infinity))){
  if(budget<=0)break;
  if(row.originId===input.self||(input.busy??[]).includes(row.originId)||!healAssigneesV1(row.originId,input.healers,policy.assignees).includes(input.self))continue;
  const stuck=row.attestAgeMs===null||row.attestAgeMs>=rule.attestStaleMilliseconds||row.clockAgeMs!==null&&row.clockAgeMs>=rule.hlcStaleMilliseconds,last=input.history[`${row.originId}|direct-restart`];
  if(!rule.enabled||!stuck||last!==undefined&&input.nowMs-last<rule.cooldownMilliseconds)continue;
  const age=row.clockAgeMs===null?row.attestAgeMs:row.attestAgeMs===null?row.clockAgeMs:Math.max(row.attestAgeMs,row.clockAgeMs);
  plan.push({peer:row.originId,action:"direct-restart",args:[],reason:{key:"heal.direct-restart",params:{peer:row.originId,why:row.reason,minutes:age===null?"unknown":String(Math.floor(age/60000))}}});budget--;
 }
 return plan;
}

/** 📜️ Writes the directed restart order of the boot stage (`supervisor-restart.json` of the origin folder, `DirectiveV1` of `../../🛟️supervisor`): the sequence is the epoch second, at least one above the one there, so the order runs once. Resolves to the sequence. */
export function healDirectV1(storeRoot,peer,by,nowMs,reason,policy=healPolicyV1){
 const file=join(storeRoot,"v1","origins",peer,"supervisor-restart.json"),previous=readJson(file),sequence=Math.max(Math.floor(nowMs/1000),Number.isInteger(previous?.sequence)?previous.sequence+1:0);
 writeAtomic(file,JSON.stringify({version:1,originId:peer,by,sequence,wallMs:nowMs,reason:reason.slice(0,500),drainMs:policy.actions["direct-restart"].drainMilliseconds}));
 return sequence;
}

/** 🔁️ One healer round of this machine: reads roster, attestations and pins, probes the assigned peers over the mesh, plans, and runs each planned action under the peer's lease with an audit row before and after. Resolves to the audited rows. */
export async function healRoundV1(input){
 const nowMs=input.nowMs??Date.now(),policy=input.policy??healPolicyV1,call=input.call??meshCallV1,directory=input.directory??meshDirectoryV1(),rows=[];
 const roster=meshUsableRosterV1(input.roster,input.revocations,nowMs),healers=roster.filter(entry=>{const state=readJson(meshStorePathsV1(input.storeRoot).state(entry.originId));return state!==undefined&&nowMs-state.wallMs<=600_000;}).map(entry=>entry.originId);
 if(!healers.includes(input.self))healers.push(input.self);
 const origin=name=>join(input.storeRoot,"v1","origins",name),targets=[];
 for(const entry of roster){
  if(entry.originId===input.self||!healAssigneesV1(entry.originId,healers,policy.assignees).includes(input.self))continue;
  const attest=readJson(join(origin(entry.originId),"attest.json")),newer=readJson(join(origin(entry.originId),"newer-code.json"));
  const probe=await call({peer:entry,verb:"status",args:[],directory,timeoutSeconds:policy.probeTimeoutSeconds});
  targets.push({origin:entry.originId,attest:attest===undefined?null:{ageMs:Math.max(0,nowMs-attest.wallMs),digest:attest.daemonDigest??""},newerCode:newer===undefined?null:{state:String(newer.state),ageMs:Math.max(0,nowMs-(newer.atMs??newer.wallMs??0))},reachable:probe.status===0&&probe.answer?.ok===true,status:probe.status===0&&probe.answer?.ok===true?probe.answer.result:null,macs:entry.macs,entry,error:probe.error});
 }
 const {history,hourCount}=healHistoryV1(directory,nowMs),pinned=input.pinned!==undefined?input.pinned:healPinnedV1(input.storeRoot);
 const audit=(peer,action,outcome,notice,detail)=>{const row={version:1,atMs:Date.now(),healer:input.self,peer,action,outcome,notice,...detail===undefined?{}:{detail}};healAuditV1(input.storeRoot,directory,row);rows.push(row);input.log?.(row);};
 const unmeshed=healUnmeshedV1(healEnrolledV1(input.storeRoot,nowMs,meshPolicyV1).filter(row=>row.originId!==input.self),roster,nowMs,policy);
 const planned=healPlanV1({nowMs,pinned,hourCount,history,targets},policy);
 planned.push(...healDirectPlanV1({unmeshed,healers,self:input.self,history,nowMs,budget:policy.maximumPerHour-hourCount-planned.length,busy:planned.map(step=>step.peer)},policy));
 for(const step of planned){
  const target=targets.find(row=>row.origin===step.peer);
  const lease=await healAcquireLeaseV1(input.storeRoot,step.peer,input.self,step.action,nowMs,policy,input.settleMs);
  if(!lease.ok){audit(step.peer,step.action,"held",healNoticeV1("heal.held",{peer:step.peer,action:step.action,holder:lease.holder}));continue;}
  audit(step.peer,step.action,"started",healNoticeV1(step.reason.key,step.reason.params),{args:step.args});
  try{
   let detail;
   if(step.action==="wake")detail=await healWakeV1(step.args);
   else if(step.action==="direct-restart")detail={sequence:healDirectV1(input.storeRoot,step.peer,`heal-${input.self}`.slice(0,64),Date.now(),healNoticeV1(step.reason.key,step.reason.params).en,policy)};
   else{
    const verb={"resume-agents":"resume","reap-zombies":"reap","restart-replica":"restart-replica","adopt-code":"adopt","collect-disk":"collect"}[step.action];
    const stream=step.action==="adopt-code"?stdin=>{(async()=>{for(const chunk of meshAdoptStreamV1(join(input.storeRoot,"v1","bootstrap","code",step.args[0]))){if(!stdin.write(chunk))await new Promise(done=>{stdin.once("drain",done);});}stdin.end();})().catch(()=>{stdin.destroy();});}:undefined;
    const outcome=await call({peer:target.entry,verb,args:step.action==="resume-agents"||step.action==="adopt-code"?step.args:[],directory,stdin:stream});
    if(outcome.status!==0||outcome.answer?.ok!==true)throw Error(outcome.answer?.notice?.en??outcome.error??`exit ${outcome.status}`);
    detail=outcome.answer.result;
   }
   audit(step.peer,step.action,"done",healNoticeV1("heal.done",{peer:step.peer,action:step.action}),detail);
  }catch(error){audit(step.peer,step.action,"failed",healNoticeV1("heal.failed",{peer:step.peer,action:step.action,error:String(error.message??error).slice(0,240)}));}
  finally{healReleaseLeaseV1(input.storeRoot,step.peer,lease.token);}
 }
 return {rows,unmeshed,targets:targets.map(({entry,...row})=>row)};
}

const say=line=>{process.stdout.write(`${new Date().toISOString()} ${line}\n`);};
const text=notice=>`${notice.en} / ${notice.de}`;

/** 🧷️ The sidecar of mesh and healer, as the replica daemon starts it (`SEMIO_FLEET_*` environment): keeps its launcher record fresh and leaves when the daemon's lease runs out (adoption protocol of `../🟦️.ts`), provisions the mesh every `provisionMilliseconds`, publishes `origins/<origin>/mesh.json`, and runs a healer round every `roundMilliseconds` plus jitter. */
export async function healSidecarV1(environment=process.env){
 const storeRoot=environment.SEMIO_FLEET_STORE_ROOT,self=environment.SEMIO_FLEET_ORIGIN,worktree=environment.SEMIO_FLEET_ROOT;
 if(!storeRoot||!self){say("mesh sidecar needs SEMIO_FLEET_STORE_ROOT and SEMIO_FLEET_ORIGIN / Netz-Sidecar braucht SEMIO_FLEET_STORE_ROOT und SEMIO_FLEET_ORIGIN");return 2;}
 const protocol=await import("../🟦️.ts"),identity=await import("../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts"),validator=await import("../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts");
 const compiled=new Map(),validate=(definition,value)=>{let check=compiled.get(definition);if(check===undefined){check=validator.compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},meshSchemaV1);compiled.set(definition,check);}return check.validate(value).length===0;};
 const record=environment.SEMIO_FLEET_SIDECAR_RECORD,base=environment.SEMIO_FLEET_SIDECAR_LEASE,startedMs=Date.now(),entry=fileURLToPath(import.meta.url),entrySha256=protocol.sidecarEntryHashV1(entry)??"0".repeat(64),name=environment.SEMIO_FLEET_SIDECAR??"fleet-mesh";
 let stopping=false;
 for(const signal of ["SIGTERM","SIGINT"])process.once(signal,()=>{stopping=true;});
 if(record){
  const lease=base?protocol.sidecarLeaseOfV1(base,process.pid):undefined,expire=Number(environment.SEMIO_FLEET_SIDECAR_LEASE_MS)||protocol.sidecarProtocolV1.leaseMilliseconds;
  setInterval(()=>{try{const other=protocol.readSidecarRecordV1(record);if(other!==undefined&&other.pid!==process.pid&&other.startedMs>startedMs&&protocol.sidecarRecordLivesV1(other)){stopping=true;return;}protocol.writeSidecarRecordV1(record,{version:1,name,...identity.ownProcessIdentityV1(),startedMs,wallMs:Date.now(),entrySha256});}catch{}if(lease!==undefined&&protocol.sidecarLeaseExpiredV1(lease,Date.now(),expire,startedMs))stopping=true;},2000).unref();
 }
 const directory=meshDirectoryV1(environment),peers={};
 let provisioned,notice=null,unmeshed=[],nextRound=Date.now()+healPolicyV1.roundMilliseconds/4;
 while(!stopping){
  try{
   provisioned=meshProvisionV1({storeRoot,originId:self,worktree,validate});
   for(const row of provisioned.notices){notice=row;say(text(row));}
  }catch(error){notice=meshNoticeV1("mesh.service-failed",{service:meshPolicyV1.service.macos,error:String(error.message??error).slice(0,200)});say(text(notice));}
  if(provisioned!==undefined&&Date.now()>=nextRound){
   nextRound=Date.now()+healPolicyV1.roundMilliseconds+Math.floor(Math.random()*healPolicyV1.jitterMilliseconds);
   try{const round=await healRoundV1({storeRoot,self,directory,roster:provisioned.roster,revocations:provisioned.revocations,log:row=>{say(`${row.outcome} ${text(row.notice)}`);}});unmeshed=round.unmeshed.map(row=>({originId:row.originId,reason:row.reason,attestAgeMs:row.attestAgeMs}));for(const target of round.targets)peers[target.origin]={reachable:target.reachable,atMs:Date.now(),...target.reachable||target.error===undefined?{}:{error:String(target.error).slice(0,300)}};}catch(error){say(`healer round failed / Heilrunde fehlgeschlagen: ${error.message??error}`);}
  }
  if(provisioned!==undefined)try{const state={version:1,originId:self,wallMs:Date.now(),service:provisioned.service,accepted:provisioned.accepted,known:provisioned.known,sshd:meshServeReportV1(directory),peers,unmeshed,notice};if(validate("MeshState",state))writeAtomic(meshStorePathsV1(storeRoot).state(self),`${JSON.stringify(state)}\n`);}catch{}
  for(let waited=0;waited<meshPolicyV1.provisionMilliseconds&&!stopping;waited+=1000)await sleep(1000);
 }
 return 0;
}

const entryFile=process.argv[1];
if(entryFile!==undefined&&(()=>{try{return fileURLToPath(import.meta.url)===entryFile;}catch{return false;}})()){
 const [command]=process.argv.slice(2);
 process.exitCode=command==="sidecar"?await healSidecarV1():2;
 if(command!=="sidecar")process.stderr.write("usage: 🟨️.mjs sidecar\n");
}

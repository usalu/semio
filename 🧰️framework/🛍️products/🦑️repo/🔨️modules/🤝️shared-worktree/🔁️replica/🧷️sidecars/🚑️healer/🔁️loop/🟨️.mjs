/** 🔁️ The loop rule of the fleet healer: judges one peer for a dead readiness loop, an exhausted or stuck replica and a silent machine, answers one typed state and one action (`restart-ready`, `restart-replica` or the operator-only report) and keeps the attempts in a memory record of the store, so every restart is bounded and published and a state a restart cannot fix is reported once and never retried in a loop. Plain `.mjs` like the healer; the pure rules are shared with the Python oracle through the language-agnostic fixture.
 * @see ./🧬️schema/🔣️.json
 * @see ../🟨️.mjs `healRoundV1`, the round that plays the steps
 * @see ../../🕸️mesh/🟨️.mjs `meshRestartReadyV1`, the gate verb behind `restart-ready` */
import {existsSync,mkdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {randomBytes} from "node:crypto";
import loopSchemaDocument from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧬️ The loop schema. */
export const healLoopSchemaV1=loopSchemaDocument;

/** 📐️ The loop policy (`Policy` of the schema). */
export const healLoopPolicyV1=Object.freeze(healLoopSchemaV1.definitions.Policy.const);

const readyFamily=new Set(["loop-stopped","roles-off","restart-ineffective"]);
const replicaFamily=new Set(["replica-exhausted","replica-stuck-starting","recovery-failed"]);
const syncFamily=new Set(["sync-paused","sync-ineffective"]);
const startFamily=new Set(["start-hung","start-hang-limit"]);
const familyOf=state=>readyFamily.has(state)?"ready":replicaFamily.has(state)?"replica":syncFamily.has(state)?"sync":startFamily.has(state)?"start":null;
const counting=(family,firstAttemptMs,nowMs,policy)=>firstAttemptMs!==null&&(family==="start"||nowMs-firstAttemptMs<policy.attemptWindowMilliseconds);
const minutes=milliseconds=>Math.floor(Math.max(0,milliseconds)/60000);
const readJson=file=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};

/** 🗣️ A typed loop notice of the state `state`, both languages filled in (`key` is `heal.loop-<state>`). */
export function healLoopNoticeV1(state,params={}){
 const key=`heal.loop-${state}`,row=healLoopSchemaV1.definitions.Messages.const[key],strings=Object.fromEntries(Object.entries(params).map(([name,value])=>[name,String(value)]));
 const fill=text=>text.replace(/\{([a-z]+)\}/gu,(whole,name)=>strings[name]??whole);
 return {key,params:strings,en:fill(row.en),de:fill(row.de)};
}

/** 🕳️ The silent state of a peer the mesh did not answer: `silent-unmeshed` without a usable entry, `silent-gate-down` when the host refused the connection (it runs, its gate does not), `silent-host-off` when nothing answered at all, else `silent-unknown`. A pure function. */
export function healLoopSilentStateV1(unmeshed,failure){
 if(unmeshed===true)return "silent-unmeshed";
 const text=String(failure??"");
 if(/connection refused|econnrefused/iu.test(text))return "silent-gate-down";
 if(/timed? ?out|no route|unreachable|host is down|network is down|could not resolve|name or service|no answer/iu.test(text))return "silent-host-off";
 return "silent-unknown";
}

/** 🧮️ The first sort of the state of a peer before the attempts are counted: `silent-*` when the mesh does not answer, `consent-pending` or `start-hung` when its service shim reports a start hang, `replica-exhausted` or `replica-stuck-starting` by the boot state of its status, `sync-paused` when the replica runs with a synchronisation pause declared `temporary` for the bound (its tree is frozen and `execute-only` children stay down), `sync-held` for any other pause (declared `deliberate` or unmarked: never switched on, no other state is judged), `loop-stopped` when the replica runs for the bound, the attestation is fresh and `ready.json` is as old as the bound (or missing), else `ok`; a retired peer is `ok`. A pure function. */
function classify(input,policy){
 if(input.retired===true)return {state:"ok",params:{}};
 if(input.reachable!==true){
  if(input.lastHeardMs!==null&&input.lastHeardMs!==undefined&&input.lastHeardMs<policy.silentAfterMilliseconds)return {state:"ok",params:{}};
  const state=healLoopSilentStateV1(input.unmeshed,input.failure),heard=input.lastHeardMs===null||input.lastHeardMs===undefined?"never":String(minutes(input.lastHeardMs));
  return {state,params:{heard,reason:String(input.failure??"").replace(/\s+/gu," ").slice(0,policy.reasonCharacters)}};
 }
 const boot=input.status?.boot?.state,phase=boot?.phase,reason=String(boot?.reason??"").replace(/\s+/gu," ").slice(0,policy.reasonCharacters);
 if(phase==="consent-pending")return {state:"consent-pending",params:{minutes:minutes(boot.startedAgeMs??0)}};
 if(phase==="start-hung")return {state:"start-hung",params:{minutes:minutes(boot.startedAgeMs??0),reason}};
 if(phase==="exhausted")return {state:"replica-exhausted",params:{minutes:minutes(boot.ageMs??0),reason}};
 if(phase==="starting"&&Number.isFinite(boot.ageMs)&&boot.ageMs>=policy.stuckStartingMilliseconds)return {state:"replica-stuck-starting",params:{minutes:minutes(boot.ageMs),reason}};
 const paused=input.status?.boot?.facts?.sync;
 if(phase==="running"&&paused?.enabled===false){
  if(paused.intent!=="temporary")return {state:"sync-held",params:{intent:paused.intent==="deliberate"?"deliberate":"unmarked"}};
  if(Number.isFinite(paused.ageMs)&&paused.ageMs>=policy.syncPausedMilliseconds)return {state:"sync-paused",params:{minutes:minutes(paused.ageMs)}};
 }
 const replicaAge=Number.isFinite(boot?.startedAgeMs)?boot.startedAgeMs:0,recordAge=input.readyAgeMs===null||input.readyAgeMs===undefined?replicaAge:input.readyAgeMs;
 if(phase==="running"&&input.status.replicaPid!==null&&input.status.replicaPid!==undefined&&replicaAge>=policy.recordExpireMilliseconds&&recordAge>=policy.recordExpireMilliseconds&&input.beatAgeMs!==null&&input.beatAgeMs!==undefined&&input.beatAgeMs<policy.beatFreshMilliseconds)return {state:"loop-stopped",params:{minutes:minutes(recordAge)}};
 return {state:"ok",params:{}};
}

/** 🩺️ The verdict on one peer: `{state, action, report, attempts, params}`. `input` is `{nowMs, retired, reachable, unmeshed, failure, status, readyAgeMs, beatAgeMs, lastHeardMs, memory}` (`status` the answer of the mesh `status`; `readyAgeMs` the age of `ready.json` by the clock of the machine, `null` without one; `beatAgeMs` the age of its attestation; `lastHeardMs` the age of the last sign of life in the store; `memory` the record of `Memory`, `null` for none). A restartable state becomes an operator state once `maximumAttempts` attempts of its family were made within `attemptWindowMilliseconds` (`restart-ineffective`, `recovery-failed`), and `loop-stopped` stays `roles-off` for `rolesOffHoldMilliseconds` after the new agent of a restart recorded its readiness role switched off ({@link healLoopRestartOutcomeV1}); `consent-pending` is never restarted and reported once while it lasts, `start-hung` is restarted at most `maximumStartHangs` times (no window forgets them) and then becomes `start-hang-limit`, reported once while it lasts; between two attempts the action is `wait` for `cooldownMilliseconds`. `report` says an operator state is due to be written: it is new or last reported `operatorHoldMilliseconds` ago. A pure function shared with the Python oracle through the fixture.
 * @see ./🧬️schema/🔣️.json */
export function healLoopVerdictV1(input,policy=healLoopPolicyV1){
 const now=input.nowMs,memory=input.memory??null,sort=classify(input,policy);
 const reportDue=state=>memory===null||memory.state!==state||memory.reportedMs===null||now-memory.reportedMs>=policy.operatorHoldMilliseconds;
 const operator=(state,attempts,params)=>({state,action:"operator",report:reportDue(state),attempts,params});
 if(sort.state==="ok")return {state:"ok",action:"none",report:false,attempts:0,params:{}};
 if(sort.state.startsWith("silent-"))return operator(sort.state,0,sort.params);
 if(sort.state==="sync-held")return {state:"sync-held",action:"none",report:false,attempts:0,params:sort.params};
 const once=state=>memory===null||memory.state!==state;
 if(sort.state==="consent-pending")return {state:"consent-pending",action:"operator",report:once("consent-pending"),attempts:0,params:sort.params};
 const family=familyOf(sort.state),sameFamily=memory!==null&&familyOf(memory.state)===family&&counting(family,memory.firstAttemptMs,now,policy);
 const attempts=sameFamily?memory.attempts:0;
 if(sort.state==="loop-stopped"&&memory!==null&&memory.state==="roles-off"&&now-memory.atMs<policy.rolesOffHoldMilliseconds)return {...operator("roles-off",attempts,{switch:memory.switch??"",minutes:sort.params.minutes,hold:minutes(policy.rolesOffHoldMilliseconds)}),report:memory.reportedMs===null||now-memory.reportedMs>=policy.rolesOffHoldMilliseconds};
 const hold=minutes(policy.operatorHoldMilliseconds);
 if(family==="start"&&attempts>=policy.maximumStartHangs)return {state:"start-hang-limit",action:"operator",report:once("start-hang-limit"),attempts,params:{...sort.params,attempts}};
 if(family!=="start"&&attempts>=policy.maximumAttempts)return operator(family==="ready"?"restart-ineffective":family==="sync"?"sync-ineffective":"recovery-failed",attempts,{...sort.params,attempts,hold});
 if(sameFamily&&memory.lastAttemptMs!==null&&now-memory.lastAttemptMs<policy.cooldownMilliseconds)return {state:sort.state,action:"wait",report:false,attempts,params:{...sort.params,attempts}};
 return {state:sort.state,action:family==="ready"?"restart-ready":family==="sync"?"sync-on":"restart-replica",report:false,attempts:attempts+1,params:{...sort.params,attempts:attempts+1}};
}

/** 🚦️ What the answer `detail` of the gate verb `restart-ready` is for the memory: `{event: "roles-off", switch}` when the gate restarted the agent and the role-state record of the new agent says its readiness role is off by a `Switch` of the schema, else `{event: "attempt", switch: null}` (a started, failed or undecided role: the attempt counted before the call stands, and a role that stays down ends as `restart-ineffective`). A pure function shared with the Rust twin and the Python oracle through the fixture.
 * @see ./🧬️schema/🔣️.json `RestartCase` @see ../../🕸️mesh/🟨️.mjs `meshRestartReadyV1` */
export function healLoopRestartOutcomeV1(detail){
 return detail!==null&&typeof detail==="object"&&detail.restarted===true&&detail.readyState==="off"&&healLoopSchemaV1.definitions.Switch.enum.includes(detail.switch)?{event:"roles-off",switch:detail.switch}:{event:"attempt",switch:null};
}

/** 🧾️ The memory record after one event of a step: `attempt` (a restart was ordered: counts it and starts the window when the last one is out of it), `roles-off` (the new agent of a restart recorded its readiness role switched off by `input.switch`, which the record keeps: the state holds for the long hold) or `report` (an operator state was written). A pure function; `previous` is the record read before, `null` for none. */
export function healLoopMemoryV1(previous,input){
 const {peer,healer,state,nowMs,event}=input,keep=previous!==null&&previous!==undefined&&previous.state===state,sameFamily=previous!=null&&familyOf(previous.state)===familyOf(state)&&counting(familyOf(state),previous.firstAttemptMs,nowMs,healLoopPolicyV1);
 const attempts=sameFamily?previous.attempts:0;
 return {version:1,peer,state,atMs:nowMs,sinceMs:keep?previous.sinceMs:nowMs,attempts:event==="attempt"?attempts+1:attempts,firstAttemptMs:event==="attempt"?(sameFamily?previous.firstAttemptMs:nowMs):sameFamily?previous.firstAttemptMs:null,lastAttemptMs:event==="attempt"?nowMs:sameFamily?previous.lastAttemptMs:null,reportedMs:event==="report"||event==="roles-off"?nowMs:keep?previous.reportedMs:null,healer,...event==="roles-off"?{switch:input.switch}:keep&&previous.switch!==undefined?{switch:previous.switch}:{}};
}

/** 🗂️ The memory file of a peer below the store. */
export const healLoopFileV1=(storeRoot,peer)=>join(storeRoot,"v1","fleet","heal","loop",`${peer}.json`);

/** 📖️ Reads the memory record of a peer; `null` when there is none or it is not a record of this peer. */
export function healLoopReadV1(storeRoot,peer){
 const value=readJson(healLoopFileV1(storeRoot,peer));
 return value!==undefined&&value.version===1&&value.peer===peer&&typeof value.state==="string"&&Number.isInteger(value.atMs)&&Number.isInteger(value.attempts)?value:null;
}

/** ✍️ Replaces the memory record of a peer (temporary file and rename), or removes it with `null`. */
export function healLoopWriteV1(storeRoot,peer,record){
 const file=healLoopFileV1(storeRoot,peer);
 if(record===null){rmSync(file,{force:true});return;}
 mkdirSync(dirname(file),{recursive:true});
 const temporary=`${file}.${process.pid}.${randomBytes(4).toString("hex")}.tmp`;
 try{writeFileSync(temporary,JSON.stringify(record));renameSync(temporary,file);}catch(error){rmSync(temporary,{force:true});throw error;}
}

/** 🔭️ The evidence of the store for one peer at `nowMs`: `readyAgeMs` (age of `ready.json` by the clock of the machine itself, from the `wallMs` of its status when it answered, else by the clock of the healer; `null` without a record), `beatAgeMs` (age of its attestation) and `lastHeardMs` (the youngest sign of life among attestation, activity, readiness record and the files `pool.json` and `head.json`; `null` when there is none). */
export function healLoopEvidenceV1(storeRoot,origin,nowMs,statusWallMs=null){
 const folder=join(storeRoot,"v1","origins",origin),ready=readJson(join(folder,"ready.json")),attest=readJson(join(folder,"attest.json")),activity=readJson(join(folder,"activity.json"));
 const times=[];
 for(const value of [attest?.wallMs,activity?.wallMs,ready?.updatedMs])if(Number.isInteger(value))times.push(value);
 for(const name of ["pool.json","head.json"]){const file=join(folder,name);if(existsSync(file)){try{times.push(statSync(file).mtimeMs);}catch{}}}
 const clock=statusWallMs===null?nowMs:statusWallMs;
 return {readyAgeMs:Number.isInteger(ready?.updatedMs)?Math.max(0,clock-ready.updatedMs):null,beatAgeMs:Number.isInteger(attest?.wallMs)?Math.max(0,nowMs-attest.wallMs):null,lastHeardMs:times.length===0?null:Math.max(0,nowMs-Math.max(...times))};
}

/** 🗺️ The verdicts of the loop rule for one round, one row `{peer, verdict}` per peer in the order of `targets` (rows `{origin, retired, reachable, error, status, evidence, memory}`) and then `unmeshed` (rows `{originId, evidence, memory}`). */
export function healLoopRowsV1(input,policy=healLoopPolicyV1){
 return [...input.targets.map(target=>({peer:target.origin,verdict:healLoopVerdictV1({nowMs:input.nowMs,retired:target.retired,reachable:target.reachable,unmeshed:false,failure:target.error,status:target.status,readyAgeMs:target.evidence.readyAgeMs,beatAgeMs:target.evidence.beatAgeMs,lastHeardMs:target.evidence.lastHeardMs,memory:target.memory},policy)})),...input.unmeshed.map(row=>({peer:row.originId,verdict:healLoopVerdictV1({nowMs:input.nowMs,retired:false,reachable:false,unmeshed:true,failure:null,status:null,readyAgeMs:row.evidence.readyAgeMs,beatAgeMs:row.evidence.beatAgeMs,lastHeardMs:row.evidence.lastHeardMs,memory:row.memory},policy)}))];
}

/** 🗺️ The steps of the loop rule for one round: one step for every peer whose verdict is a restart or a due operator report (`wait`, `none` and a report that is not due give none), skipping the peers in `busy` for restarts (one action per peer and round) and at most `budget` restarts; operator reports cost no budget. Each step is `{peer, action, state, notice, args}` with the typed notice of the state (both languages). A pure function over `healLoopRowsV1`. */
export function healLoopPlanV1(input,policy=healLoopPolicyV1){
 const steps=[],busy=new Set(input.busy??[]);let budget=input.budget;
 for(const {peer,verdict} of healLoopRowsV1(input,policy)){
  if(verdict.action==="none"||verdict.action==="wait"||verdict.action==="operator"&&!verdict.report)continue;
  if(verdict.action!=="operator"){if(busy.has(peer)||budget<=0)continue;budget--;busy.add(peer);}
  steps.push({peer,action:verdict.action,state:verdict.state,notice:healLoopNoticeV1(verdict.state,{peer,...verdict.params}),args:[]});
 }
 return steps;
}

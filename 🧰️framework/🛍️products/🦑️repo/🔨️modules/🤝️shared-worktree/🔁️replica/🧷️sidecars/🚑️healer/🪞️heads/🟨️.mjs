/** 🪞️ The coordinator side repair of a divergence of heads: a receiver that read a chain of puts together kept an older link while the publisher and the coordinator hold the final one (`nx@23.2.0.patch`, 2026-12-18, 36 hours). Every round the coordinator compares the heads records of the fleet store with its own (`headsFindingsV1`), resolves both heads of every finding to their contents in the journals and, only while its own file still holds exactly the content of the fleet head, the worker's content is an older put of the same path and the publisher of the fleet head attests it, asks its own daemon for the existing authority republish (`reassert-authority`: its content as a put on the worker's stale content, which every receiver applies). Bounded per round and per path and day, cool-down between attempts, every decision in the heal audit, every finding it does not repair left to the blocker report. Plain `.mjs` so the healer sidecar runs it without a type step.
 * @see ../../../../🎣️tiers/🪞️heads/🧬️schema/🔣️.json
 * @see ../🩹️held-release/↩️restore/🟨️.mjs
 * @see ../../../🏛️authority/🟨️.mjs
 */
import {createHash,randomBytes} from "node:crypto";
import {lstatSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {pendingAuthorityRequestsV1,writeAuthorityBatchV1} from "../../../🏛️authority/🟨️.mjs";
import {HEADS_POLICY_V1,headsFindingsV1,headsHealVerdictV1,headsNoticeV1,headsReadAllV1,headsRelationV1,headsResolveV1} from "../../../../🎣️tiers/🪞️heads/🟨️.mjs";

const policy=HEADS_POLICY_V1,readJson=file=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};

/** 📚️ The history of the given paths in the journals of every origin: `Map<path, {hlc,origin,sha256,operation}[]>` of every event that names one of them. */
export function headsHistoryV1(storeRoot,paths){
 const want=new Set(paths),history=new Map(),pattern=/"path":"((?:[^"\\]|\\.)*)"/u,root=join(storeRoot,"v1","origins");
 if(want.size===0)return history;
 let origins=[];try{origins=readdirSync(root);}catch{return history;}
 for(const origin of origins){
  let names;try{names=readdirSync(join(root,origin,"segments")).filter(name=>name.endsWith(".jsonl"));}catch{continue;}
  for(const name of names){
   let text;try{text=readFileSync(join(root,origin,"segments",name),"utf8");}catch{continue;}
   for(const line of text.split("\n")){
    const match=pattern.exec(line);
    if(match===null)continue;
    let path;try{path=JSON.parse(`"${match[1]}"`);}catch{continue;}
    if(!want.has(path))continue;
    let row;try{row=JSON.parse(line);}catch{continue;}
    if(typeof row?.hlc==="string")history.set(path,[...history.get(path)??[],{hlc:row.hlc,origin,sha256:row.sha256,operation:row.operation}]);
   }
  }
 }
 return history;
}

/** 🔎️ Whether the publisher of the fleet head attests it: the coordinator itself, or a publisher whose own fresh record lists the path at the same or a newer hlc, or whose full sample no longer reaches back to the head (the head is older than its floor, only the journal holds it). A publisher without a fresh record, or one that lists an older head, does not attest. */
export function headsAttestedV1(publisher,self,record,path,hlc){
 if(publisher===self)return "ok";
 if(record===undefined)return "missing";
 const row=record.sample.find(item=>item.path===path);
 if(row!==undefined)return row.hlc>=hlc?"ok":"missing";
 return record.floor!==""&&hlc<=record.floor?"ok":"missing";
}

/** 🧾️ The attempts of a path and stale content inside the window: how many and when the last was, from the state of the round. */
export function headsAttemptsV1(state,key,nowMs){
 const times=(state?.attempts?.[key]??[]).filter(ms=>Number.isSafeInteger(ms)&&nowMs-ms<policy.windowMilliseconds);
 return {attempts:times.length,lastMs:times.length===0?null:Math.max(...times),times};
}

const currentOf=file=>{try{const stat=lstatSync(file);return stat.isFile()&&stat.size<=33554432?createHash("sha256").update(readFileSync(file)).digest("hex"):"other";}catch(error){return error?.code==="ENOENT"?null:"other";}};

/** 🪞️ One round. `input`: `worktree`, `storeRoot`, `self`, `audit(row)`, `nowMs`, `dryRun`, `records` (instead of the store), `history(storeRoot,paths)`, `resolve(storeRoot,heads)`, `current(file)`, `log`. Resolves to `{idle:true}` on a machine that is no coordinator, else `{idle:false,compared,findings,requested,skipped,reasons,rows}`. */
export async function headsHealRoundV1(input){
 const nowMs=input.nowMs??Date.now();
 if(!policy.authorityOrigins.includes(input.self))return {idle:true};
 const stateFile=join(input.worktree,policy.stateFile),state=readJson(stateFile)?.version===1?readJson(stateFile):{version:1,attempts:{},noted:{}};
 const records=input.records??headsReadAllV1(input.storeRoot),byOrigin=new Map(records.map(record=>[record.originId,record])),own=byOrigin.get(input.self);
 const found=headsFindingsV1(records,nowMs).filter(finding=>finding.against==="authority"&&finding.reference===input.self);
 const stats={idle:false,compared:records.length,findings:found.reduce((total,finding)=>total+Math.max(1,finding.paths.length),0),requested:0,skipped:0,reasons:{}},rows=[],requests=[],asked=new Set();
 const audit=(finding,outcome,notice,detail)=>{const entry={version:1,atMs:Date.now(),healer:input.self,peer:finding.worker,action:"heads-republish",outcome,notice,detail};if(input.dryRun!==true)input.audit?.(entry);rows.push(entry);input.log?.(entry);};
 const items=found.flatMap(finding=>finding.paths.map(row=>({finding,row}))).slice(0,policy.maximumHistoryPaths);
 const heads=items.flatMap(({row})=>[...row.reference===null?[]:[{path:row.path,hlc:row.reference}],...row.other===null?[]:[{path:row.path,hlc:row.other}]]);
 const resolved=items.length===0?new Map():(input.resolve??headsResolveV1)(input.storeRoot,heads),history=items.length===0?new Map():(input.history??headsHistoryV1)(input.storeRoot,[...new Set(items.map(({row})=>row.path))]);
 const waiting=pendingAuthorityRequestsV1(input.worktree),noted={...state.noted};
 const skip=(finding,row,reason)=>{
  stats.skipped++;stats.reasons[reason]=(stats.reasons[reason]??0)+1;
  const key=`${finding.worker}\0${row.path}\0${row.reference}\0${row.other}\0${reason}`;
  if(!Number.isSafeInteger(noted[key])||nowMs-noted[key]>=policy.repeatMilliseconds){noted[key]=nowMs;audit(finding,"skipped",headsNoticeV1("heads.skipped",{worker:finding.worker,path:row.path,reason}),{path:row.path,reason,reference:row.reference,other:row.other});}
 };
 for(const {finding,row} of items){
  const reference=row.reference===null?undefined:resolved.get(`${row.path}\0${row.reference}`),other=row.other===null?undefined:resolved.get(`${row.path}\0${row.other}`);
  const publisher=row.reference===null?"":row.reference.split("-").slice(2).join("-"),events=history.get(row.path)??[];
  const stale=other?.sha256??null,key=`${row.path}\0${stale}`,counted=headsAttemptsV1(state,key,nowMs);
  const verdict=headsHealVerdictV1({path:row.path,relation:headsRelationV1(byOrigin.get(finding.worker).cursors,own.cursors),referenceSha:reference?.sha256??null,otherSha:stale,file:(input.current??currentOf)(join(input.worktree,row.path)),older:row.reference!==null&&events.some(event=>event.operation==="put"&&event.sha256===stale&&event.hlc<row.reference)?"ok":"missing",attested:reference===undefined?"missing":headsAttestedV1(publisher,input.self,byOrigin.get(publisher),row.path,row.reference),attempts:counted.attempts,lastMs:counted.lastMs,nowMs});
  if(verdict!=="republish"){skip(finding,row,verdict);continue;}
  if(asked.has(key))continue;
  if(requests.length>=policy.maximumRequests||waiting+requests.length>=policy.maximumRequests){skip(finding,row,"cooling");continue;}
  asked.add(key);
  const attempt=counted.attempts+1;
  requests.push({version:1,path:row.path,sha256:reference.sha256,base:stale,hlc:row.reference,origin:finding.worker,atMs:nowMs});
  state.attempts[key]=[...counted.times,nowMs];
  stats.requested++;
  audit(finding,input.dryRun===true?"planned":"requested",headsNoticeV1("heads.republish",{worker:finding.worker,path:row.path,other:row.other,reference:row.reference,attempt}),{path:row.path,sha256:reference.sha256,from:stale,hlc:row.reference,attempt,...input.dryRun===true?{dry:true}:{}});
 }
 if(input.dryRun!==true){
  if(requests.length>0)writeAuthorityBatchV1(input.worktree,requests);
  for(const key of Object.keys(state.attempts))if(headsAttemptsV1(state,key,nowMs).attempts===0)delete state.attempts[key];
  for(const key of Object.keys(noted))if(nowMs-noted[key]>=policy.repeatMilliseconds)delete noted[key];
  const temporary=`${stateFile}.${process.pid}.${randomBytes(4).toString("hex")}.tmp`;
  mkdirSync(dirname(stateFile),{recursive:true});
  try{writeFileSync(temporary,`${JSON.stringify({version:1,attempts:state.attempts,noted,atMs:nowMs})}\n`);renameSync(temporary,stateFile);}catch(error){rmSync(temporary,{force:true});throw error;}
 }
 return {...stats,rows,requests};
}

/** ↩️ The coordinator side restore of re-asserted regressions: a stale worker (old binary) re-publishes older disk content over a newer head that another origin landed, the journal marks the event `reassert`, and the coordinator's file ends up on the older content. Every round reads the new journal events through a cursor per origin, proves from the whole journal of the path that the event is the newest put, that its content was put before the newer content, and that the newer content was put by another origin, and, only while the coordinator's file still holds exactly the re-asserted content, writes the newer content back from its store blob (atomic, so its daemon publishes it as an ordinary put). Same safety as the held release: no lock file, closed prefix or ignored path, bounded, cancellable, audited as `restore-reasserted`. Oracle: `../🧪️tests/🐍️oracle/🐍️.py`.
 * @see ../🧬️schema/🔣️.json
 * @see ../🟨️.mjs
 */
import {randomBytes} from "node:crypto";
import {chmodSync,closeSync,existsSync,fstatSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {pendingAuthorityRequestsV1,writeAuthorityBatchV1} from "../../../../🏛️authority/🟨️.mjs";
import {heldReleaseBlobFileV1,heldReleaseCurrentV1,heldReleaseExcludedV1,heldReleaseHashV1,heldReleaseHlcCompareV1,heldReleaseIgnoredV1,heldReleaseNoticeV1,heldReleasePolicyV1} from "../🟨️.mjs";

const isSha=value=>typeof value==="string"&&/^[0-9a-f]{64}$/u.test(value);
const readJson=file=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};

/** ⚖️ The verdict on one re-asserted or held event, a pure function shared with the Python oracle through the fixture: `restore` (the coordinator's file holds the stale content: write the newer content back), `republish` (the coordinator's file holds other content than the stale event and the stale event is the newest of its path: its peers that applied the stale put keep it for ever, because an unchanged file emits nothing, so the authority republishes its content as a put on the stale one) or the first reason that forbids both. */
export function heldRestoreVerdictV1(input,policy=heldReleasePolicyV1){
 if(heldReleaseExcludedV1(input.path,policy))return "excluded";
 if(input.ignored)return "ignored";
 if(typeof input.current==="string"&&input.current!=="other"&&input.current!==input.sha256)return input.latest?"republish":input.current===input.newer?"restored":"moved";
 if(input.newer===null)return "no-newer";
 if(input.current!==input.sha256)return "moved";
 if(!input.latest)return "superseded";
 if(input.newerPut==="coordinator")return "intended";
 if(input.newerPut!=="ok")return "no-newer";
 if(input.older!=="ok")return "not-older";
 return input.blob==="ok"?"restore":"no-blob";
}

/** 🕳️ The verdict on one blind put (a put without base and without `reassert` mark, 2026-12-19: g1-m04 republished the stale tree of an old checkout, the coordinator held it back and seven peers applied it for ever), a pure function shared with the Python oracle through the fixture: `republish` only when the file of the coordinator holds other content than the event, the event is the newest put of its path and the journal proves that the content of the file was put by someone before the event and the content of the event before that; `applied` when there is nothing to answer, else the first reason that forbids it.
 * @see ../🧬️schema/🔣️.json `BlindCase` */
export function heldRestoreBlindVerdictV1(input,policy=heldReleasePolicyV1){
 if(heldReleaseExcludedV1(input.path,policy))return "excluded";
 if(input.ignored)return "ignored";
 if(typeof input.current!=="string"||input.current==="other"||input.current===input.sha256)return "applied";
 if(!input.latest)return "superseded";
 if(input.newerPut==="missing")return "no-newer";
 return input.older==="ok"?"republish":"not-older";
}

/** 📖️ The new `reassert` put events and the new blind puts (no base, `blind: true`) of every origin of the store behind the cursors (`{origin:{segment,offset}}`): whole lines only, at most `maximumJournalBytes` in all, a first run starts `republishFirstSegments` segments before the newest of each origin; events older than `republishAgeMilliseconds` are dropped. */
export function heldRestoreJournalV1(storeRoot,cursors,nowMs,policy=heldReleasePolicyV1){
 const root=join(storeRoot,"v1","origins"),next={},events=[];
 let budget=policy.maximumJournalBytes,pending=0,origins=[];
 try{origins=readdirSync(root).sort();}catch{return {events,cursors:next,pending};}
 for(const origin of origins){
  let names;try{names=readdirSync(join(root,origin,"segments")).filter(name=>name.endsWith(".jsonl")).sort();}catch{continue;}
  if(names.length===0)continue;
  const known=cursors?.[origin],start=known===undefined?Math.max(0,names.length-policy.republishFirstSegments):Math.max(0,names.findIndex(name=>name>=known.segment));
  let position=known===undefined||known.segment!==names[start]?{segment:names[start],offset:0}:known;
  for(let at=start;at<names.length;at++){
   const name=names[at],file=join(root,origin,"segments",name);
   let handle;try{handle=openSync(file,"r");}catch{continue;}
   try{
    const size=fstatSync(handle).size,offset=at===start?position.offset>size?0:position.offset:0,length=Math.min(size-offset,budget);
    if(length<=0){position={segment:name,offset:Math.min(offset,size)};pending+=size-offset;if(budget<=0)break;continue;}
    const buffer=Buffer.alloc(length),read=readSync(handle,buffer,0,length,offset),last=buffer.subarray(0,read).lastIndexOf(10);
    if(last<0){pending+=size-offset;position={segment:name,offset};break;}
    budget-=last+1;
    for(const line of buffer.subarray(0,last).toString("utf8").split("\n")){
     const marked=line.includes('"reassert":true'),blind=!marked&&line.includes('"base":null');
     if(!marked&&!blind)continue;
     let row;try{row=JSON.parse(line);}catch{continue;}
     const ms=Number(String(row?.hlc).split("-")[0]);
     if(row?.operation!=="put"||!isSha(row.sha256)||typeof row.path!=="string"||!Number.isFinite(ms)||nowMs-ms>policy.republishAgeMilliseconds)continue;
     if(marked){if(row.reassert!==true||row.kind!=="file")continue;events.push({origin,path:row.path,hlc:row.hlc,sha256:row.sha256,newer:isSha(row.base)?row.base:null});}
     else if((row.kind===undefined||row.kind==="file")&&row.base===null)events.push({origin,path:row.path,hlc:row.hlc,sha256:row.sha256,newer:null,blind:true});
    }
    position={segment:name,offset:offset+last+1};pending+=size-position.offset;
    if(position.offset<size)break;
   }finally{closeSync(handle);}
  }
  next[origin]=position;
 }
 return {events,cursors:next,pending};
}

/** 📚️ The history of the given paths in the journals of every origin: `Map<path, {hlc,origin,sha256,operation}[]>` of every event that names one of them. */
export function heldRestoreHistoryV1(storeRoot,paths){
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
    if(typeof row?.hlc!=="string")continue;
    history.set(path,[...history.get(path)??[],{hlc:row.hlc,origin,sha256:row.sha256,operation:row.operation}]);
   }
  }
 }
 return history;
}

/** 🔎️ What the history of a path says about an event: whether it is the newest event of the path, whether its newer content was put by another origin before it, and whether its own content was put before that. */
export function heldRestoreProofV1(event,entries,self=undefined){
 const all=entries??[],latest=!all.some(row=>row.hlc!==event.hlc&&heldReleaseHlcCompareV1(row.hlc,event.hlc)>0);
 const newerPuts=all.filter(row=>row.operation==="put"&&row.sha256===event.newer&&row.origin!==event.origin&&heldReleaseHlcCompareV1(row.hlc,event.hlc)<0).sort((left,right)=>heldReleaseHlcCompareV1(right.hlc,left.hlc)),newer=newerPuts[0];
 const older=newer!==undefined&&all.some(row=>row.operation==="put"&&row.sha256===event.sha256&&heldReleaseHlcCompareV1(row.hlc,newer.hlc)<0);
 return {latest,newerPut:newer===undefined?"missing":newer.origin===self?"coordinator":"ok",older:older?"ok":"missing"};
}

/** ↩️ One round: reads the new re-assert events, proves them against the journal and restores the newer content. `input`: `worktree`, `storeRoot`, `self`, `refused` (held puts of the held release that stay refused, `{origin,path,hlc,sha256,newer}` with `newer` the coordinator's content), `audit(row)`, `nowMs`, `dryRun`, `signal`, `ignored(paths)`, `journal(storeRoot,cursors,nowMs,policy)`, `history(storeRoot,paths)`, `log`, `policy`. Resolves to `{idle:true}` on a machine that is no coordinator, else `{idle:false,read,released,requested,deferred,skipped,pending,perOrigin,reasons,offenders,planned,rows}` (`offenders`: origins with at least `rebaselineAfterRegressions` re-assert regressions, restored now or earlier, whose event lies inside `rebaselineWindowMilliseconds`) (`released` counts the restored files, `requested` the authority republish requests written in at most `maximumRepublishes` per round and while fewer than `maximumRepublishPending` wait in the drop directory). A dry run changes nothing. */
export async function heldRestoreRoundV1(input){
 const policy=input.policy??heldReleasePolicyV1,nowMs=input.nowMs??Date.now(),started=Date.now();
 if(!policy.origins.includes(input.self))return {idle:true};
 const stateFile=join(input.worktree,policy.restoreStateFile),state=readJson(stateFile),cursors=state?.version===1&&typeof state.cursors==="object"?state.cursors:undefined;
 const fresh=(input.journal??heldRestoreJournalV1)(input.storeRoot,cursors,nowMs,policy);
 const carried=(state?.version===1&&Array.isArray(state.pending)?state.pending:[]).filter(row=>nowMs-row.firstMs<=policy.deferMilliseconds&&isSha(row.sha256)&&typeof row.path==="string");
 const firstOf=new Map(carried.map(row=>[row.hlc,row.firstMs])),latest=new Map();
 const inherited=(input.refused??[]).filter(row=>isSha(row.sha256)&&(row.newer===null||isSha(row.newer))&&typeof row.path==="string"&&typeof row.hlc==="string"&&typeof row.origin==="string").map(row=>({origin:row.origin,path:row.path,hlc:row.hlc,sha256:row.sha256,newer:row.newer}));
 for(const row of [...carried,...inherited,...fresh.events]){const found=latest.get(row.path);if(found===undefined||heldReleaseHlcCompareV1(found.hlc,row.hlc)<0)latest.set(row.path,row);}
 const candidates=[...latest.values()].sort((left,right)=>heldReleaseHlcCompareV1(left.hlc,right.hlc));
 const stats={offenders:[],read:fresh.events.length+inherited.length,released:0,requested:0,deferred:0,skipped:0,pending:fresh.pending,perOrigin:{},reasons:{}},planned=[],rows=[],keep=[];
 const count=(origin,field)=>{(stats.perOrigin[origin]??={released:0,requested:0,deferred:0,skipped:0})[field]++;};
 const seen=[],skip=(row,reason)=>{if(reason==="restored")seen.push(row);stats.skipped++;stats.reasons[reason]=(stats.reasons[reason]??0)+1;count(row.origin,"skipped");};
 const audit=(row,outcome,notice,detail)=>{const entry={version:1,atMs:Date.now(),healer:input.self,peer:row.origin,action:policy.restoreAction,outcome,notice,detail};if(input.dryRun!==true)input.audit?.(entry);rows.push(entry);input.log?.(entry);};
 let ignoredSet;
 try{ignoredSet=(input.ignored??(paths=>heldReleaseIgnoredV1(input.worktree,paths,policy)))(candidates.map(row=>row.path));}catch(error){input.log?.({error:String(error.message??error)});ignoredSet=new Set(candidates.map(row=>row.path));}
 const first=[];
 let blindChecks=0;
 for(const row of candidates){
  if(row.blind===true){
   if(blindChecks>=policy.maximumBlindChecks){keep.push({...row,firstMs:firstOf.get(row.hlc)??nowMs});continue;}
   blindChecks++;
  }
  const current=heldReleaseExcludedV1(row.path,policy)?"other":heldReleaseCurrentV1(join(input.worktree,row.path),policy),blob=row.newer!==null&&existsSync(heldReleaseBlobFileV1(input.storeRoot,row.newer))&&statSync(heldReleaseBlobFileV1(input.storeRoot,row.newer)).size<=policy.maximumFileBytes?"ok":"missing";
  const base={path:row.path,sha256:row.sha256,newer:row.newer,current,blob,ignored:ignoredSet.has(row.path)};
  if(row.blind===true){if(heldRestoreBlindVerdictV1({...base,latest:true,newerPut:"ok",older:"ok"},policy)==="republish")first.push({row,base});continue;}
  const verdict=heldRestoreVerdictV1({...base,latest:true,newerPut:"ok",older:"ok"},policy);
  if(verdict==="restore"||verdict==="republish")first.push({row,base});else skip(row,verdict);
 }
 const history=first.length===0?new Map():(input.history??heldRestoreHistoryV1)(input.storeRoot,first.map(item=>item.base.path));
 let restored=0;
 const requests=[],waitingBefore=first.length===0?0:pendingAuthorityRequestsV1(input.worktree);
 for(const item of first){
  const {row}=item,proof=heldRestoreProofV1(row.blind===true?{...row,newer:item.base.current}:row,history.get(row.path),input.self),verdict=row.blind===true?heldRestoreBlindVerdictV1({...item.base,...proof},policy):heldRestoreVerdictV1({...item.base,...proof},policy);
  if(row.blind===true&&verdict!=="republish"){skip(row,verdict);continue;}
  if(verdict==="republish"){
   if(row.blind!==true&&item.base.current!==row.newer&&!(history.get(row.path)??[]).some(entry=>entry.operation==="put"&&entry.sha256===item.base.current)){skip(row,"moved");continue;}
   seen.push(row);
   const waiting=waitingBefore+requests.length;
   if(requests.length>=policy.maximumRepublishes||waiting>=policy.maximumRepublishPending||input.signal?.aborted||Date.now()-started>policy.deadlineMilliseconds){keep.push({...row,firstMs:firstOf.get(row.hlc)??nowMs});stats.deferred++;count(row.origin,"deferred");continue;}
   const bytes=statSync(join(input.worktree,row.path),{throwIfNoEntry:false})?.size??0,name=row.path.slice(row.path.lastIndexOf("/")+1);
   requests.push({version:1,path:row.path,sha256:item.base.current,base:row.sha256,hlc:row.hlc,origin:row.origin,atMs:nowMs});
   count(row.origin,"requested");stats.requested++;
   audit(row,input.dryRun===true?"planned":"requested",heldReleaseNoticeV1("heal.reassert-authority",{peer:row.origin,name,bytes}),{path:row.path,sha256:item.base.current,from:row.sha256,hlc:row.hlc,...input.dryRun===true?{dry:true}:{}});
   continue;
  }
  if(verdict!=="restore"){skip(row,verdict);continue;}
  if(nowMs-Number(row.hlc.split("-")[0])>policy.maximumAgeMilliseconds){skip(row,"aged");continue;}
  seen.push(row);
  if(restored>=policy.maximumRestores||input.signal?.aborted||Date.now()-started>policy.deadlineMilliseconds){keep.push({...row,firstMs:firstOf.get(row.hlc)??nowMs});stats.deferred++;count(row.origin,"deferred");continue;}
  const file=join(input.worktree,row.path),name=row.path.slice(row.path.lastIndexOf("/")+1),blob=heldReleaseBlobFileV1(input.storeRoot,row.newer);
  if(input.dryRun===true){planned.push({origin:row.origin,path:row.path,sha256:row.newer,from:row.sha256,hlc:row.hlc});restored++;count(row.origin,"released");audit(row,"planned",heldReleaseNoticeV1("heal.restore-reasserted",{peer:row.origin,name,bytes:statSync(blob).size}),{path:row.path,sha256:row.newer,from:row.sha256,hlc:row.hlc,dry:true});continue;}
  const stage=join(input.worktree,policy.stageDirectory,`${process.pid}.${randomBytes(6).toString("hex")}.tmp`);
  try{
   const content=readFileSync(blob);
   if(heldReleaseHashV1(content)!==row.newer)throw Error("the blob does not match its hash");
   if(heldReleaseCurrentV1(file,policy)!==row.sha256)throw Error("the file changed since it was judged");
   mkdirSync(dirname(stage),{recursive:true});
   writeFileSync(stage,content);
   chmodSync(stage,statSync(file).mode&0o777);
   if(heldReleaseCurrentV1(file,policy)!==row.sha256)throw Error("the file changed since it was judged");
   renameSync(stage,file);
   restored++;stats.released++;count(row.origin,"released");planned.push({origin:row.origin,path:row.path,sha256:row.newer,from:row.sha256,hlc:row.hlc});
   audit(row,"done",heldReleaseNoticeV1("heal.restore-reasserted",{peer:row.origin,name,bytes:content.length}),{path:row.path,sha256:row.newer,from:row.sha256,hlc:row.hlc});
  }catch(error){
   rmSync(stage,{force:true});
   const text=String(error.message??error).slice(0,200);
   audit(row,"failed",heldReleaseNoticeV1("heal.restore-reasserted-failed",{peer:row.origin,name,error:text}),{path:row.path,sha256:row.newer,from:row.sha256,hlc:row.hlc,reason:{en:text,de:text}});
  }
 }
 if(input.dryRun===true)stats.released=planned.length;
 else if(requests.length>0)writeAuthorityBatchV1(input.worktree,requests);
 const known=new Set(),log=[...(state?.version===1&&Array.isArray(state.log)?state.log:[]),...seen.map(row=>[row.origin,Number(row.hlc.split("-")[0]),row.hlc])].filter(row=>Array.isArray(row)&&nowMs-row[1]<=policy.rebaselineWindowMilliseconds&&!known.has(row[2])&&known.add(row[2])).slice(-policy.maximumRestoreLog),tally={};
 for(const [origin] of log)tally[origin]=(tally[origin]??0)+1;
 stats.offenders=Object.entries(tally).filter(([,count])=>count>=policy.rebaselineAfterRegressions).map(([origin,count])=>({origin,count})).sort((left,right)=>right.count-left.count||(left.origin<right.origin?-1:1));
 if(input.dryRun!==true){
  const totals={...state?.version===1&&state.restored!==undefined?state.restored:{}};
  for(const [origin,row] of Object.entries(stats.perOrigin))if(row.released>0)totals[origin]=(totals[origin]??0)+row.released;
  const temporary=`${stateFile}.${process.pid}.${randomBytes(4).toString("hex")}.tmp`;
  mkdirSync(dirname(stateFile),{recursive:true});
  try{writeFileSync(temporary,`${JSON.stringify({version:1,cursors:fresh.cursors,pending:keep.slice(-policy.maximumRestorePending),restored:totals,log,atMs:nowMs})}\n`);renameSync(temporary,stateFile);}catch(error){rmSync(temporary,{force:true});throw error;}
 }
 return {idle:false,...stats,planned,rows};
}

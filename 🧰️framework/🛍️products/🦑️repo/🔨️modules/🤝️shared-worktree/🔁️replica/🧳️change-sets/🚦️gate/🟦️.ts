import {existsSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {blobPathV1,parseHlcV1} from "../../../📒️journal/🟦️.ts";
import {hashFileV1} from "../../../🚧️boundary/🟦️.ts";
import {baseGuardVerdictV1,lineageRelationV1,openSetHeldV1,setGateVerdictV1,SET_POLICY_V1,type EchoRecordV1} from "../../../🎣️tiers/🟦️.ts";
import {ChangeSetsV1,commitSetV1,readOpenSetV1,releasedOfSetV1,type SetFileV1,type SetMemberStateV1,type SetMemberV1} from "../🟦️.ts";
import {absolute,applyGuardOfV1,dequeueIdV1,echoRecords,histories,noteOnce,plain,replacedByHeadV1,setFile,shortSha,type ReplicaV1} from "../../🟦️.ts";
import {appendConflictEventV1} from "../../📣️conflicts/🔒️holds/🟦️.ts";
import {wantBlob} from "../../🛬️materialise/🟦️.ts";
import {lstat} from "node:fs/promises";
import {racyMilliseconds} from "../../📇️book/🟦️.ts";

const tables=new WeakMap<ReplicaV1,ChangeSetsV1>();

/** 📒️ The change sets of a replica (a read model of the events its fold saw). */
export function setsOf(replica:ReplicaV1):ChangeSetsV1{let table=tables.get(replica);if(table===undefined){table=new ChangeSetsV1();tables.set(replica,table);}return table;}

const raws=new WeakMap<ReplicaV1,Map<string,Readonly<{id:string;size:number;path:string;sha256:string|null;base:string|null}>>>();
type MarkedV1=Readonly<{hlc:string;path:string;operation:string;sha256?:string;base:string|null;set?:Readonly<{id:string;size:number}>}>;
const originOf=(hlc:string):string=>hlc.split("-").slice(2).join("-");

/** 👁️ Notes the marked puts of an inbound batch as read, before any hold or refusal of the fold judges them. */
export function noteReadV1(replica:ReplicaV1,events:readonly MarkedV1[]):void{
 let held=raws.get(replica);if(held===undefined){held=new Map();raws.set(replica,held);}
 for(const event of events)if(event.set!==undefined&&(event.operation==="put"||event.operation==="delete"))held.set(event.hlc,{id:event.set.id,size:event.set.size,path:event.path,sha256:event.sha256??null,base:event.base});
}

/** ➕️ Settles what `noteReadV1` saw of one origin: the events the fold accepted become members of their sets, the ones it refused or held drop out of them. */
export function settleReadV1(replica:ReplicaV1,origin:string,accepted:readonly MarkedV1[]):void{
 const held=raws.get(replica),now=replica.settings.now(),table=setsOf(replica),taken=new Set(accepted.map(event=>event.hlc));
 for(const event of accepted)if(event.set!==undefined&&(event.operation==="put"||event.operation==="delete"))table.note(event.set.id,event.set.size,{path:event.path,hlc:event.hlc,sha256:event.sha256??null,base:event.base},now);
 if(held===undefined)return;
 for(const [hlc,row] of [...held]){
  if(originOf(hlc)!==origin)continue;
  held.delete(hlc);
  if(!taken.has(hlc))table.refuse(row.id,row.size,hlc,now);
 }
}

/** 🛡️ The state of one member against the register and the disk (schema `SetVerdictCase`, guard `BaseGuardCase`): the base guard decides `conflict`, the manifest decides `superseded` and `missing`. */
/** 🗑️ The state of a delete member: ready when the file is gone or is the bytes this replica applied or published, a conflict when the local file is an edit. */
async function deleteStateOf(replica:ReplicaV1,member:SetMemberV1):Promise<SetMemberStateV1>{
 const target=absolute(replica.settings.worktree,member.path),here=await lstat(target).catch(()=>undefined);
 if(here===undefined)return "ready";
 if(!here.isFile())return "conflict";
 const known=replica.files.get(member.path),local=(await hashFileV1(target)).sha256;
 return known?.operation==="put"&&known.sha256===local||replacedByHeadV1(replica,member.path,local)||existsSync(blobPathV1(replica.settings.storeRoot,local))?"ready":"conflict";
}

async function stateOf(replica:ReplicaV1,member:SetMemberV1):Promise<SetMemberStateV1>{
 const id=replica.book.find(member.path);
 if(id===undefined)return "missing";
 const at=replica.manifest.hlcAt(id);
 if(at>member.hlc)return "superseded";
 const operation=replica.manifest.operationAt(id);
 if(at<member.hlc||operation!==(member.sha256===null?"delete":"put"))return "missing";
 if(member.sha256===null)return deleteStateOf(replica,member);
 const sha=member.sha256;
 if(!existsSync(blobPathV1(replica.settings.storeRoot,sha))){wantBlob(replica,member.path,sha);return "missing";}
 if((await hashFileV1(blobPathV1(replica.settings.storeRoot,sha))).sha256!==sha){wantBlob(replica,member.path,sha);noteOnce(replica,`blob-wanted:${member.path}`,{event:"blob-missing",path:member.path,hlc:member.hlc,reason:"blob-corrupt"});return "missing";}
 const target=absolute(replica.settings.worktree,member.path),here=await lstat(target).catch(()=>undefined),known=replica.files.get(member.path),applied=known?.operation==="put"?known.sha256??null:null;
 const local=here?.isFile()===true?(await hashFileV1(target)).sha256:null;
 if(here!==undefined&&!here.isFile())return "conflict";
 const chain=(histories.get(replica)?.get(id)??[]).map(item=>item.sha256).filter((item):item is string=>item!==null&&!item.startsWith("link "));
 const relation=lineageRelationV1(chain,applied===null?null:shortSha(applied)!,member.base===undefined||member.base===null?null:shortSha(member.base)!);
 const published=local!==null&&(replacedByHeadV1(replica,member.path,local)||existsSync(blobPathV1(replica.settings.storeRoot,local)));
 const verdict=baseGuardVerdictV1(local,applied,member.base??null,sha,relation,published,false);
 return verdict==="same"||verdict==="apply"||verdict==="set-back"?"ready":"conflict";
}

/** 📜️ The gate record of an external tool for one set (schema `SetGateRecord`): `.cache/f/gates/sets/<id>.json` with `verdict` pass or veto. A veto always holds the set; a missing record holds it only when `required`. */
export function gateRecordV1(replica:ReplicaV1,id:string,required=false):"pass"|"veto"|"none"{
 const file=join(replica.settings.worktree,".cache","f","gates","sets",`${id}.json`);
 return setGateVerdictV1(existsSync(file)?(()=>{try{return readFileSync(file,"utf8");}catch{return "{";}})():null,required);
}

const landed=new WeakMap<ReplicaV1,number>(),conditions=new WeakMap<ReplicaV1,Map<string,SetConditionV1>>();

/** 📊️ Where an open change set stands (schema `SetCounts`): `waiting` for a missing member, `staging` while its blobs are verified and committed, `held` by a veto, a deferral, a short volume or a failed commit. */
export type SetConditionV1="waiting"|"staging"|"held";

/** 📊️ The change sets of a replica by condition (daemon progress): `open` counts every set not yet applied or released, each of `waiting`, `staging` and `held` counts the open sets in that condition; an open set the gate has not judged yet is in none of them. */
export function setCountsV1(replica:ReplicaV1):Readonly<{open:number;waiting:number;staging:number;held:number}>{
 const ids=setsOf(replica).ids(),held=conditions.get(replica),count={open:ids.length,waiting:0,staging:0,held:0};
 for(const id of ids){const each=held?.get(id);if(each!==undefined)count[each]++;}
 return count;
}

function condition(replica:ReplicaV1,id:string,each:SetConditionV1|null):void{
 let held=conditions.get(replica);if(held===undefined){held=new Map();conditions.set(replica,held);}
 if(each===null)held.delete(id);else held.set(id,each);
}

/** 🔢️ How many files the gate applied through change sets since the last call: the apply round counts them as applied. */
export function takeSetsAppliedV1(replica:ReplicaV1):number{const count=landed.get(replica)??0;landed.set(replica,0);return count;}

/** 🚦️ Gates the paths a follow turn is about to apply: the members of a marked change set wait until the set can land whole. Returns the ids that go on one by one (unmarked paths, released and abandoned sets); a set that is complete and clean lands through `commitSetV1` here and leaves the list; a waiting, conflicting or vetoed set is held (stays queued). */
function holdOpenSetsV1(replica:ReplicaV1,items:readonly number[],now:number):Set<number>{
 const queued=new Map<string,[number,string][]>(),held=new Set<number>();
 for(const id of items){const hlc=replica.manifest.hlcAt(id);if(hlc===undefined)continue;const origin=originOf(hlc),rows=queued.get(origin);if(rows===undefined)queued.set(origin,[[id,hlc]]);else rows.push([id,hlc]);}
 for(const [origin,rows] of queued){
  const record=readOpenSetV1(replica.settings.storeRoot,origin);
  if(record===undefined||record.complete)continue;
  const released=releasedOfSetV1(replica.settings.worktree,origin,record.id),waiting=openSetHeldV1(record,released,rows.map(([id,hlc])=>[String(id),hlc] as const));
  if(waiting.length===0)continue;
  for(const id of waiting)held.add(Number(id));
  const stuck=(now-parseHlcV1(record.id).ms)/1000>=SET_POLICY_V1.abandonSeconds,count=record.count-released;
  noteOnce(replica,`set-${stuck?"stuck":"incomplete"}:${record.id}`,{event:stuck?"set-stuck":"set-incomplete",origin,count,message:stuck?`The set of files ${origin} began has not been completed (${count} held): nothing of it is applied. Look at the replica of ${origin} or run repo replica release-set --origin=${origin}. / Der von ${origin} begonnene Satz wurde nicht vollendet (${count} zurückgehalten): nichts davon wird angewendet. Das Replikat von ${origin} prüfen oder repo replica release-set --origin=${origin} ausführen.`:`${origin} is still publishing a set of files (${count} so far): none of them is applied before the set is complete. / ${origin} veröffentlicht noch einen Satz von Dateien (bisher ${count}): keine davon wird angewendet, bevor der Satz vollständig ist.`});
 }
 return held;
}
export async function gateSetsV1(replica:ReplicaV1,items:number[],signal?:AbortSignal,deferred:"none"|"one"|"all"="none"):Promise<number[]>{
 const table=setsOf(replica),now=replica.settings.now(),turn=new Set<string>(),pass:number[]=[];
 const held=holdOpenSetsV1(replica,items,now),open=new Set(held);
 for(const id of items){if(open.has(id))continue;const set=table.setOf(replica.manifest.hlcAt(id));if(set===undefined)pass.push(id);else turn.add(set);}
 let landedOne=false;
 for(const set of turn){
  const info=table.find(set);if(info===undefined)continue;
  if(info.members.some(member=>{const id=replica.book.find(member.path);return id!==undefined&&open.has(id);}))continue;
  const states=new Map<string,SetMemberStateV1>();
  for(const member of info.members){
   const each=await stateOf(replica,member);
   if(each==="conflict"){const id=replica.book.find(member.path);if(id!==undefined)pass.push(id);states.set(member.hlc,"foreign");appendConflictEventV1(replica.settings.worktree,{event:"conflict-detected",path:member.path,hlc:member.hlc,sha256:member.sha256??"",base:member.base??null,local:null,reason:"set",held:false,lost:`lost/${member.hlc}/${member.path}`,atMs:now});noteOnce(replica,`set-conflict:${set}:${member.path}`,{event:"set-conflict",id:set,path:member.path,reason:"left-the-set"} as never);}
   else states.set(member.hlc,each);
  }
  const record=gateRecordV1(replica,set),verdict=table.verdict(set,member=>states.get(member.hlc)??"missing",record==="veto",now,parseHlcV1(set).ms);
  const members=info.members.filter(member=>states.get(member.hlc)==="ready");
  if(verdict==="release"||verdict==="abandon"){condition(replica,set,null);if(verdict==="abandon")noteOnce(replica,`set-abandoned:${set}`,{event:"set-abandoned",origin:set,reason:"missing members"});table.drop(set);continue;}
  if(verdict!=="apply"||deferred==="all"||deferred==="one"&&landedOne){
   condition(replica,set,verdict==="wait"||verdict==="escalate"?"waiting":"held");
   for(const member of info.members){const id=replica.book.find(member.path);if(id!==undefined)held.add(id);}
   noteOnce(replica,`set-${verdict}:${set}`,{event:verdict==="apply"?"set-deferred":verdict==="conflict"?"set-conflict":verdict==="wait"?"set-wait":verdict==="escalate"?"set-escalate":"set-veto",origin:set,reason:verdict});
   continue;
  }
  const files:SetFileV1[]=members.map(member=>({path:member.path,bytes:member.sha256===null?null:readFileSync(blobPathV1(replica.settings.storeRoot,member.sha256)),executable:member.sha256===null?false:replica.manifest.entryAt(replica.book.find(member.path)!).executable}));
  condition(replica,set,"staging");
  const room=await applyGuardOfV1(replica).check(files.reduce((sum,file)=>sum+(file.bytes?.length??0),0));
  if(room.short){noteOnce(replica,`blocked:disk-short:${set}`,{event:"blocked",reason:"disk-short",message:room.message,count:members.length});condition(replica,set,"held");for(const member of members){const id=replica.book.find(member.path);if(id!==undefined)held.add(id);}continue;}
  if(signal?.aborted)throw new Error("aborted");
  if(!commitSetV1(replica.settings.worktree,set,files,()=>signal?.aborted===true)){condition(replica,set,"held");for(const member of members){const id=replica.book.find(member.path);if(id!==undefined)held.add(id);}continue;}
  for(const member of members){
   if(member.sha256===null){const id=replica.book.find(member.path)!;setFile(replica,member.path,{hlc:member.hlc,operation:"delete",mtimeMs:0,unverified:true as const});dequeueIdV1(replica,id);held.add(id);continue;}
   const id=replica.book.find(member.path)!,entry=replica.manifest.entryAt(id),info2=await lstat(absolute(replica.settings.worktree,member.path)),before=replica.files.get(member.path),seenMs=replica.settings.now(),stamp=info2.mtimeMs;
   if(before?.operation==="put"&&before.sha256!==undefined&&before.sha256!==entry.sha256){
    const records=echoRecords.get(replica)??new Map<string,EchoRecordV1>();echoRecords.set(replica,records);
    records.set(member.path,{replacedSha256:before.sha256,appliedSha256:entry.sha256!,atMs:seenMs,stampMs:stamp});
   }
   setFile(replica,member.path,{...plain(entry),mtimeMs:stamp,seenMs:stamp%1000===0?seenMs:Math.max(seenMs,stamp+racyMilliseconds)});dequeueIdV1(replica,id);held.add(id);
  }
  landedOne=true;landed.set(replica,(landed.get(replica)??0)+members.length);
  condition(replica,set,null);
  replica.say({event:"set-applied",origin:set,count:members.length});
  table.drop(set);
 }
 return [...pass,...items.filter(id=>!pass.includes(id)&&!held.has(id))];
}

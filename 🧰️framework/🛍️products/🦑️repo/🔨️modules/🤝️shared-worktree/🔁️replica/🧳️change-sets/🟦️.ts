import {appendFileSync,closeSync,existsSync,fsyncSync,mkdirSync,openSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {basename,dirname,join} from "node:path";
import {openSetRecordV1,setPlanV1,setVerdictV1,SET_POLICY_V1,type OpenSetV1,type SetVerdictV1} from "../../🎣️tiers/🟦️.ts";
import type {FleetEventV1} from "../../📒️journal/🟦️.ts";

/** 🧳️ One member of a change set as the fold saw it: the path, the hlc of its event and the content it puts (`null` for a delete). */
export type SetMemberV1=Readonly<{path:string;hlc:string;sha256:string|null;base?:string|null}>;

/** 🧩️ What the receiver knows of one member now (schema `SetVerdictCase`): ready to apply, not here yet, in conflict with the local file, superseded by a newer entry, or not shared. */
export type SetMemberStateV1="ready"|"missing"|"conflict"|"superseded"|"foreign";

type Row={size:number;firstMs:number;members:Map<string,SetMemberV1>;refused:Set<string>};

/** 📒️ The sets a replica has seen, by id (the hlc of the first member): the fold registers every event that carries a `set` mark; the table is a read model of the journal and holds nothing else. */
export class ChangeSetsV1{
 private readonly rows=new Map<string,Row>();
 private readonly owners=new Map<string,string>();
 /** ➕️ Registers one member; the first sight of a set starts its wait. A member seen twice is one member. */
 note(id:string,size:number,member:SetMemberV1,nowMs:number):void{
  let row=this.rows.get(id);
  if(row===undefined){row={size,firstMs:nowMs,members:new Map(),refused:new Set()};this.rows.set(id,row);}
  row.members.set(member.hlc,member);this.owners.set(member.hlc,id);
 }
 /** 🚫️ Registers a member whose event the fold refused or held (a retired origin, a stale put): it drops out of the set like a path that is not shared, so the others are not waited for in vain. */
 refuse(id:string,size:number,hlc:string,nowMs:number):void{
  let row=this.rows.get(id);
  if(row===undefined){row={size,firstMs:nowMs,members:new Map(),refused:new Set()};this.rows.set(id,row);}
  row.refused.add(hlc);this.owners.set(hlc,id);
 }
 /** 🔎️ The id of the set an event (by hlc) was marked with. */
 setOf(hlc:string):string|undefined{return this.owners.get(hlc);}
 /** 🔎️ The set an event belongs to, if it carries a mark. */
 find(id:string):Readonly<{size:number;members:readonly SetMemberV1[]}>|undefined{const row=this.rows.get(id);return row&&{size:row.size,members:[...row.members.values()]};}
 /** ⚖️ The verdict on one set: members never seen count as missing. `hlcMs` is the publish time of the set (the hlc of its first member). */
 verdict(id:string,state:(member:SetMemberV1)=>SetMemberStateV1,vetoed:boolean,nowMs:number,hlcMs:number,policy=SET_POLICY_V1):SetVerdictV1|undefined{
  const row=this.rows.get(id);
  if(row===undefined)return undefined;
  const count={missing:row.size-row.members.size-row.refused.size,conflicts:0,superseded:0,foreign:row.refused.size};
  for(const member of row.members.values()){const each=state(member);if(each==="missing")count.missing++;else if(each==="conflict")count.conflicts++;else if(each==="superseded")count.superseded++;else if(each==="foreign")count.foreign++;}
  return setVerdictV1({size:row.size,...count,ageSeconds:Math.max(0,(nowMs-row.firstMs)/1000),hlcAgeSeconds:Math.max(0,(nowMs-hlcMs)/1000),vetoed},policy);
 }
 /** 🧹️ Forgets a set that was applied or released. */
 ids():string[]{return [...this.rows.keys()];}
 drop(id:string):void{const row=this.rows.get(id);if(row!==undefined)for(const hlc of [...row.members.keys(),...row.refused])this.owners.delete(hlc);this.rows.delete(id);}
}

/** 📦️ One file of a commit: the bytes to put or `null` to delete. */
export type SetFileV1=Readonly<{path:string;bytes:Uint8Array|null;executable?:boolean}>;

const ledgerOf=(root:string):string=>join(root,".cache","f","sets","ledger.jsonl");
const undoOf=(root:string,id:string):string=>join(root,".cache","f","sets",id,"undo");
const stagedName=(path:string,id:string):string=>join(dirname(path),`.${basename(path)}.set-${id}`);

function log(root:string,row:Readonly<Record<string,unknown>>):void{
 const file=ledgerOf(root);mkdirSync(dirname(file),{recursive:true});
 const handle=openSync(file,"a");try{appendFileSync(handle,`${JSON.stringify(row)}\n`);fsyncSync(handle);}finally{closeSync(handle);}
}

/** 📜️ The ledger rows of the sets this replica applied, newest last (events `set-applying`, `set-applied`, `set-rolled-back`). */
export function setLedgerV1(root:string):readonly Readonly<Record<string,unknown>>[]{
 return existsSync(ledgerOf(root))?readFileSync(ledgerOf(root),"utf8").split("\n").filter(Boolean).map(line=>JSON.parse(line) as Record<string,unknown>):[];
}

/** 🧱️ Applies all files of a change set or none: every file is staged beside its target (same directory, so each rename stays on one file system), the set is logged `set-applying` and fsynced, then the previous files move to `undo/` and the staged files are renamed into place in one pass, deletes last; a failure puts every previous file back (`set-rolled-back`). Returns whether the set landed. `stop` is read only before the commit begins: a commit that began always finishes, so the set lands whole. */
export function commitSetV1(root:string,id:string,files:readonly SetFileV1[],stop:()=>boolean=()=>false,progress:(done:number,count:number)=>void=()=>{}):boolean{
 const abs=(path:string):string=>join(root,...path.split("/")),staged:string[]=[];
 const clean=():void=>{for(const file of staged)rmSync(file,{force:true});};
 try{
  files.forEach((file,index)=>{
   if(stop())throw new Error("stopped");
   if(file.bytes!==null){const temp=stagedName(abs(file.path),id);mkdirSync(dirname(temp),{recursive:true});writeFileSync(temp,file.bytes,{mode:file.executable===true?0o755:0o644});staged.push(temp);}
   progress(index+1,files.length);
  });
 }catch(error){clean();if((error as Error).message==="stopped")return false;throw error;}
 log(root,{event:"set-applying",id,files:files.map(file=>({path:file.path,delete:file.bytes===null}))});
 const undone:Array<[string,string|undefined]>=[],order=[...files].sort((left,right)=>Number(left.bytes===null)-Number(right.bytes===null));
 try{
  mkdirSync(undoOf(root,id),{recursive:true});
  order.forEach((file,index)=>{
   const target=abs(file.path),undo=join(undoOf(root,id),String(index));
   let moved=false;
   if(existsSync(target)){renameSync(target,undo);moved=true;}
   undone.push([target,moved?undo:undefined]);
   if(file.bytes!==null)renameSync(stagedName(target,id),target);
  });
 }catch(error){
  for(const [target,undo] of undone.reverse()){rmSync(target,{force:true});if(undo!==undefined)renameSync(undo,target);}
  clean();log(root,{event:"set-rolled-back",id,reason:String((error as Error).message)});
  rmSync(join(root,".cache","f","sets",id),{recursive:true,force:true});
  return false;
 }
 log(root,{event:"set-applied",id});
 rmSync(join(root,".cache","f","sets",id),{recursive:true,force:true});
 return true;
}

/** 🔁️ The sets whose commit began and neither finished nor rolled back (a crash): the caller rolls them forward with `commitSetV1` from the blobs of the store, which is idempotent. */
export function openSetsV1(root:string):readonly string[]{
 const open=new Set<string>();
 for(const row of setLedgerV1(root)){const id=row.id as string;if(row.event==="set-applying")open.add(id);else open.delete(id);}
 return [...open];
}

/** 🏷️ Marks the events of one quiet window with their change sets (schema `SetPlanCase`, `SetMark`): `setPlanV1` groups the paths, the id of a set is the hlc of its first member in path order, `size` its members. Events outside every set stay unmarked. Returns new events in the order given. */
export function markSetsV1(events:readonly FleetEventV1[],policy=SET_POLICY_V1):FleetEventV1[]{
 const plan=setPlanV1(events.filter(event=>event.operation==="put"||event.operation==="delete").map(event=>({path:event.path,bytes:event.bytes??0})),policy),by=new Map(events.map(event=>[event.path,event]));
 const mark=new Map<string,{id:string;size:number}>();
 for(const set of plan.sets){const id=by.get(set[0]!)!.hlc;for(const path of set)mark.set(path,{id,size:set.length});}
 return events.map(event=>mark.has(event.path)?{...event,set:mark.get(event.path)!}:event);
}

const openSetFile=(storeRoot:string,originId:string):string=>join(storeRoot,"v1","origins",originId,"open-set.json");

/** 🧳️ The record of the set `originId` publishes in more than one batch, when one is there and readable. */
export function readOpenSetV1(storeRoot:string,originId:string):OpenSetV1|undefined{
 try{return JSON.parse(readFileSync(openSetFile(storeRoot,originId),"utf8")) as OpenSetV1;}catch{return undefined;}
}

function writeOpenSetV1(storeRoot:string,originId:string,record:OpenSetV1):void{
 const file=openSetFile(storeRoot,originId),temporary=`${file}.${process.pid}.tmp`;
 mkdirSync(dirname(file),{recursive:true});
 writeFileSync(temporary,JSON.stringify(record));
 renameSync(temporary,file);
}

/** 🧳️ Appends one batch under the record of its set: the record names the batch before `append` makes it visible, and is marked complete once nothing is left to look at. */
export async function keepOpenSetV1<T>(storeRoot:string,originId:string,events:readonly FleetEventV1[],waiting:readonly string[],held:readonly string[],differs:(path:string)=>boolean,append:()=>Promise<T>):Promise<T|undefined>{
 const record=openSetRecordV1(readOpenSetV1(storeRoot,originId),events.map(event=>[event.hlc,event.path] as const),waiting,held,differs);
 if(record!==undefined)writeOpenSetV1(storeRoot,originId,record);
 const appended=events.length>0?await append():undefined;
 if(record!==undefined&&record.planned.length===0)writeOpenSetV1(storeRoot,originId,{...record,complete:true});
 return appended;
}

const releasedFile=(worktree:string):string=>join(worktree,".cache","f","released-sets.jsonl");

/** 🔓️ How many members of the set `id` of `originId` a person released by hand on this machine. */
export function releasedOfSetV1(worktree:string,originId:string,id:string):number{
 if(!existsSync(releasedFile(worktree)))return 0;
 return readFileSync(releasedFile(worktree),"utf8").split("\n").filter(line=>line!=="").map(line=>JSON.parse(line) as {origin:string;id:string;count:number}).filter(row=>row.origin===originId&&row.id===id).reduce((most,row)=>Math.max(most,row.count),0);
}

/** 🔓️ Releases the first `count` members of an incomplete set on this machine. */
export function releaseSetV1(worktree:string,originId:string,id:string,count:number,nowMs:number):void{
 mkdirSync(dirname(releasedFile(worktree)),{recursive:true});
 appendFileSync(releasedFile(worktree),`${JSON.stringify({version:1,origin:originId,id,count,atMs:nowMs})}\n`);
}

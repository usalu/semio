/** 🧩️ A change group: the files of one change leave a machine as one set of the replica, or not at all. The running daemons do not publish a path that has a held row in the conflict log, so a group holds its paths, writes them,
 * releases them together and drops one hint. The group log `.cache/f/groups/events.jsonl` is written before anything is held or written, so a crash at any step is finished or restored by whoever comes next.
 * @see ./🧬️schema/🔣️.json `GroupEvent` */
import {createHash} from "node:crypto";
import {appendFileSync,chmodSync,closeSync,existsSync,fstatSync,fsyncSync,lstatSync,mkdirSync,openSync,readFileSync,readSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {appendConflictEventsV1,compactConflictEventsV1,foreignConflictsV1,openConflictsV1,repairTornRowsV1} from "../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import schema from "./🧬️schema/🔣️.json";
import texts from "./📖️texts/🔣️.json";

export const CHANGE_GROUP_POLICY_V1=Object.freeze(schema.definitions.ChangeGroupPolicy.const);
export const CHANGE_GROUP_REASON_V1="change-group";

export type GroupMemberV1=Readonly<{path:string;after:Uint8Array|null;executable?:boolean}>;
export type GroupRowV1=Readonly<{path:string;before:string|null;after:string|null}>;
export type GroupProblemV1=Readonly<{path:string;reason:string}>;
export type GroupEventV1=Readonly<{version:1;event:"group-opened"|"group-checked"|"group-released"|"group-restored"|"group-waiting";group:string;atMs:number;author?:string;pid?:number;deadlineMs?:number;members?:readonly GroupRowV1[];guard?:boolean;reason?:string;problems?:readonly GroupProblemV1[]}>;
export type OpenGroupV1=Readonly<{group:string;openedMs:number;deadlineMs:number;pid:number;checked:boolean;guard:boolean;members:readonly GroupRowV1[]}>;
export type GroupTextKeyV1=keyof typeof texts;

/** 🗣️ One text of the change groups with its placeholders filled, in English and German. */
export function groupTextV1(key:GroupTextKeyV1,values:Readonly<Record<string,string|number>>={}):Readonly<{en:string;de:string}>{
 const fill=(text:string):string=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??`{${name}}`));
 return {en:fill(texts[key].en),de:fill(texts[key].de)};
}

/** 🚫️ A group that is refused before anything is touched. */
export class GroupRefusalV1 extends Error{
 readonly key:GroupTextKeyV1;
 readonly values:Readonly<Record<string,string|number>>;
 constructor(key:GroupTextKeyV1,values:Readonly<Record<string,string|number>>={}){super(groupTextV1(key,values).en);this.key=key;this.values=values;}
}

export const groupHashV1=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");
const folderOf=(root:string):string=>join(root,".cache","f","groups");
const logOf=(root:string):string=>join(folderOf(root),"events.jsonl");
const savedOf=(root:string,group:string,side:"before"|"after",index:number):string=>join(folderOf(root),group,side,String(index));

/** 🪞️ The bytes of a live file, `null` when it is no file. Read through the raw descriptor calls: inside `repo land` the loader answers `readFileSync` of the sealed image's files with captured bytes. */
export function liveBytesV1(root:string,path:string):Uint8Array|null{
 let descriptor:number;
 try{if(!lstatSync(join(root,path)).isFile())return null;descriptor=openSync(join(root,path),"r");}catch(error){if(["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))return null;throw error;}
 try{
  const buffer=Buffer.allocUnsafe(fstatSync(descriptor).size);
  let filled=0;
  while(filled<buffer.length){const count=readSync(descriptor,buffer,filled,buffer.length-filled,filled);if(count===0)break;filled+=count;}
  return buffer.subarray(0,filled);
 }finally{closeSync(descriptor);}
}
const liveHashV1=(root:string,path:string):string|null=>{const bytes=liveBytesV1(root,path);return bytes===null?null:groupHashV1(bytes);};

function writeWholeV1(root:string,path:string,bytes:Uint8Array,executable:boolean):void{
 const target=join(root,path),temporary=join(dirname(target),`.group-${process.pid}.tmp`);
 mkdirSync(dirname(target),{recursive:true});writeFileSync(temporary,bytes);
 if(executable&&process.platform!=="win32")chmodSync(temporary,0o755);
 renameSync(temporary,target);
}

function durableV1(file:string,text:string,append:boolean):void{
 mkdirSync(dirname(file),{recursive:true});
 const handle=openSync(file,append?"a":"w");
 try{appendFileSync(handle,text);fsyncSync(handle);}finally{closeSync(handle);}
}

export const appendGroupEventV1=(root:string,event:Omit<GroupEventV1,"version">):void=>durableV1(logOf(root),`${JSON.stringify({version:1,...event})}\n`,true);

export function groupEventsV1(root:string):readonly GroupEventV1[]{
 if(!existsSync(logOf(root)))return [];
 return readFileSync(logOf(root),"utf8").split("\n").flatMap(line=>{try{return line===""?[]:[JSON.parse(line) as GroupEventV1];}catch{return [];}});
}

/** 📚️ The groups that hold paths now: opened and neither released nor restored (the fold of the group log). */
export function openGroupsV1(events:readonly GroupEventV1[]):readonly OpenGroupV1[]{
 const open=new Map<string,OpenGroupV1>();
 for(const event of events){
  if(event.event==="group-opened")open.set(event.group,{group:event.group,openedMs:event.atMs,deadlineMs:event.deadlineMs!,pid:event.pid!,checked:false,guard:event.guard===true,members:event.members!});
  else if(event.event==="group-checked"){const row=open.get(event.group);if(row!==undefined)open.set(event.group,{...row,checked:true});}
  else if(event.event!=="group-waiting")open.delete(event.group);
 }
 return [...open.values()];
}

/** 🔁️ Writes the rows of one side in one write and confirms that the log folds to them: a row another writer tore apart is written again. */
function rowsV1(root:string,group:OpenGroupV1,event:"conflict-detected"|"conflict-resolved",atMs:number,step:(name:string)=>void):void{
 const held=event==="conflict-detected";
 let pending=group.members;
 for(let attempt=0;pending.length>0;attempt++){
  if(attempt===CHANGE_GROUP_POLICY_V1.rowAttempts)throw new GroupRefusalV1("logUnwritable",{path:pending[0]!.path});
  appendConflictEventsV1(root,pending.map(row=>({event,path:row.path,hlc:group.group,sha256:row.after??"0".repeat(64),base:row.before,local:null,reason:CHANGE_GROUP_REASON_V1,held:true,atMs})));
  step(held?"held":"freed");
  const open=openConflictsV1(root);
  pending=pending.filter(row=>held?open.get(row.path)?.hlc!==group.group:open.get(row.path)?.hlc===group.group);
 }
}

/** 🩹️ Holds again every member of an open group whose hold another row displaced (the apply side writes rows of its own for the same path). Reads the group log under the lock: a release frees its rows before it records itself, and a group read in that window would be held again for ever. */
export const reassertGroupsV1=(root:string,atMs:number=Date.now()):number=>openGroupsV1(groupEventsV1(root)).length===0?0:lockedV1(root,()=>reassertLockedV1(root,atMs));
function reassertLockedV1(root:string,atMs:number):number{
 let repaired=0;
 for(const group of openGroupsV1(groupEventsV1(root))){
  const open=openConflictsV1(root),lost=group.members.filter(row=>{const top=open.get(row.path);return group.guard&&top!==undefined&&top.reason!==CHANGE_GROUP_REASON_V1?false:top?.held!==true;});
  if(lost.length===0)continue;
  rowsV1(root,{...group,members:lost},"conflict-detected",atMs,()=>{});repaired+=lost.length;
 }
 return repaired;
}

const lockedRoots=new Set<string>();
/** 🔐️ Runs `body` alone among the group writers of this worktree; a writer that already holds the lock runs it at once, the lock of a dead process is taken over. */
function lockedV1<T>(root:string,body:()=>T,patienceMilliseconds:number=CHANGE_GROUP_POLICY_V1.lockMilliseconds):T{
 if(lockedRoots.has(root))return body();
 const file=join(folderOf(root),"lock"),end=Date.now()+patienceMilliseconds;
 mkdirSync(folderOf(root),{recursive:true});
 for(;;){
  try{writeFileSync(file,String(process.pid),{flag:"wx"});break;}
  catch(error){
   if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;
   let owner=0;try{owner=Number(readFileSync(file,"utf8"));}catch{}
   if(owner>0&&!aliveV1(owner))rmSync(file,{force:true});
   else if(Date.now()>end)throw new GroupRefusalV1("locked",{pid:owner});
   else Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,10);
  }
 }
 lockedRoots.add(root);
 try{return body();}finally{lockedRoots.delete(root);rmSync(file,{force:true});}
}

/** 📮️ One hint file names every path at once, so the daemon takes them into the same publish round. */
function hintV1(root:string,group:string,paths:readonly string[]):void{
 const folder=join(root,".cache","f","hints"),staged=join(folder,`.${group}`);
 mkdirSync(folder,{recursive:true});writeFileSync(staged,paths.join("\n"));renameSync(staged,join(folder,`${group}.hint`));
}

export function refuseGroupV1(root:string,paths:readonly string[],bytes:number,events:readonly GroupEventV1[]=groupEventsV1(root)):void{
 const {maximumMembers,maximumBytes}=CHANGE_GROUP_POLICY_V1;
 if(paths.length===0)throw new GroupRefusalV1("empty");
 if(paths.length>maximumMembers)throw new GroupRefusalV1("tooMany",{count:paths.length,maximum:maximumMembers});
 if(bytes>maximumBytes)throw new GroupRefusalV1("tooLarge",{bytes,maximum:maximumBytes});
 if(new Set(paths).size!==paths.length)throw new GroupRefusalV1("twice");
 for(const path of paths){
  const parts=path.split("/");
  if(path.includes("\n")||path.includes("\\")||parts.some(part=>part===""||part==="."||part==="..")||parts[0]===".git"||parts[0]===".cache")throw new GroupRefusalV1("notShared",{path});
 }
 const held=new Map(openGroupsV1(events).filter(group=>!group.guard).flatMap(group=>group.members.map(member=>[member.path,group.group] as const)));
 for(const path of paths)if(held.has(path))throw new GroupRefusalV1("heldByGroup",{path,group:held.get(path)!});
 const conflicts=openConflictsV1(root);
 for(const path of paths)if(conflicts.get(path)?.held===true&&conflicts.get(path)!.reason!==CHANGE_GROUP_REASON_V1)throw new GroupRefusalV1("inConflict",{path});
}

export type GroupClockV1=Readonly<{now?:()=>number;pid?:number;step?:(name:string)=>void}>;
export type OpenOptionsV1=GroupClockV1&Readonly<{group?:string;author:string;holdMilliseconds?:number;guard?:boolean}>;

/** 🔒️ Records the intent, saves both versions of every member and holds all paths. From here on nothing of the group leaves until `releaseGroupV1`. */
export const openGroupV1=(root:string,members:readonly GroupMemberV1[],options:OpenOptionsV1):OpenGroupV1=>lockedV1(root,()=>openLockedV1(root,members,options));
function openLockedV1(root:string,members:readonly GroupMemberV1[],options:OpenOptionsV1):OpenGroupV1{
 const now=(options.now??Date.now)(),group=options.group??`group-${now}-${Math.random().toString(36).slice(2,8)}`,step=options.step??(()=>{});
 refuseGroupV1(root,members.map(member=>member.path),members.reduce((sum,member)=>sum+(member.after?.length??0),0));
 const paths=new Set(members.map(member=>member.path));
 for(const guard of openGroupsV1(groupEventsV1(root)))if(guard.guard&&guard.members.some(row=>paths.has(row.path)))releaseGroupV1(root,guard,"group-released","taken-over",options);
 const rows=members.map((member,index)=>{
  const before=liveBytesV1(root,member.path);
  if(before!==null){mkdirSync(dirname(savedOf(root,group,"before",index)),{recursive:true});writeFileSync(savedOf(root,group,"before",index),before);}
  if(member.after!==null){mkdirSync(dirname(savedOf(root,group,"after",index)),{recursive:true});writeFileSync(savedOf(root,group,"after",index),member.after);}
  return {path:member.path,before:before===null?null:groupHashV1(before),after:member.after===null?null:groupHashV1(member.after)};
 });
 const open={group,openedMs:now,deadlineMs:now+(options.holdMilliseconds??CHANGE_GROUP_POLICY_V1.holdMilliseconds),pid:options.pid??process.pid,checked:false,guard:false,members:rows};
 step("saved");
 appendGroupEventV1(root,{event:"group-opened",group,atMs:now,author:options.author,pid:open.pid,deadlineMs:open.deadlineMs,members:rows});
 step("opened");
 rowsV1(root,open,"conflict-detected",now,step);
 return open;
}

/** 🧹️ Frees the holds of groups that the log records as released or restored: nobody else ever resolves them, so their paths would never be published. Returns the freed paths and hints them. */
export function freeOrphanHoldsV1(root:string,atMs:number=Date.now()):readonly string[]{
 const orphans=()=>{
  const held=[...openConflictsV1(root).values()].filter(row=>row.held&&row.reason===CHANGE_GROUP_REASON_V1);
  if(held.length===0)return [];
  const events=groupEventsV1(root),open=new Set(openGroupsV1(events).map(group=>group.group)),closed=new Set(events.filter(event=>event.event==="group-released"||event.event==="group-restored").map(event=>event.group));
  return held.filter(row=>closed.has(row.hlc)&&!open.has(row.hlc));
 };
 if(orphans().length===0)return [];
 return lockedV1(root,()=>{
  const rows=orphans();
  if(rows.length===0)return [];
  appendConflictEventsV1(root,rows.map(row=>({...row,event:"conflict-resolved" as const,atMs})));
  hintV1(root,`orphans-${atMs}`,rows.map(row=>row.path));
  return rows.map(row=>row.path);
 });
}

/** 🔓️ Releases every path, removes what the group deletes and hints all paths in one file. `restored` marks a group whose files are back to what they were. */
export const releaseGroupV1=(root:string,group:OpenGroupV1,outcome:"group-released"|"group-restored",reason="",clock:GroupClockV1={}):void=>lockedV1(root,()=>releaseLockedV1(root,group,outcome,reason,clock),CHANGE_GROUP_POLICY_V1.holdMilliseconds);
function releaseLockedV1(root:string,group:OpenGroupV1,outcome:"group-released"|"group-restored",reason:string,clock:GroupClockV1):void{
 const now=(clock.now??Date.now)(),step=clock.step??(()=>{});
 repairTornRowsV1(root);
 rowsV1(root,group,"conflict-resolved",now,step);
 const paths=new Set(group.members.map(row=>row.path)),current=openConflictsV1(root),displaced=[...foreignConflictsV1(root,CHANGE_GROUP_REASON_V1).values()].filter(row=>paths.has(row.path)&&current.get(row.path)?.hlc!==row.hlc);
 if(displaced.length>0)appendConflictEventsV1(root,displaced);
 if(outcome==="group-released"&&!group.guard)for(const row of group.members)if(row.after===null&&liveHashV1(root,row.path)===row.before){rmSync(join(root,row.path),{force:true});step(`deleted:${row.path}`);}
 hintV1(root,group.group,group.members.map(row=>row.path));
 step("hinted");
 appendGroupEventV1(root,{event:outcome,group:group.group,atMs:now,reason});
 compactConflictEventsV1(root,CHANGE_GROUP_REASON_V1,{quietMilliseconds:CHANGE_GROUP_POLICY_V1.compactQuietMilliseconds,minimumBytes:CHANGE_GROUP_POLICY_V1.compactMinimumBytes,now});
 rmSync(join(folderOf(root),group.group),{recursive:true,force:true});
}

/** ↩️ Puts every member that still holds the group's version back to what it was; a member someone else changed is left as it is and returned. */
export function restoreGroupV1(root:string,group:OpenGroupV1,reason:string,clock:GroupClockV1={}):readonly string[]{
 const left:string[]=[];
 group.members.forEach((row,index)=>{
  const live=liveHashV1(root,row.path);
  if(live===row.before)return;
  if(live!==row.after){left.push(row.path);return;}
  if(row.before===null)rmSync(join(root,row.path),{force:true});
  else writeWholeV1(root,row.path,readFileSync(savedOf(root,group.group,"before",index)),false);
 });
 releaseGroupV1(root,group,"group-restored",reason,clock);
 return left;
}

/** 🛡️ Holds paths as they are, without touching a file: what the guard does with an incomplete change and `change begin` with a change still to be made. Naming an open group again adds paths to it.
 * Whoever ends such a hold only releases it, nothing is ever restored. A group of pid 0 belongs to no process and ends by its author or its deadline. */
export const holdPathsV1=(root:string,paths:readonly string[],options:OpenOptionsV1):OpenGroupV1=>lockedV1(root,()=>holdLockedV1(root,paths,options));
function holdLockedV1(root:string,paths:readonly string[],options:OpenOptionsV1):OpenGroupV1{
 const now=(options.now??Date.now)(),group=options.group??`guard-${now}-${Math.random().toString(36).slice(2,8)}`,step=options.step??(()=>{});
 const prior=options.group===undefined?undefined:openGroupsV1(groupEventsV1(root)).find(open=>open.group===options.group);
 refuseGroupV1(root,paths,0);
 if((prior?.members.length??0)+paths.length>CHANGE_GROUP_POLICY_V1.maximumMembers)throw new GroupRefusalV1("tooMany",{count:prior!.members.length+paths.length,maximum:CHANGE_GROUP_POLICY_V1.maximumMembers});
 const conflicts=openConflictsV1(root);
 for(const path of paths)if(conflicts.has(path)&&conflicts.get(path)!.reason!==CHANGE_GROUP_REASON_V1)throw new GroupRefusalV1("inConflict",{path});
 const rows=paths.map(path=>{const hash=liveHashV1(root,path);return {path,before:hash,after:hash};});
 const open={group,openedMs:prior?.openedMs??now,deadlineMs:prior?.deadlineMs??now+(options.holdMilliseconds??CHANGE_GROUP_POLICY_V1.holdMilliseconds),pid:options.pid??process.pid,checked:true,guard:options.guard!==false,members:[...(prior?.members??[]),...rows]};
 appendGroupEventV1(root,{event:"group-opened",group,atMs:open.openedMs,author:options.author,pid:open.pid,deadlineMs:open.deadlineMs,...(open.guard?{guard:true}:{}),members:open.members});
 appendGroupEventV1(root,{event:"group-checked",group,atMs:now});
 rowsV1(root,{...open,members:rows},"conflict-detected",now,step);
 return open;
}

export type TreeAfterV1=Readonly<{text(path:string):string|undefined}>;
export type GroupCheckV1=(changed:readonly string[],view:TreeAfterV1)=>readonly GroupProblemV1[];
export type PublishOptionsV1=OpenOptionsV1&Readonly<{check?:GroupCheckV1;anyway?:string}>;
export type PublishResultV1=Readonly<{group:string;outcome:"published"|"waiting"|"stopped";problems:readonly GroupProblemV1[]}>;

/** 👓️ The tree as it would be with the group: its members over the live files. */
export function treeAfterV1(root:string,members:readonly GroupMemberV1[]):TreeAfterV1{
 const own=new Map(members.map(member=>[member.path,member.after]));
 return {text:path=>{const bytes=own.has(path)?own.get(path)!:liveBytesV1(root,path);return bytes===null?undefined:new TextDecoder().decode(bytes);}};
}

/** 📦️ Checks the group on the tree it would produce, then writes it and lets it leave as one set. A failed check touches nothing; a member that changed underneath stops the group and restores its own files. */
export function publishGroupV1(root:string,members:readonly GroupMemberV1[],options:PublishOptionsV1):PublishResultV1{
 const now=options.now??Date.now,group=options.group??`group-${now()}-${Math.random().toString(36).slice(2,8)}`,step=options.step??(()=>{});
 const problems=options.check?.(members.map(member=>member.path),treeAfterV1(root,members))??[];
 if(problems.length>0&&options.anyway===undefined){
  appendGroupEventV1(root,{event:"group-waiting",group,atMs:now(),author:options.author,reason:"check",problems});
  return {group,outcome:"waiting",problems};
 }
 const open=openGroupV1(root,members,{...options,group});
 members.forEach((member,index)=>{
  if(member.after===null||liveHashV1(root,member.path)!==open.members[index]!.before)return;
  writeWholeV1(root,member.path,member.after,member.executable===true);step(`written:${member.path}`);
 });
 const moved=open.members.filter(row=>liveHashV1(root,row.path)!==(row.after===null?row.before:row.after)).map(row=>({path:row.path,reason:"changed-underneath"}));
 if(moved.length>0){
  restoreGroupV1(root,open,"changed-underneath",options);
  return {group,outcome:"stopped",problems:moved};
 }
 appendGroupEventV1(root,{event:"group-checked",group,atMs:now(),...(options.anyway===undefined?{}:{reason:options.anyway,problems})});
 step("checked");
 releaseGroupV1(root,open,"group-released",options.anyway??"",options);
 return {group,outcome:"published",problems};
}

/** 🔔️ The one line that tells the agents of this checkout which files the guard or an open change holds, `undefined` when none; reads local files only and never fails its caller. */
export function heldLineV1(root:string,language:"en"|"de"):string|undefined{
 try{
  const paths=openGroupsV1(groupEventsV1(root)).filter(group=>group.guard||group.pid===0).flatMap(group=>group.members.map(row=>row.path));
  return paths.length===0?undefined:groupTextV1("waiting",{count:paths.length,paths:paths.slice(0,3).join(", ")})[language];
 }catch{return undefined;}
}

export type GroupedApplyV1=Readonly<{grouped:boolean;refusal?:Readonly<{en:string;de:string}>}>;

/** 🤝️ Runs a writer that puts the whole change into the tree itself (a landing) so that it leaves as one set. The writer calls `release` right before it deletes, so deletions travel with the files. A change that cannot be a group is written as before and the reason returned. */
export function groupedApplyV1(root:string,members:readonly GroupMemberV1[],options:OpenOptionsV1,apply:(release:()=>void)=>void):GroupedApplyV1{
 let open:OpenGroupV1;
 try{recoverGroupsV1(root,options);open=openGroupV1(root,members,options);}
 catch(error){
  apply(()=>{});
  return {grouped:false,refusal:error instanceof GroupRefusalV1?groupTextV1(error.key,error.values):groupTextV1("guardFailed",{reason:(error as Error).message})};
 }
 let released=false;
 const release=(reason:string):void=>{
  if(released)return;released=true;
  releaseGroupV1(root,{...open,members:open.members.map(row=>row.after===null?{...row,before:null}:row)},"group-released",reason,options);
 };
 try{apply(()=>{appendGroupEventV1(root,{event:"group-checked",group:open.group,atMs:(options.now??Date.now)()});release("");});release("");}
 catch(error){release("writer-failed");throw error;}
 return {grouped:true};
}

export type RecoveryV1=Readonly<{group:string;action:"finished"|"restored";left:readonly string[]}>;

const aliveV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};

/** 🩹️ Ends every group whose owner is gone or whose hold time is over: a checked group is finished, any other one is restored. Needs neither the owner nor the guard: the guard, the spool role and every group command call it. */
export function recoverGroupsV1(root:string,clock:GroupClockV1&Readonly<{alive?:(pid:number)=>boolean}>={}):readonly RecoveryV1[]{
 repairTornRowsV1(root);
 freeOrphanHoldsV1(root,(clock.now??Date.now)());
 if(openGroupsV1(groupEventsV1(root)).length===0)return [];
 const now=(clock.now??Date.now)(),alive=clock.alive??aliveV1;
 return lockedV1(root,()=>openGroupsV1(groupEventsV1(root)).filter(group=>group.pid!==0&&!alive(group.pid)||now>=group.deadlineMs).map(group=>{
  if(!group.checked)return {group:group.group,action:"restored" as const,left:restoreGroupV1(root,group,"interrupted",clock)};
  releaseGroupV1(root,group,"group-released",group.guard?"expired":"recovered",clock);
  return {group:group.group,action:"finished" as const,left:[]};
 }));
}

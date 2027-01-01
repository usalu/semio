/** 🧩️ A change group: the files of one change leave a machine as one set of the replica, or not at all. The running daemons do not publish a path that has a held row in the conflict log, so a group holds its paths, writes them,
 * releases them together and drops one hint. The group log `.cache/f/groups/events.jsonl` is written before anything is held or written, so a crash at any step is finished or restored by whoever comes next.
 * @see ./🧬️schema/🔣️.json `GroupEvent` */
import {createHash} from "node:crypto";
import {appendFileSync,chmodSync,closeSync,existsSync,fstatSync,fsyncSync,lstatSync,mkdirSync,openSync,readFileSync,readSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {appendConflictEventsV1,compactConflictEventsV1,foreignConflictsV1,openConflictsV1,repairTornRowsV1} from "../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import type {CompileStateV1} from "./🚦️gate/🚪️release/🟦️.ts";
import type {ToolStateV1} from "./🧰️tool-gate/🟦️.ts";
import schema from "./🧬️schema/🔣️.json";
import own from "./📖️texts/🔣️.json";
import gateTexts from "./🚦️gate/📖️texts/🔣️.json";

const gate=gateTexts.messages,texts={...own,guardCompileHeld:gate.guardCompileHeld,changeCompile:gate.changeCompile,changeLockUnfit:gate.changeLockUnfit,guardLockUnfit:gate.guardLockUnfit,changeCompileOpen:gate.changeCompileOpen};

export const CHANGE_GROUP_POLICY_V1=Object.freeze(schema.definitions.ChangeGroupPolicy.const);
export const CHANGE_GROUP_REASON_V1="change-group";

export type GroupMemberV1=Readonly<{path:string;after:Uint8Array|null;executable?:boolean}>;
export type GroupRowV1=Readonly<{path:string;before:string|null;after:string|null}>;
export type GroupProblemV1=Readonly<{path:string;reason:string}>;
export type GroupHeldReasonV1="missing"|"compile"|"types"|"base-moved"|"tool"|"check-unavailable";
export type GroupHowV1="passed"|"unchecked"|"by-hand";
export type GroupStateV1="open"|"checking"|"held"|"released"|"reverted";
export type GroupEventV1=Readonly<{version:1;event:"group-opened"|"group-checking"|"group-checked"|"group-held"|"group-noticed"|"group-released"|"group-restored"|"group-absorbed"|"group-waiting";group:string;atMs:number;author?:string;pid?:number;deadlineMs?:number;members?:readonly GroupRowV1[];guard?:boolean;hold?:boolean;how?:GroupHowV1;held?:GroupHeldReasonV1;reason?:string;problems?:readonly GroupProblemV1[]}>;
export type OpenGroupV1=Readonly<{group:string;openedMs:number;deadlineMs:number;pid:number;checked:boolean;guard:boolean;hold:boolean;author:string;state:GroupStateV1;held?:GroupHeldReasonV1;heldSinceMs?:number;noticed:boolean;missing:readonly GroupProblemV1[];stale:readonly GroupProblemV1[];problems:readonly GroupProblemV1[];tool?:readonly GroupProblemV1[];broken?:readonly GroupProblemV1[];members:readonly GroupRowV1[]}>;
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

export const appendGroupEventV1=(root:string,...events:readonly Omit<GroupEventV1,"version">[]):void=>durableV1(logOf(root),events.map(event=>`${JSON.stringify({version:1,...event})}\n`).join(""),true);

const parsedLogs=new Map<string,{inode:number;bytes:number;events:readonly GroupEventV1[]}>();
/** 📖️ The events of the group log. The log only grows, so a process parses what was appended since it looked last. */
export function groupEventsV1(root:string):readonly GroupEventV1[]{
 const file=logOf(root);
 if(!existsSync(file))return [];
 const{ino,size}=statSync(file),prior=parsedLogs.get(file),known=prior!==undefined&&prior.inode===ino&&prior.bytes<=size?prior:{inode:ino,bytes:0,events:[]};
 if(size===known.bytes)return known.events;
 const buffer=Buffer.allocUnsafe(size-known.bytes),descriptor=openSync(file,"r");
 let filled=0;
 try{while(filled<buffer.length){const count=readSync(descriptor,buffer,filled,buffer.length-filled,known.bytes+filled);if(count===0)break;filled+=count;}}finally{closeSync(descriptor);}
 const end=buffer.subarray(0,filled).lastIndexOf(10)+1,added=buffer.toString("utf8",0,end).split("\n").flatMap(line=>{try{return line===""?[]:[JSON.parse(line) as GroupEventV1];}catch{return [];}});
 const events=added.length===0?known.events:[...known.events,...added];
 parsedLogs.set(file,{inode:ino,bytes:known.bytes+end,events});
 return events;
}

/** 🔏️ Whether a set may leave this way: a set whose last closure result lacks something, that is written on a version that is not current, that the tool check has not passed or that the compile gate found broken, leaves only by hand. An unchecked release frees from a compile gate without verdict, never from these. */
export const releasableV1=(group:Readonly<{missing:readonly GroupProblemV1[];stale:readonly GroupProblemV1[];tool?:readonly GroupProblemV1[];broken?:readonly GroupProblemV1[]}>,how:GroupHowV1|undefined):boolean=>how==="by-hand"||group.missing.length===0&&group.stale.length===0&&(group.tool?.length??0)===0&&(group.broken?.length??0)===0;

/** 🗂️ The fold of the group log; `left` hears of every release it applies. */
function foldV1(events:readonly GroupEventV1[],left?:(event:GroupEventV1)=>void):readonly OpenGroupV1[]{
 const open=new Map<string,OpenGroupV1>();
 for(const event of events){
  const row=open.get(event.group);
  if(event.event==="group-opened")open.set(event.group,{openedMs:event.atMs,checked:false,noticed:false,state:"open",missing:[],stale:[],problems:[],...row,group:event.group,deadlineMs:event.deadlineMs!,pid:event.pid!,guard:event.guard===true,hold:event.guard===true||event.hold===true,author:event.author!,members:event.members!,...(row===undefined?{}:{checked:false,state:row.state==="held"?"held" as const:"open" as const})});
  else if(row===undefined||event.event==="group-waiting")continue;
  else if(event.event==="group-checking")open.set(event.group,{...row,checked:false,state:"checking"});
  else if(event.event==="group-checked"){const{held:_,heldSinceMs:__,...rest}=row;open.set(event.group,{...rest,checked:true,noticed:false,state:"open",missing:[],stale:[],problems:[],tool:[],broken:[]});}
  else if(event.event==="group-held"){const problems=event.problems??[];open.set(event.group,{...row,checked:false,state:"held",held:event.held!,heldSinceMs:row.heldSinceMs??event.atMs,problems,...(event.held==="missing"?{missing:problems}:{}),...(event.held==="base-moved"?{stale:problems}:{}),...(event.held==="tool"||event.held==="check-unavailable"?{tool:problems}:{}),...(event.held==="compile"||event.held==="types"?{broken:problems}:{})});}
  else if(event.event==="group-noticed")open.set(event.group,{...row,noticed:true});
  else if(event.event!=="group-released"||releasableV1(row,event.how)){open.delete(event.group);if(event.event==="group-released")left?.(event);}
 }
 return [...open.values()];
}

/** 📚️ The groups that hold paths now: opened and not yet released, reverted or absorbed. A release the set may not have is not applied. */
export const openGroupsV1=(events:readonly GroupEventV1[]):readonly OpenGroupV1[]=>foldV1(events);

export type ReleaseCountV1=Readonly<{day:string;passed:number;unchecked:number;byHand:number;uncheckedShare:number}>;

/** 🧮️ How the sets of each day (UTC) left: the releases that the fold applied, and the share of them that no compile check saw. */
export function releaseCountsV1(events:readonly GroupEventV1[]):readonly ReleaseCountV1[]{
 const days=new Map<string,{passed:number;unchecked:number;byHand:number}>();
 foldV1(events,event=>{
  if(event.how===undefined)return;
  const day=new Date(event.atMs).toISOString().slice(0,10),row=days.get(day)??days.set(day,{passed:0,unchecked:0,byHand:0}).get(day)!;
  row[event.how==="by-hand"?"byHand":event.how]++;
 });
 return [...days].sort(([left],[right])=>left<right?-1:1).map(([day,row])=>({day,...row,uncheckedShare:row.unchecked/(row.passed+row.unchecked+row.byHand)}));
}

const LIBRARY=CHANGE_GROUP_POLICY_V1.libraryRoot;
/** ⏳️ How long a set has to be left alone before it goes: longer when it touches the repo library, whose every change restarts tools on the fleet. */
export const quietMillisecondsV1=(members:readonly string[]):number=>members.some(path=>path.startsWith(LIBRARY))?CHANGE_GROUP_POLICY_V1.libraryQuietMilliseconds:CHANGE_GROUP_POLICY_V1.quietMilliseconds;

/** 🔁️ Writes the rows of one side in one write and confirms that the log folds to them: a row another writer tore apart is written again. */
function rowsV1(root:string,groups:OpenGroupV1|readonly OpenGroupV1[],event:"conflict-detected"|"conflict-resolved",atMs:number,step:(name:string)=>void):void{
 const held=event==="conflict-detected";
 let pending=(Array.isArray(groups)?groups as readonly OpenGroupV1[]:[groups as OpenGroupV1]).flatMap(group=>group.members.map(row=>({...row,group:group.group})));
 for(let attempt=0;pending.length>0;attempt++){
  if(attempt===CHANGE_GROUP_POLICY_V1.rowAttempts)throw new GroupRefusalV1("logUnwritable",{path:pending[0]!.path});
  appendConflictEventsV1(root,pending.map(row=>({event,path:row.path,hlc:row.group,sha256:row.after??"0".repeat(64),base:row.before,local:null,reason:CHANGE_GROUP_REASON_V1,held:true,atMs})));
  step(held?"held":"freed");
  const open=openConflictsV1(root);
  pending=pending.filter(row=>held?open.get(row.path)?.hlc!==row.group:open.get(row.path)?.hlc===row.group);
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

/** 🪶️ Lets members of a held set go that are no edits of this machine: their holds end, they are hinted, and the set keeps the others. */
export const dropMembersV1=(root:string,group:OpenGroupV1,paths:ReadonlySet<string>,atMs:number):void=>lockedV1(root,()=>{
 const members=group.members.filter(row=>paths.has(row.path));
 if(members.length===0)return;
 repairTornRowsV1(root);
 rowsV1(root,{...group,members},"conflict-resolved",atMs,()=>{});
 hintV1(root,`${group.group}-received-${atMs}`,members.map(row=>row.path));
 shrinkGroupV1(root,group,paths,"received",atMs);
});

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

/** 🕰️ The clock and process of a group writer; `mayLeave` is the port every release of a held set passes (the compile gate), by hand excepted: `false` keeps the set, an object says how it is counted. */
export type GroupClockV1=Readonly<{now?:()=>number;pid?:number;step?:(name:string)=>void;mayLeave?:(group:OpenGroupV1)=>boolean|Readonly<{how:GroupHowV1;reason:string}>}>;
export type OpenOptionsV1=GroupClockV1&Readonly<{group?:string;author:string;holdMilliseconds?:number;guard?:boolean}>;
export type ReleaseV1=Readonly<{how?:GroupHowV1;reason?:string}>;

/** 🔒️ Records the intent, saves both versions of every member and holds all paths. From here on nothing of the group leaves until `releaseGroupV1`. */
export const openGroupV1=(root:string,members:readonly GroupMemberV1[],options:OpenOptionsV1):OpenGroupV1=>lockedV1(root,()=>openLockedV1(root,members,options));
function openLockedV1(root:string,members:readonly GroupMemberV1[],options:OpenOptionsV1):OpenGroupV1{
 const now=(options.now??Date.now)(),group=options.group??`group-${now}-${Math.random().toString(36).slice(2,8)}`,step=options.step??(()=>{});
 refuseGroupV1(root,members.map(member=>member.path),members.reduce((sum,member)=>sum+(member.after?.length??0),0));
 const rows=members.map((member,index)=>{
  const before=liveBytesV1(root,member.path);
  if(before!==null){mkdirSync(dirname(savedOf(root,group,"before",index)),{recursive:true});writeFileSync(savedOf(root,group,"before",index),before);}
  if(member.after!==null){mkdirSync(dirname(savedOf(root,group,"after",index)),{recursive:true});writeFileSync(savedOf(root,group,"after",index),member.after);}
  return {path:member.path,before:before===null?null:groupHashV1(before),after:member.after===null?null:groupHashV1(member.after)};
 });
 const open:OpenGroupV1={group,openedMs:now,deadlineMs:now+(options.holdMilliseconds??CHANGE_GROUP_POLICY_V1.holdMilliseconds),pid:options.pid??process.pid,checked:false,guard:false,hold:false,author:options.author,state:"open",noticed:false,missing:[],stale:[],problems:[],members:rows};
 step("saved");
 appendGroupEventV1(root,{event:"group-opened",group,atMs:now,author:options.author,pid:open.pid,deadlineMs:open.deadlineMs,members:rows});
 step("opened");
 rowsV1(root,open,"conflict-detected",now,step);
 return open;
}

/** 🗄️ Keeps the bytes a held member has now under its group, one copy per content, so an incoming version that displaces them loses nothing. Returns their hash. */
export function saveGroupContentV1(root:string,group:string,path:string,bytes:Uint8Array):string{
 const hash=groupHashV1(bytes),file=join(folderOf(root),group,"content",hash);
 if(!existsSync(file)){mkdirSync(dirname(file),{recursive:true});writeFileSync(file,bytes);}
 if(groupContentV1(root,group).get(path)!==hash)durableV1(join(folderOf(root),group,"content.jsonl"),`${JSON.stringify({path,sha256:hash})}\n`,true);
 return hash;
}

/** 🙅️ Takes a content out of what is kept as this machine's own version of a path: the journals say it was received. */
export const forgetGroupContentV1=(root:string,group:string,path:string,sha256:string):void=>durableV1(join(folderOf(root),group,"content.jsonl"),`${JSON.stringify({path,sha256,received:true})}\n`,true);

/** 🧾️ Every own content a group keeps, per path and oldest first; a content the journals say was received is not this machine's own. */
function ownContentsV1(root:string,group:string):ReadonlyMap<string,readonly string[]>{
 const file=join(folderOf(root),group,"content.jsonl"),saved=new Map<string,string[]>();
 if(existsSync(file))for(const line of readFileSync(file,"utf8").split("\n"))try{
  const row=JSON.parse(line) as {path:string;sha256:string;received?:boolean},others=(saved.get(row.path)??[]).filter(hash=>hash!==row.sha256);
  saved.set(row.path,row.received===true?others:[...others,row.sha256]);
 }catch{}
 return new Map([...saved].filter(([,hashes])=>hashes.length>0));
}

/** 🗂️ The kept content of a group: per path the own hash it was saved with last. */
export const groupContentV1=(root:string,group:string):ReadonlyMap<string,string>=>new Map([...ownContentsV1(root,group)].map(([path,hashes])=>[path,hashes.at(-1)!] as const));

/** 🛟️ An own text that is not in the tree when its group ends: where it is, and whether a copy was made (else the group folder stays). */
export type KeptTextV1=Readonly<{path:string;place:string;copied:boolean}>;

/** 📍️ The own texts a finished group left outside the tree. */
export function keptTextsV1(root:string,group:string):readonly KeptTextV1[]{
 try{return JSON.parse(readFileSync(join(folderOf(root),"kept",group,"texts.json"),"utf8")) as KeptTextV1[];}catch{return [];}
}

/** 🧺️ Removes the group folder only when every own content is in the tree or copied to `kept/<group>` and read back: the newest one of a path as that path, an older one with its hash behind the name. What cannot be copied keeps the folder. */
function dropFolderV1(root:string,group:OpenGroupV1):void{
 const folder=join(folderOf(root),group.group),kept=join(folderOf(root),"kept",group.group),place=(path:string):string=>`.cache/f/groups/${path}`,away:KeptTextV1[]=[];
 let safe=true;
 for(const[path,hashes]of ownContentsV1(root,group.group))for(const[at,hash]of hashes.entries()){
  if(liveHashV1(root,path)===hash)continue;
  const newest=at===hashes.length-1,name=newest?path:`${path}.${hash.slice(0,12)}`;
  let copied=false;
  try{
   mkdirSync(dirname(join(kept,name)),{recursive:true});
   writeFileSync(join(kept,name),readFileSync(join(folder,"content",hash)));
   copied=groupHashV1(readFileSync(join(kept,name)))===hash;
  }catch{}
  safe&&=copied;
  if(newest||!copied)away.push({path,copied,place:place(copied?`kept/${group.group}/${name}`:`${group.group}/content/${hash}`)});
 }
 if(away.length>0)try{mkdirSync(kept,{recursive:true});writeFileSync(join(kept,"texts.json"),JSON.stringify(away));}catch{safe=false;}
 if(safe)rmSync(folder,{recursive:true,force:true});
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

/** 🔓️ Releases every path, removes what the group deletes and hints all paths in one file. `restored` marks a group whose files are back to what they were.
 * A set that lacks something or stands on an old version is refused unless it leaves by hand. Members of another held set leave that set with a published group, and stay held by it after a restore.
 * A held set is asked for once more here, directly before its holds end, since somebody may have edited since it was judged: the answer `false` means it stays. */
export const releaseGroupV1=(root:string,group:OpenGroupV1,outcome:"group-released"|"group-restored",release:ReleaseV1={},clock:GroupClockV1={}):boolean=>lockedV1(root,()=>releaseLockedV1(root,group,outcome,release,clock),CHANGE_GROUP_POLICY_V1.holdMilliseconds);
function releaseLockedV1(root:string,group:OpenGroupV1,outcome:"group-released"|"group-restored",release:ReleaseV1,clock:GroupClockV1):boolean{
 const now=(clock.now??Date.now)(),step=clock.step??(()=>{});
 const state=openGroupsV1(groupEventsV1(root)).find(open=>open.group===group.group)??group;
 if(outcome==="group-released"&&!releasableV1(state,release.how))throw new GroupRefusalV1("incomplete",{group:group.group,missing:[...state.missing,...state.stale].map(row=>row.path).join(", ")});
 let how=release;
 if(outcome==="group-released"&&release.how!=="by-hand"&&group.hold&&clock.mayLeave!==undefined){
  const may=clock.mayLeave(state);
  if(may===false)return false;
  if(may!==true)how=may;
 }
 const paths=new Set(group.members.map(row=>row.path)),others=openGroupsV1(groupEventsV1(root)).filter(other=>other.group!==group.group&&other.hold&&other.members.some(row=>paths.has(row.path)));
 const stays=outcome==="group-restored"?others.filter(other=>!releasableV1(other,undefined)):[],staying=new Set(stays.flatMap(other=>other.members.map(row=>row.path)));
 repairTornRowsV1(root);
 for(const other of stays)rowsV1(root,{...other,members:other.members.filter(row=>paths.has(row.path))},"conflict-detected",now,step);
 rowsV1(root,{...group,members:group.members.filter(row=>!staying.has(row.path))},"conflict-resolved",now,step);
 const current=openConflictsV1(root),displaced=[...foreignConflictsV1(root,CHANGE_GROUP_REASON_V1).values()].filter(row=>paths.has(row.path)&&current.get(row.path)?.hlc!==row.hlc);
 if(displaced.length>0)appendConflictEventsV1(root,displaced);
 if(outcome==="group-released"&&!group.hold)for(const row of group.members)if(row.after===null&&liveHashV1(root,row.path)===row.before){rmSync(join(root,row.path),{force:true});step(`deleted:${row.path}`);}
 hintV1(root,group.group,group.members.map(row=>row.path));
 step("hinted");
 appendGroupEventV1(root,{event:outcome,group:group.group,atMs:now,...how});
 if(outcome==="group-released")for(const other of others)shrinkGroupV1(root,other,paths,group.group,now);
 compactConflictEventsV1(root,CHANGE_GROUP_REASON_V1,{quietMilliseconds:CHANGE_GROUP_POLICY_V1.compactQuietMilliseconds,minimumBytes:CHANGE_GROUP_POLICY_V1.compactMinimumBytes,now});
 dropFolderV1(root,group);
 return true;
}

const openedV1=(group:OpenGroupV1,atMs:number):Omit<GroupEventV1,"version">=>({event:"group-opened",group:group.group,atMs,author:group.author,pid:group.pid,deadlineMs:group.deadlineMs,...(group.guard?{guard:true}:group.hold?{hold:true}:{}),members:group.members});

/** ✂️ Takes members out of a held set because another group carries them now; a set with none left is absorbed. */
export function shrinkGroupV1(root:string,group:OpenGroupV1,paths:ReadonlySet<string>,into:string,atMs:number):void{
 const members=group.members.filter(row=>!paths.has(row.path));
 if(members.length===group.members.length)return;
 if(members.length===0){appendGroupEventV1(root,{event:"group-absorbed",group:group.group,atMs,reason:into});dropFolderV1(root,group);return;}
 appendGroupEventV1(root,openedV1({...group,members},atMs));
 if(group.checked)appendGroupEventV1(root,{event:"group-checked",group:group.group,atMs});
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
 releaseGroupV1(root,group,"group-restored",{reason},clock);
 return left;
}

/** 🛡️ Holds paths as they are, without touching a file: what the guard does with an edit and `change begin` with a change still to be made. Naming an open group again adds paths to it, and a new path makes the closure unknown again.
 * Whoever ends such a hold only releases it, nothing is ever restored. A group of pid 0 belongs to no process and ends by its author. */
export const holdPathsV1=(root:string,paths:readonly string[],options:OpenOptionsV1):OpenGroupV1=>lockedV1(root,()=>holdLockedV1(root,[{group:options.group??`guard-${(options.now??Date.now)()}-${Math.random().toString(36).slice(2,8)}`,paths}],options)[0]!);

/** 🗃️ Holds many sets with one write of the conflict log. */
export const holdSetsV1=(root:string,sets:readonly Readonly<{group:string;paths:readonly string[]}>[],options:OpenOptionsV1):readonly OpenGroupV1[]=>sets.length===0?[]:lockedV1(root,()=>holdLockedV1(root,sets,options));
function holdLockedV1(root:string,sets:readonly Readonly<{group:string;paths:readonly string[]}>[],options:OpenOptionsV1):readonly OpenGroupV1[]{
 const now=(options.now??Date.now)(),step=options.step??(()=>{}),events=groupEventsV1(root),open=new Map(openGroupsV1(events).map(group=>[group.group,group])),conflicts=openConflictsV1(root);
 const held=sets.map(set=>{
  const prior=open.get(set.group),total=(prior?.members.length??0)+set.paths.length;
  refuseGroupV1(root,set.paths,0,events);
  if(total>CHANGE_GROUP_POLICY_V1.maximumMembers)throw new GroupRefusalV1("tooMany",{count:total,maximum:CHANGE_GROUP_POLICY_V1.maximumMembers});
  for(const path of set.paths)if(conflicts.has(path)&&conflicts.get(path)!.reason!==CHANGE_GROUP_REASON_V1)throw new GroupRefusalV1("inConflict",{path});
  const rows=set.paths.map(path=>{const bytes=liveBytesV1(root,path),hash=bytes===null?null:saveGroupContentV1(root,set.group,path,bytes);return {path,before:hash,after:hash};});
  const group:OpenGroupV1={missing:[],stale:[],problems:[],noticed:false,state:"open",...prior,group:set.group,openedMs:prior?.openedMs??now,deadlineMs:prior?.deadlineMs??now+(options.holdMilliseconds??CHANGE_GROUP_POLICY_V1.holdMilliseconds),pid:options.pid??process.pid,checked:false,guard:prior?.guard??options.guard!==false,hold:true,author:prior?.author??options.author,members:[...(prior?.members??[]),...rows]};
  appendGroupEventV1(root,openedV1(group,group.openedMs));
  return{group,rows};
 });
 rowsV1(root,held.map(({group,rows})=>({...group,members:rows})),"conflict-detected",now,step);
 return held.map(row=>row.group);
}

/** 🧳️ Records what the closure of a set, the tool check and the compile gate say: complete, or held because it lacks something, stands on an old version, the tools refuse it or could not ask, or it breaks the build. A pending check takes an earlier pass back. One write, so no crash leaves a half judgement. */
export function judgeGroupV1(root:string,group:OpenGroupV1,verdict:Readonly<{missing:readonly GroupProblemV1[];stale?:readonly GroupProblemV1[];tool?:ToolStateV1;compile?:CompileStateV1}>,atMs:number):void{
 const same=(left:readonly GroupProblemV1[],right:readonly GroupProblemV1[]):boolean=>JSON.stringify(left)===JSON.stringify(right),stale=verdict.stale??[],tool=verdict.tool?.problems??[],broken=verdict.compile?.problems??[],of={group:group.group,atMs};
 if(verdict.missing.length===0&&stale.length===0&&tool.length===0&&broken.length===0){
  if(verdict.tool?.state==="pending"||verdict.compile?.state==="pending"){if(group.checked)appendGroupEventV1(root,{event:"group-checking",...of});}
  else if(!group.checked)appendGroupEventV1(root,{event:"group-checked",...of});
  return;
 }
 if(same(group.missing,verdict.missing)&&same(group.stale,stale)&&same(group.tool??[],tool)&&same(group.broken??[],broken)&&group.state==="held")return;
 const held=(reason:GroupHeldReasonV1,problems:readonly GroupProblemV1[]):Omit<GroupEventV1,"version">[]=>problems.length===0?[]:[{event:"group-held",...of,held:reason,problems}];
 appendGroupEventV1(root,...group.state==="held"?[{event:"group-checked" as const,...of}]:[],...held("base-moved",stale),...held(verdict.tool?.state==="unavailable"?"check-unavailable":"tool",tool),...held("compile",broken),...held("missing",verdict.missing));
}

export type GateOutcomeV1=Readonly<{kind:"passed"|"unchecked"|"red"|"stale";reason:string;problems:readonly GroupProblemV1[]}>;

/** ⚖️ Applies the verdict of the compile gate to a set: passed and unchecked let it go (never past a missing file), red holds it, stale leaves it for the next run. */
export function settleGroupV1(root:string,group:OpenGroupV1,verdict:GateOutcomeV1,clock:GroupClockV1={}):"released"|"held"|"open"{
 const now=(clock.now??Date.now)(),state=openGroupsV1(groupEventsV1(root)).find(open=>open.group===group.group);
 if(state===undefined)return "released";
 if(verdict.kind==="stale")return state.state==="held"?"held":"open";
 if(verdict.kind==="red"){appendGroupEventV1(root,{event:"group-held",group:group.group,atMs:now,held:verdict.reason==="types"?"types":"compile",problems:verdict.problems});return "held";}
 if(!releasableV1(state,verdict.kind))return "held";
 releaseGroupV1(root,state,"group-released",{how:verdict.kind,reason:verdict.reason},clock);
 return "released";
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
 releaseGroupV1(root,open,"group-released",options.anyway===undefined?{how:"unchecked",reason:"published"}:{how:"by-hand",reason:options.anyway},options);
 return {group,outcome:"published",problems};
}

/** 🔔️ The one line that tells the agents of this checkout which files wait in a held set or an open change, `undefined` when none; reads local files only and never fails its caller. */
export function heldLineV1(root:string,language:"en"|"de"):string|undefined{
 try{
  const paths=openGroupsV1(groupEventsV1(root)).filter(group=>group.state==="held"||group.pid===0).flatMap(group=>group.members.map(row=>row.path));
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
 const release=(outcome:"group-released"|"group-restored",how:ReleaseV1):void=>{
  if(released)return;released=true;
  releaseGroupV1(root,{...open,members:open.members.map(row=>row.after===null?{...row,before:null}:row)},outcome,how,options);
 };
 const landed=():void=>release("group-released",{how:"unchecked",reason:"landed"});
 try{apply(()=>{appendGroupEventV1(root,{event:"group-checked",group:open.group,atMs:(options.now??Date.now)()});landed();});landed();}
 catch(error){release("group-restored",{reason:"writer-failed"});throw error;}
 return {grouped:true};
}

export type RecoveryV1=Readonly<{group:string;action:"finished"|"restored";left:readonly string[]}>;

export const aliveV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};

export type ClosureCheckV1=(members:readonly string[])=>readonly GroupProblemV1[];

/** 🩹️ Ends every group whose owner is gone or whose hold time is over. A group that was writing is finished when checked and restored otherwise. A held set leaves only when its closure is known to lack nothing:
 * without that knowledge or with something missing it stays held, however long it takes; `check` computes it where the caller has a parser, `tool` says what the tool check already answered. A set whose hold was lost before it was written is held again. Needs neither the owner nor the guard. */
export function recoverGroupsV1(root:string,clock:GroupClockV1&Readonly<{alive?:(pid:number)=>boolean;check?:ClosureCheckV1;tool?:(members:readonly string[])=>ToolStateV1}>={}):readonly RecoveryV1[]{
 repairTornRowsV1(root);
 freeOrphanHoldsV1(root,(clock.now??Date.now)());
 if(openGroupsV1(groupEventsV1(root)).length===0)return [];
 const now=(clock.now??Date.now)(),alive=clock.alive??aliveV1,done:RecoveryV1[]=[];
 lockedV1(root,()=>{
  reassertLockedV1(root,now);
  for(const found of openGroupsV1(groupEventsV1(root)).filter(group=>group.pid!==0&&!alive(group.pid)||now>=group.deadlineMs)){
   let group=found;
   if(!group.hold){
    if(!group.checked){done.push({group:group.group,action:"restored",left:restoreGroupV1(root,group,"interrupted",clock)});continue;}
    releaseGroupV1(root,group,"group-released",{how:"unchecked",reason:"recovered"},clock);done.push({group:group.group,action:"finished",left:[]});continue;
   }
   if(clock.check!==undefined&&!group.checked&&group.stale.length===0&&!group.broken?.length){
    const members=group.members.map(row=>row.path),tool=clock.tool?.(members);
    if(tool!==undefined||(group.tool?.length??0)===0)judgeGroupV1(root,group,{missing:clock.check(members),tool},now);
    group=openGroupsV1(groupEventsV1(root)).find(open=>open.group===group.group)!;
   }
   if(!group.checked||!releasableV1(group,"unchecked"))continue;
   releaseGroupV1(root,group,"group-released",{how:"unchecked",reason:group.pid===0?"expired":"recovered"},clock);
   done.push({group:group.group,action:"finished",left:[]});
  }
 });
 return done;
}

/** 🛡️ The guard of direct edits: a file that names something this machine does not have yet is held until the other half is there, so a change made by hand or by a tool that knows nothing of groups leaves whole.
 * Only what is incomplete is held, never longer than the hold time; after it the file leaves and is reported. One turn is pure over the tree; the loop around it watches the worktree.
 * @see ../🧬️schema/🔣️.json `GroupEvent` */
import {appendFileSync,mkdirSync,statSync,renameSync,watch} from "node:fs";
import {hostname} from "node:os";
import {dirname,join} from "node:path";
import {openConflictsV1,repairTornRowsV1} from "../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {missingHalvesV1,type MissingV1,type SourceFactsV1,type TreeViewV1} from "../../🧩️missing-half/🟦️.ts";
import {CHANGE_GROUP_POLICY_V1,CHANGE_GROUP_REASON_V1,GroupRefusalV1,groupEventsV1,groupTextV1,holdPathsV1,liveBytesV1,openGroupsV1,reassertGroupsV1,recoverGroupsV1,releaseGroupV1,type GroupClockV1,type GroupTextKeyV1} from "../🟦️.ts";

export const GUARD_AUTHOR_V1="guard";

export type GuardStateV1={given:Set<string>;would:Map<string,Readonly<{sinceMs:number;deadlineMs:number}>>};
export const guardStateV1=():GuardStateV1=>({given:new Set(),would:new Map()});
export type GuardEventV1="held"|"completed"|"gave-up"|"switched"|"displaced"|"would-hold"|"would-complete"|"would-give-up";
export type GuardNoticeV1=Readonly<{event:GuardEventV1;path:string;missing:readonly string[];heldMs:number;line:Readonly<{en:string;de:string}>}>;
export type GuardSwitchV1=Readonly<{mode:"observe"|"hold";machines:readonly string[]}>;
export const GUARD_SWITCH_PATH_V1="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🛡️guard/🔣️.json";
export const guardLogPathV1=(machine:string):string=>`🗑️generated/change-guard/${machine}.jsonl`;
const LINES:Readonly<Record<GuardEventV1,GroupTextKeyV1>>={held:"guardHeld",completed:"guardCompleted","gave-up":"guardGaveUp",switched:"guardSwitched",displaced:"guardDisplaced","would-hold":"guardWouldHold","would-complete":"guardWouldComplete","would-give-up":"guardWouldGiveUp"};

/** 🏷️ The fleet name of this machine, `g1-m21` for the host `semio-g1-m21.local`. */
export const guardMachineV1=(host:string=hostname()):string=>host.toLowerCase().split(".")[0]!.replace(/^semio-/u,"");

/** 🎚️ Whether this machine holds or only observes, from the switch file of the live tree; anything unreadable means observe. */
export function guardHoldsV1(root:string,machine:string=guardMachineV1()):boolean{
 const bytes=liveBytesV1(root,GUARD_SWITCH_PATH_V1);
 if(bytes===null)return false;
 try{const set=JSON.parse(new TextDecoder().decode(bytes)) as GuardSwitchV1;return set.mode==="hold"&&set.machines.some(name=>name==="*"||name===machine);}catch{return false;}
}

/** 📒️ Appends one notice to the guard log of this machine, outside `.cache` so `repo fleet mesh call <machine> read` can fetch it; a log past four megabytes starts over beside its predecessor. */
function logV1(root:string,notice:GuardNoticeV1,atMs:number):void{
 const file=join(root,guardLogPathV1(guardMachineV1()));mkdirSync(dirname(file),{recursive:true});
 try{if(statSync(file).size>4*1024*1024)renameSync(file,`${file}.old`);}catch{}
 appendFileSync(file,`${JSON.stringify({version:1,atMs,event:notice.event,path:notice.path,missing:notice.missing,heldMs:notice.heldMs})}\n`);
}

const WATCHED=/\.(?:ts|tsx|mts|mjs|js|rs)$|(?:^|\/)Cargo\.toml$/u;
const GENERATED="🤖️generated";
export const guardedPathV1=(path:string):boolean=>WATCHED.test(path)&&!path.split("/").some(part=>part===".git"||part===".cache"||part==="node_modules"||part==="target"||part==="dist");

/** 🕳️ The new files the daemon reports as not published: they are here but no other machine has them. */
export function unsentV1(root:string):ReadonlySet<string>{
 const bytes=liveBytesV1(root,".cache/f/held-puts.json");
 if(bytes===null)return new Set();
 try{return new Set((JSON.parse(new TextDecoder().decode(bytes)) as {paths?:string[]}).paths??[]);}catch{return new Set();}
}
/** 👓️ The tree as the other machines can get it: the live files without the unsent ones. */
export const liveViewV1=(root:string,unsent:ReadonlySet<string>=unsentV1(root)):TreeViewV1=>({text:path=>{const bytes=unsent.has(path)?null:liveBytesV1(root,path);return bytes===null?undefined:new TextDecoder().decode(bytes);}});

const namesOf=(rows:readonly MissingV1[]):string[]=>rows.map(row=>row.names.length===0?row.path:`${row.path} (${row.names.join(", ")})`).sort();

/** ⏱️ How long a file is held at most: a manifest that many authors share is let go sooner than a source. */
export const guardHoldV1=(path:string):number=>/(?:^|\/)Cargo\.toml$/u.test(path)?CHANGE_GROUP_POLICY_V1.holdMilliseconds:CHANGE_GROUP_POLICY_V1.guardHoldMilliseconds;

/** 🔂️ One turn: ends holds that are complete or too old, then holds the changed files whose references are missing. A file that was given up is not held again until it was complete once.
 * A machine that only observes does the same bookkeeping without holding anything, and ends every hold the guard still has. */
export function guardTurnV1(root:string,state:GuardStateV1,changed:readonly string[],facts:SourceFactsV1,options:GroupClockV1&Readonly<{holds?:boolean}>=Object.freeze({})):readonly GuardNoticeV1[]{
 const now=(options.now??Date.now)(),holds=options.holds??guardHoldsV1(root),view=liveViewV1(root),notices:GuardNoticeV1[]=[];
 const notice=(event:GuardEventV1,path:string,missing:readonly string[],sinceMs:number):void=>{
  const row={event,path,missing,heldMs:now-sinceMs,line:groupTextV1(LINES[event],{path,missing:missing.join(", "),minutes:Math.round(guardHoldV1(path)/60_000)})};
  notices.push(row);logV1(root,row,now);
 };
 const missingOf=(path:string):string[]=>namesOf(missingHalvesV1([path],view,facts).filter(row=>!row.path.split("/").includes(GENERATED)));
 repairTornRowsV1(root);
 if(holds)state.would.clear();
 for(const group of openGroupsV1(groupEventsV1(root))){
  if(!group.guard)continue;
  const path=group.members[0]!.path;
  if(!holds){releaseGroupV1(root,group,"group-released","switched",options);notice("switched",path,[],group.openedMs);continue;}
  const top=openConflictsV1(root).get(path);
  if(top!==undefined&&top.reason!==CHANGE_GROUP_REASON_V1){releaseGroupV1(root,group,"group-released","displaced",options);state.given.add(path);notice("displaced",path,[],group.openedMs);continue;}
  const missing=missingOf(path);
  if(missing.length===0){releaseGroupV1(root,group,"group-released","completed",options);notice("completed",path,[],group.openedMs);}
  else if(now>=group.deadlineMs){releaseGroupV1(root,group,"group-released","expired",options);state.given.add(path);notice("gave-up",path,missing,group.openedMs);}
 }
 for(const [path,would] of state.would){
  const missing=missingOf(path);
  if(missing.length===0){state.would.delete(path);notice("would-complete",path,[],would.sinceMs);}
  else if(now>=would.deadlineMs){state.would.delete(path);state.given.add(path);notice("would-give-up",path,missing,would.sinceMs);}
 }
 recoverGroupsV1(root,options);
 reassertGroupsV1(root,now);
 const open=new Set([...openGroupsV1(groupEventsV1(root)).flatMap(group=>group.members.map(row=>row.path)),...state.would.keys()]);
 for(const path of changed){
  if(!guardedPathV1(path)||open.has(path))continue;
  const missing=missingOf(path);
  if(missing.length===0){state.given.delete(path);continue;}
  if(state.given.has(path))continue;
  if(!holds){state.would.set(path,{sinceMs:now,deadlineMs:now+guardHoldV1(path)});open.add(path);notice("would-hold",path,missing,now);continue;}
  try{holdPathsV1(root,[path],{...options,author:GUARD_AUTHOR_V1,holdMilliseconds:guardHoldV1(path)});}
  catch(error){if(error instanceof GroupRefusalV1&&error.key==="inConflict")continue;throw error;}
  open.add(path);notice("held",path,missing,now);
 }
 return notices;
}

/** 🪫️ A turn within the cost limit of one window: the changed files are looked at a few at a time until the processor time spent reaches `guardCpuMilliseconds`; the rest (a wave of hundreds of files is a machine catching up, not somebody's edit) is counted as skipped. Holds are still ended while the machine holds. */
export function guardBudgetedTurnV1(root:string,state:GuardStateV1,changed:readonly string[],facts:SourceFactsV1,meter:()=>number,options:GroupClockV1&Readonly<{holds?:boolean}>=Object.freeze({})):Readonly<{notices:readonly GuardNoticeV1[];skipped:number}>{
 const notices:GuardNoticeV1[]=[],holds=options.holds??guardHoldsV1(root);
 let done=0;
 while(done<changed.length&&meter()<CHANGE_GROUP_POLICY_V1.guardCpuMilliseconds){notices.push(...guardTurnV1(root,state,changed.slice(done,done+GUARD_SLICE),facts,{...options,holds}));done+=GUARD_SLICE;}
 if(changed.length===0&&(holds||meter()<CHANGE_GROUP_POLICY_V1.guardCpuMilliseconds))notices.push(...guardTurnV1(root,state,[],facts,{...options,holds}));
 return {notices,skipped:Math.max(0,changed.length-done)};
}
const GUARD_SLICE=8;

/** 🧮️ What the guard saw and cost in one window: the changed files it looked at and the processor time its turns took, appended to its log beside the notices. */
export function guardWindowV1(root:string,window:Readonly<{changes:number;skipped?:number;cpuMs:number;windowMs:number;holds:boolean}>,atMs:number=Date.now()):void{
 const file=join(root,guardLogPathV1(guardMachineV1()));mkdirSync(dirname(file),{recursive:true});
 appendFileSync(file,`${JSON.stringify({version:1,atMs,event:"window",...window,openPaths:openConflictsV1(root).size})}\n`);
}

/** ♾️ Watches the worktree and runs a turn for what changed, until the signal aborts; on abort every hold of this process is released. */
export async function runGuardV1(root:string,facts:SourceFactsV1,signal:AbortSignal,say:(notice:GuardNoticeV1)=>void):Promise<void>{
 const state=guardStateV1(),changed=new Set<string>();
 let wake=():void=>{},since=Date.now(),seen=0,skipped=0,cpu=0;
 const watcher=watch(root,{recursive:true},(_,name)=>{const path=String(name??"").replaceAll("\\","/");if(guardedPathV1(path)){changed.add(path);wake();}});
 const stop=():void=>wake();
 signal.addEventListener("abort",stop);
 try{
  while(!signal.aborted){
   await new Promise<void>(done=>{if(changed.size>0){done();return;}const timer=setTimeout(done,CHANGE_GROUP_POLICY_V1.guardTickMilliseconds);wake=()=>{clearTimeout(timer);done();};});
   if(signal.aborted)break;
   const batch=[...changed];changed.clear();
   const before=process.cpuUsage();
   const spent=():number=>{const used=process.cpuUsage(before);return cpu+(used.user+used.system)/1000;};
   try{const turn=guardBudgetedTurnV1(root,state,batch,facts,spent);skipped+=turn.skipped;for(const notice of turn.notices)say(notice);}
   catch(error){say({event:"gave-up",path:batch[0]??"",missing:[],heldMs:0,line:groupTextV1("guardFailed",{reason:(error as Error).message})});}
   seen+=batch.length;cpu=spent();
   if(Date.now()-since>=CHANGE_GROUP_POLICY_V1.guardWindowMilliseconds){guardWindowV1(root,{changes:seen,skipped,cpuMs:Math.round(cpu),windowMs:Date.now()-since,holds:guardHoldsV1(root)});since=Date.now();seen=0;skipped=0;cpu=0;}
  }
 }finally{
  signal.removeEventListener("abort",stop);watcher.close();
  for(const group of openGroupsV1(groupEventsV1(root)))if(group.guard&&group.pid===process.pid)releaseGroupV1(root,group,"group-released","stopped");
 }
}

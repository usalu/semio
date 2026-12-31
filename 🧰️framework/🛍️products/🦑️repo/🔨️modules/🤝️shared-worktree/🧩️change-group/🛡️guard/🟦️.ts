/** 🛡️ The guard of direct edits: own edits are held at once and leave as closed sets (what refers to each other, referenced files first) after a quiet time, so a change made by hand or by a tool that knows nothing of groups leaves whole.
 * A received file is not looked at, and only shared source can be half. A set that lacks something, or that the tool check has not passed, stays held, whoever dies and however long it takes; only its author releases it. One turn is pure over the tree; the loop around it watches the worktree.
 * @see ../🧳️closure/🟦️.ts
 * @see ../🚦️gate/🚪️release/🟦️.ts
 * @see ../🧬️schema/🔣️.json `GroupEvent` */
import {guardMachineV1,guardModeV1} from "./🎚️switch/🟦️.ts";
import {appendFileSync,mkdirSync,statSync,renameSync,watch} from "node:fs";
import {dirname,join} from "node:path";
import {openConflictsV1,repairTornRowsV1} from "../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {compileIgnoreV1,sharedV1,type FleetIgnoreV1} from "../../🚧️boundary/🟦️.ts";
import {excludedPathV1,referencesV1,type SourceFactsV1,type TreeViewV1} from "../../🧩️missing-half/🟦️.ts";
import {closedSetsV1} from "../🧳️closure/🟦️.ts";
import {compileHowV1,type CompileGateV1,type CompileStateV1} from "../🚦️gate/🚪️release/🟦️.ts";
import type {ToolGateV1,ToolStateV1} from "../🧰️tool-gate/🟦️.ts";
import {aliveV1,appendGroupEventV1,CHANGE_GROUP_POLICY_V1,CHANGE_GROUP_REASON_V1,groupEventsV1,groupHashV1,groupTextV1,holdSetsV1,judgeGroupV1,liveBytesV1,openGroupsV1,quietMillisecondsV1,reassertGroupsV1,recoverGroupsV1,releasableV1,releaseGroupV1,dropMembersV1,forgetGroupContentV1,saveGroupContentV1,shrinkGroupV1,type GroupHowV1,type GroupClockV1,type GroupEventV1,type GroupProblemV1,type GroupRowV1,type GroupTextKeyV1,type OpenGroupV1} from "../🟦️.ts";

export {GUARD_SWITCH_PATH_V1,guardMachineV1,guardModeV1,type GuardSwitchV1} from "./🎚️switch/🟦️.ts";

export const GUARD_AUTHOR_V1="guard";

export type GuardSeenV1={received:number;unindexed:number};
export type GuardWouldV1=Readonly<{set:string;sinceMs:number;noticed:boolean;members:readonly string[];problems:readonly GroupProblemV1[]}>;
export type GuardStateV1={pending:Map<string,Readonly<{firstMs:number;lastMs:number;sha256:string}>>;would:Map<string,GuardWouldV1>;parsed:Map<string,ParsedV1>;awaited:Set<string>;dirty:boolean;dueMs:number;seen:GuardSeenV1};
export const guardStateV1=():GuardStateV1=>({pending:new Map(),would:new Map(),parsed:new Map(),awaited:new Set(),dirty:true,dueMs:Number.POSITIVE_INFINITY,seen:{received:0,unindexed:0}});

/** 📨️ Whether these bytes of a file were written by another machine and received here; `undefined` while the journal index cannot say. */
export type GuardReceivedV1=(path:string,sha256:string)=>boolean|undefined;
/** 🆕️ What tells a new file apart: whether the journals name a path with these bytes (`bytes`), with others (`other`) or not at all (`never`), which paths git's index tracks, and why the courier does not send one. */
export type GuardNewV1=Readonly<{named?:(path:string,sha256:string)=>"bytes"|"other"|"never";tracked?:(paths:readonly string[])=>ReadonlySet<string>;refused?:(path:string,sha256:string)=>string|undefined}>;
export type GuardJournalV1=Readonly<{refresh(signal?:AbortSignal):Promise<unknown>;received:GuardReceivedV1}>&GuardNewV1;
export type GuardIndexV1=Readonly<{refresh(signal?:AbortSignal):Promise<Readonly<{complete:boolean}>>;history(path:string):readonly Readonly<{origin:string;sha256:string|null}>[]}>;
export type GuardTurnOptionsV1=GroupClockV1&Readonly<{holds?:boolean;received?:GuardReceivedV1;stale?:(path:string)=>boolean;spent?:()=>number;tools?:ToolGateV1;compile?:CompileGateV1}>&GuardNewV1;
/** 🔌️ What the running guard has of its machine: the journal and the compile gate. */
export type GuardWiringV1=GuardJournalV1&Readonly<{compile?:CompileGateV1}>;

/** 🗞️ The guard's question answered by a journal index (`📇️journal-index`): a content belongs to the origin that first published it, never to a machine that holds its bytes; received are those of another origin. An own edit stays one after the daemon published it. */
export function guardJournalV1(index:GuardIndexV1,origin:string):GuardJournalV1{
 let complete=false;
 return {
  refresh:async signal=>{complete=(await index.refresh(signal)).complete;},
  received:(path,sha256)=>{const first=index.history(path).find(put=>put.sha256===sha256);return first!==undefined?first.origin!==origin:complete?false:undefined;},
  named:(path,sha256)=>{const history=index.history(path);return history.some(put=>put.sha256===sha256)?"bytes":history.length>0?"other":"never";}
 };
}

let compiled:Readonly<{text:string;ignore:FleetIgnoreV1}>|undefined;
/** 🙈️ Whether a path is shared source: the replica shares it by the root `.gitignore` and it breaks a build when it is absent. */
export function guardSharedV1(root:string):(path:string)=>boolean{
 const bytes=liveBytesV1(root,".gitignore"),text=bytes===null?"":new TextDecoder().decode(bytes);
 if(compiled?.text!==text)compiled={text,ignore:compileIgnoreV1(text)};
 const{ignore}=compiled;
 return path=>!excludedPathV1(path)&&sharedV1(path,false,ignore);
}

export type GuardEventV1="held"|"completed"|"still-held"|"switched"|"displaced"|"would-hold"|"would-leave"|"would-complete"|"would-still-hold";
/** 🧾️ One missing name of a notice and why: `absent`, `missing-export`, `missing-feature`, `waits-for`, `too-large`, `tool-finding`, `check-unavailable`, `old-version` or `compile-error`. */
export type GuardCauseV1=Readonly<{name:string;reason:string}>;
export type GuardNoticeV1=Readonly<{event:GuardEventV1;path:string;members:number;missing:readonly string[];heldMs:number;line:Readonly<{en:string;de:string}>;set?:string;machine?:string;files?:readonly string[];causes?:readonly GuardCauseV1[]}>;
export const guardLogPathV1=(machine:string):string=>`🗑️generated/change-guard/${machine}.jsonl`;
const LINES:Readonly<Record<GuardEventV1,GroupTextKeyV1>>={held:"guardHeld",completed:"guardCompleted","still-held":"guardStillHeld",switched:"guardSwitched",displaced:"guardDisplaced","would-hold":"guardWouldHold","would-leave":"guardWouldLeave","would-complete":"guardWouldComplete","would-still-hold":"guardWouldStillHold"};

const CAUSE_LINES:Partial<Record<GuardEventV1,Readonly<Partial<Record<string,GroupTextKeyV1>>>>>={held:{"compile-error":"guardCompileHeld","lock-unfit":"guardLockUnfit","tool-finding":"guardToolHeld","check-unavailable":"guardUnchecked","new-file-not-sent":"guardNotSent"},"would-hold":{"tool-finding":"guardWouldToolHold","check-unavailable":"guardWouldUnchecked","new-file-not-sent":"guardWouldNotSend"},"still-held":{"new-file-not-sent":"guardStillNotSent"}};

/** 🎚️ Whether this machine holds, from the switch file of the live tree. */
export function guardHoldsV1(root:string,machine:string=guardMachineV1()):boolean{return guardModeV1(root,machine)==="hold";}

/** 👁️ Whether this machine has a resident guard; `asked` checks only the sets named with `repo land change` and keeps nothing running. */
export function guardWatchesV1(root:string,machine:string=guardMachineV1()):boolean{const mode=guardModeV1(root,machine);return mode==="observe"||mode==="hold";}

/** 📒️ Appends one notice to the guard log of this machine, outside `.cache` so `repo fleet mesh call <machine> read` can fetch it; a log past four megabytes starts over beside its predecessor. */
function logV1(root:string,notice:GuardNoticeV1,atMs:number):void{
 const file=join(root,guardLogPathV1(guardMachineV1()));mkdirSync(dirname(file),{recursive:true});
 try{if(statSync(file).size>4*1024*1024)renameSync(file,`${file}.old`);}catch{}
 appendFileSync(file,`${JSON.stringify({version:1,atMs,event:notice.event,set:notice.set,machine:notice.machine,path:notice.path,members:notice.files,missing:notice.causes,heldMs:notice.heldMs})}\n`);
}

const WATCHED=/\.(?:ts|tsx|mts|mjs|js|rs)$|(?:^|\/)Cargo\.toml$/u;
export const guardedPathV1=(path:string):boolean=>WATCHED.test(path)&&!path.split("/").some(part=>part===".git"||part===".cache"||part==="node_modules"||part==="target"||part==="dist");

/** 🕳️ The new files the daemon reports as not published: they are here but no other machine has them. */
export function unsentV1(root:string):ReadonlySet<string>{
 const bytes=liveBytesV1(root,".cache/f/held-puts.json");
 if(bytes===null)return new Set();
 try{return new Set((JSON.parse(new TextDecoder().decode(bytes)) as {paths?:string[]}).paths??[]);}catch{return new Set();}
}
/** 👓️ The tree as the other machines can get it: the live files without the unsent ones. */
export const liveViewV1=(root:string,unsent:ReadonlySet<string>=unsentV1(root)):TreeViewV1=>({text:path=>{const bytes=unsent.has(path)?null:liveBytesV1(root,path);return bytes===null?undefined:new TextDecoder().decode(bytes);}});

const SCRIPT=/\.(?:ts|tsx|mts|mjs|js)$/u;
type ParsedV1={text:string;imports?:ReturnType<SourceFactsV1["imports"]>;exports?:ReturnType<SourceFactsV1["exports"]>};

/** 🧠️ The parser with a memory per file and content, filled within the processor budget; `prime` says whether every given file is parsed now. */
function memoV1(facts:SourceFactsV1,cache:Map<string,ParsedV1>){
 const at=(path:string,text:string):ParsedV1=>{const known=cache.get(path);if(known?.text===text)return known;const fresh={text};cache.set(path,fresh);return fresh;};
 const kept:SourceFactsV1={imports:(path,text)=>at(path,text).imports??=facts.imports(path,text),exports:(path,text)=>at(path,text).exports??=facts.exports(path,text)};
 const prime=(paths:readonly string[],textOf:(path:string)=>string|undefined,spent?:()=>number):boolean=>{
  for(const path of paths){
   const text=textOf(path);
   if(text===undefined||cache.get(path)?.text===text&&cache.get(path)!.imports!==undefined)continue;
   if(spent!==undefined&&spent()>=CHANGE_GROUP_POLICY_V1.guardCpuMilliseconds)return false;
   kept.imports(path,text);
  }
  return true;
 };
 return{facts:kept,prime};
}

export type GuardBinV1=Readonly<{paths:readonly string[];missing:readonly GroupProblemV1[];stale:readonly GroupProblemV1[];quietAtMs:number;tool?:ToolStateV1;compile?:CompileStateV1;alone?:boolean}>;

/** 📥️ The held sets that carry closed sets: an incomplete one is its own; complete ones that fall quiet at the same moment share one, up to the maximum, since together they are closed too. A set the tool check or the compile gate has not passed, or one marked `alone`, stays its own, and one above the maximum is held in parts. */
export function guardBinsV1(sets:readonly GuardBinV1[],maximum:number=CHANGE_GROUP_POLICY_V1.maximumMembers):readonly GuardBinV1[]{
 const bins:GuardBinV1[]=[],open=new Map<number,number>();
 for(const set of sets){
  if(set.paths.length>maximum){for(let at=0;at<set.paths.length;at+=maximum)bins.push({...set,paths:set.paths.slice(at,at+maximum)});continue;}
  if(set.missing.length>0||set.stale.length>0||set.tool!==undefined||set.compile!==undefined||set.alone){bins.push(set);continue;}
  const at=open.get(set.quietAtMs);
  if(at!==undefined&&bins[at]!.paths.length+set.paths.length<=maximum)bins[at]={...bins[at]!,paths:[...bins[at]!.paths,...set.paths]};
  else{open.set(set.quietAtMs,bins.length);bins.push(set);}
 }
 return bins;
}

const problemName=(row:GroupProblemV1):string=>{const[what]=row.reason.split(" <- "),names=what!.split(" ").slice(1).join(" ").trim();return names===""?row.path:`${row.path} (${names.replaceAll(",",", ")})`;};
const causeOf=(row:GroupProblemV1):string=>{const kind=row.reason.split(" <- ")[0]!.split(" ")[0]!;return kind==="missing-file"||kind==="workspace-load"?"absent":kind==="base-moved"?"old-version":kind.startsWith("tool:")?"tool-finding":kind.startsWith("compile:")?"compile-error":kind.startsWith("lock:")?"lock-unfit":kind;};
const importerOf=(row:GroupProblemV1,members:readonly string[]):string=>row.reason.split(" <- ")[1]??(members.includes(row.path)?row.path:members.at(-1)!);
const idV1=(now:number):string=>`guard-${now}-${Math.random().toString(36).slice(2,8)}`;

type NoticeV1=(event:GuardEventV1,set:string,members:readonly string[],missing:readonly GroupProblemV1[],sinceMs:number)=>void;

/** 🧷️ Closed sets that share a member with a held set of which another version arrived stay that one set, so it is judged as a whole until that is settled; above the maximum the rest waits for it. */
function wholeV1(sets:readonly GuardBinV1[],groups:readonly OpenGroupV1[]):readonly GuardBinV1[]{
 let rows=sets;
 for(const group of groups){
  if(group.stale.length===0)continue;
  const members=new Set(group.members.map(row=>row.path)),touched=rows.filter(set=>set.paths.some(path=>members.has(path)));
  if(touched.length<2)continue;
  const fits=touched.reduce((sum,set)=>sum+set.paths.length,0)<=CHANGE_GROUP_POLICY_V1.maximumMembers,inside=(path:string):boolean=>fits||members.has(path);
  const whole={paths:touched.flatMap(set=>set.paths.filter(inside)),missing:touched.flatMap(set=>set.missing.filter(row=>inside(importerOf(row,set.paths)))),stale:touched.flatMap(set=>set.stale.filter(row=>inside(row.path))),quietAtMs:Math.max(...touched.map(set=>set.quietAtMs))};
  const rest=touched.flatMap(set=>{const paths=set.paths.filter(path=>!inside(path));return paths.length===0?[]:[{...set,paths,missing:[...set.missing.filter(row=>!inside(importerOf(row,set.paths))),{path:group.members[0]!.path,reason:`waits-for <- ${paths[0]}`}],stale:set.stale.filter(row=>!inside(row.path))}];});
  rows=[...rows.filter(set=>!touched.includes(set)),whole,...rest];
 }
 return rows;
}

/** 🚚️ A set with new files leaves in two steps. New files that lack nothing go first, so the daemon or the courier can send them; every other member waits until a journal names, with its present bytes, each new file it needs, directly or through others. */
function stagedV1(sets:readonly GuardBinV1[],view:TreeViewV1,facts:SourceFactsV1,shared:(path:string)=>boolean,unsent:(path:string)=>boolean,refused:(path:string)=>string|undefined):readonly GuardBinV1[]{
 return sets.flatMap(set=>{
  const refs=(path:string):string[]=>{const text=view.text(path);return text===undefined?[]:referencesV1(path,text,view,facts).filter(target=>target!==path&&shared(target));};
  const members=new Set(set.paths),lacks=new Set(set.missing.map(row=>importerOf(row,set.paths))),first=new Set(set.paths.filter(path=>!lacks.has(path)&&unsent(path)));
  for(let shrunk=true;shrunk;){shrunk=false;for(const path of first)if(refs(path).some(target=>members.has(target)&&!first.has(target)&&unsent(target))){first.delete(path);shrunk=true;}}
  const rest=set.paths.filter(path=>!first.has(path)),required=new Map<string,GroupProblemV1>(),seen=new Set(rest),todo=rest.map(path=>[path,path] as const);
  for(let next=todo.pop();next!==undefined;next=todo.pop())for(const target of refs(next[0])){
   const waits=unsent(target),verdict=waits?refused(target):undefined;
   if(waits&&!required.has(target))required.set(target,{path:target,reason:`new-file-not-sent${verdict===undefined?"":` ${verdict}`} <- ${next[1]}`});
   if(!seen.has(target)&&(waits||members.has(target))){seen.add(target);todo.push([target,next[1]]);}
  }
  const left=new Set(rest),missing=[...set.missing.filter(row=>!required.has(row.path)&&left.has(importerOf(row,set.paths))),...required.values()];
  return [
   ...rest.length===0?[]:[{...set,paths:rest,missing,stale:set.stale.filter(row=>left.has(row.path))}],
   ...first.size===0?[]:[{...set,paths:set.paths.filter(path=>first.has(path)),missing:[],stale:set.stale.filter(row=>first.has(row.path))}]
  ];
 });
}

/** 🚏️ Whether a held set may leave now: past the compile gate, which also says how it is counted. A machine that only observes keeps nothing. */
function mayLeaveV1(group:OpenGroupV1,holds:boolean,compile:CompileGateV1|undefined):boolean|Readonly<{how:GroupHowV1;reason:string}>{
 if(!holds||compile===undefined)return true;
 return compileHowV1(compile.peek(group.members.map(row=>row.path)))??false;
}

/** 🤝️ Makes the held sets equal to the bins: holds what is new, takes members out of sets that no longer carry them, records the verdict and releases what is complete and quiet. */
function applyBinsV1(root:string,bins:readonly GuardBinV1[],options:GuardTurnOptionsV1,now:number,notice:NoticeV1):void{
 const guards=openGroupsV1(groupEventsV1(root)).filter(group=>group.guard),conflicts=openConflictsV1(root),taken=new Set<string>();
 const plan=bins.map(bin=>{
  const wanted=new Set(bin.paths),own=guards.filter(group=>!taken.has(group.group)&&group.members.every(row=>wanted.has(row.path))).sort((left,right)=>left.openedMs-right.openedMs)[0];
  if(own!==undefined)taken.add(own.group);
  const has=new Set(own?.members.map(row=>row.path)),add=bin.paths.filter(path=>!has.has(path)&&(conflicts.get(path)?.reason??CHANGE_GROUP_REASON_V1)===CHANGE_GROUP_REASON_V1);
  return{bin,group:own?.group??idV1(now),exists:own!==undefined,add};
 });
 holdSetsV1(root,plan.flatMap(row=>row.add.length===0?[]:[{group:row.group,paths:row.add}]),{...options,author:GUARD_AUTHOR_V1,holdMilliseconds:CHANGE_GROUP_POLICY_V1.noticeMilliseconds});
 const binned=new Set(bins.flatMap(bin=>bin.paths));
 for(const group of guards)if(!taken.has(group.group))shrinkGroupV1(root,group,binned,"regrouped",now);
 const held=new Map(openGroupsV1(groupEventsV1(root)).map(group=>[group.group,group]));
 for(const{bin,group:id}of plan){
  const group=held.get(id);
  if(group===undefined)continue;
  const problems=[...bin.missing,...bin.stale,...bin.tool?.problems??[],...bin.compile?.problems??[]],lacks=problems.length>0,pending=!lacks&&(bin.tool?.state==="pending"||bin.compile?.state==="pending"),quiet=now>=bin.quietAtMs,waited=group.state==="held",members=group.members.map(row=>row.path);
  if(!quiet&&(waited?!lacks:lacks)){if(lacks&&group.checked)appendGroupEventV1(root,{event:"group-checking",group:id,atMs:now});continue;}
  judgeGroupV1(root,group,bin,now);
  if(lacks){if(!waited)notice("held",id,members,problems,now);continue;}
  if(!quiet||pending)continue;
  if(!releaseGroupV1(root,{...group,missing:[],stale:[],tool:[],broken:[]},"group-released",{how:"unchecked",reason:"complete"},options))continue;
  if(waited)notice("completed",id,members,[],group.heldSinceMs!);
 }
}

/** 👀️ What applying would have said, on a machine that holds nothing: every set that would wait or leave. */
function observeSetsV1(state:GuardStateV1,sets:readonly GuardBinV1[],now:number,notice:NoticeV1):void{
 const seen=new Set<string>();
 for(const set of sets){
  const found=[...state.would].find(([key,would])=>!seen.has(key)&&would.members.some(path=>set.paths.includes(path))),problems=[...set.missing,...set.stale,...set.tool?.problems??[]];
  if(problems.length===0){
   if(set.tool?.state==="pending"||now<set.quietAtMs){if(found!==undefined)seen.add(found[0]);continue;}
   if(found===undefined){notice("would-leave",idV1(now),set.paths,[],now);continue;}
   state.would.delete(found[0]);notice("would-complete",found[1].set,set.paths,[],found[1].sinceMs);continue;
  }
  if(found===undefined&&now<set.quietAtMs)continue;
  const key=found?.[0]??set.paths[0]!,id=found?.[1].set??idV1(now);
  state.would.set(key,{set:id,sinceMs:found?.[1].sinceMs??now,noticed:found?.[1].noticed??false,members:set.paths,problems});seen.add(key);
  if(found===undefined)notice("would-hold",id,set.paths,problems,now);
 }
 for(const key of state.would.keys())if(!seen.has(key))state.would.delete(key);
}

/** 📭️ Lets go what the journals only now know as received: a pending file, or a held one whose held content another machine wrote. A received content that replaced a held own one marks the set as on an old version and is not kept as own. */
function disownV1(root:string,state:GuardStateV1,received:GuardReceivedV1,now:number,notice:NoticeV1):void{
 const theirs=(path:string):string|undefined=>{const bytes=liveBytesV1(root,path);if(bytes===null)return undefined;const sha256=groupHashV1(bytes);return received(path,sha256)===true?sha256:undefined;};
 for(const group of openGroupsV1(groupEventsV1(root)).filter(open=>open.guard)){
  const gone=new Set<string>(),moved:string[]=[];
  for(const row of group.members){
   const sha256=theirs(row.path);
   if(sha256===undefined)continue;
   if(sha256===row.after)gone.add(row.path);
   else if(!group.stale.some(stale=>stale.path===row.path)){forgetGroupContentV1(root,group.group,row.path,sha256);moved.push(row.path);}
   state.pending.delete(row.path);
  }
  if(moved.length>0){
   judgeGroupV1(root,group,{missing:group.missing,stale:[...group.stale,...moved.map(path=>({path,reason:"base-moved"}))]},now);
   for(const path of moved)notice("displaced",group.group,[path],[{path,reason:"base-moved"}],group.openedMs);
  }
  if(gone.size>0)dropMembersV1(root,openGroupsV1(groupEventsV1(root)).find(open=>open.group===group.group)!,gone,now);
 }
 for(const path of [...state.pending.keys()])if(theirs(path)!==undefined)state.pending.delete(path);
}

/** 🧾️ The content that a release of another group just let go, per path: the watcher reports it again, and it is not a new edit. */
function releasedHashesV1(events:readonly GroupEventV1[],sinceMs:number):ReadonlyMap<string,string>{
 const members=new Map<string,readonly GroupRowV1[]>(),held=new Set<string>(),let_=new Map<string,string>();
 for(const event of events){
  if(event.event==="group-opened"){members.set(event.group,event.members!);if(event.guard===true)held.add(event.group);}
  else if(event.event==="group-released"&&event.atMs>=sinceMs&&!held.has(event.group))for(const row of members.get(event.group)??[])if(row.after!==null)let_.set(row.path,row.after);
 }
 return let_;
}

/** 🔂️ One turn. Own edits are held at once and leave together as closed sets after their quiet time; a set that lacks something or stands on an old version stays held, however long it takes, and is announced at once and after the notice time.
 * A machine that only observes does the same bookkeeping without holding anything, and ends every hold of a complete set the guard still has. */
export function guardTurnV1(root:string,state:GuardStateV1,changed:readonly string[],facts:SourceFactsV1,options:GuardTurnOptionsV1=Object.freeze({})):readonly GuardNoticeV1[]{
 const now=(options.now??Date.now)(),holds=options.holds??guardHoldsV1(root),shared=guardSharedV1(root),notices:GuardNoticeV1[]=[],parser=memoV1(facts,state.parsed);
 const notice=(event:GuardEventV1,set:string,members:readonly string[],missing:readonly GroupProblemV1[],sinceMs:number):void=>{
  const path=missing.length===0?members.at(-1)!:importerOf(missing[0]!,members),names=[...new Set(missing.map(problemName))].sort();
  const causes=[...new Map(missing.map(row=>[`${problemName(row)}\0${causeOf(row)}`,{name:problemName(row),reason:causeOf(row)}])).values()];
  const line=(causes.every(cause=>cause.reason===causes[0]!.reason)?CAUSE_LINES[event]?.[causes[0]?.reason??""]:undefined)??LINES[event];
  const row={event,path,members:members.length,missing:names,heldMs:now-sinceMs,line:groupTextV1(line,{path,missing:names.join(", "),count:members.length,since:new Date(sinceMs).toISOString()}),set,machine:guardMachineV1(),files:members,causes};
  if(event!=="would-leave")notices.push(row);
  logV1(root,row,now);
 };
 repairTornRowsV1(root);
 const events=groupEventsV1(root),groups=openGroupsV1(events),guards=():OpenGroupV1[]=>openGroupsV1(groupEventsV1(root)).filter(group=>group.guard);
 const owner=new Map(groups.flatMap(group=>group.members.map(row=>[row.path,group] as const))),landed=releasedHashesV1(events,now-CHANGE_GROUP_POLICY_V1.holdMilliseconds);
 for(const path of changed){
  if(!guardedPathV1(path)||!shared(path))continue;
  const bytes=liveBytesV1(root,path),held=owner.get(path);
  if(bytes===null){state.pending.delete(path);state.dirty=true;continue;}
  const sha256=groupHashV1(bytes),verdict=options.received===undefined?false:options.received(path,sha256);
  if(verdict!==true||held!==undefined||state.pending.has(path)||state.awaited.has(path))state.dirty=true;
  if(verdict===true){state.seen.received++;state.pending.delete(path);
   if(held!==undefined&&held.members.some(row=>row.path===path&&row.after!==sha256)&&!held.stale.some(row=>row.path===path)){
    judgeGroupV1(root,openGroupsV1(groupEventsV1(root)).find(group=>group.group===held.group)!,{missing:held.missing,stale:[...held.stale,{path,reason:"base-moved"}]},now);
    notice("displaced",held.group,[path],[{path,reason:"base-moved"}],held.openedMs);
   }
   continue;}
  if(verdict===undefined)state.seen.unindexed++;
  if(held!==undefined)saveGroupContentV1(root,held.group,path,bytes);
  if(held===undefined&&landed.get(path)===sha256||held!==undefined&&!held.guard)continue;
  const known=state.pending.get(path);
  state.pending.set(path,{firstMs:known?.firstMs??now,lastMs:now,sha256});
 }
 if(holds)state.would.clear();
 for(const group of groups){
  if(group.pid!==0||group.checked||now<group.deadlineMs)continue;
  const members=group.members.map(row=>row.path);
  const missing=closedSetsV1(members.map(path=>({path})),{view:liveViewV1(root),facts:parser.facts,shared}).flatMap(set=>set.missing),tool=options.tools?.peek(members);
  judgeGroupV1(root,group,{missing,tool,compile:holds&&missing.length===0&&(tool===undefined||tool.state==="passed")?options.compile?.peek(members):undefined},now);
 }
 const clock={...options,mayLeave:(group:OpenGroupV1)=>mayLeaveV1(group,holds,options.compile)};
 recoverGroupsV1(root,{...clock,alive:pid=>pid===process.pid||aliveV1(pid)});
 if(options.received!==undefined&&(state.dirty||now>=state.dueMs))disownV1(root,state,options.received,now,notice);
 const universe=new Set([...state.pending.keys(),...guards().flatMap(group=>group.members.map(row=>row.path))].filter(path=>owner.get(path)?.guard!==false));
 if(universe.size===0){state.dirty=false;state.would.clear();reassertGroupsV1(root,now);return notices;}
 const quietAt=(members:readonly string[]):number=>{
  const rows=members.flatMap(path=>state.pending.get(path)??[]);
  return rows.length===0?0:Math.min(Math.max(...rows.map(row=>row.lastMs))+quietMillisecondsV1(members),Math.min(...rows.map(row=>row.firstMs))+CHANGE_GROUP_POLICY_V1.maximumQuietMilliseconds);
 };
 const due=state.dirty||now>=state.dueMs;
 if(due&&parser.prime([...universe].filter(path=>SCRIPT.test(path)),path=>liveViewV1(root,new Set()).text(path),options.spent)){
  state.dirty=false;state.dueMs=Number.POSITIVE_INFINITY;
  const view=liveViewV1(root,options.named===undefined?new Set([...unsentV1(root)].filter(path=>!universe.has(path))):new Set());
  const waited=new Set([...guards().flatMap(group=>group.missing),...[...state.would.values()].flatMap(would=>would.problems)].filter(row=>row.reason.startsWith("new-file-not-sent")).map(row=>row.path)),newness=new Map<string,boolean>();
  const liveSha=(path:string):string|undefined=>{const bytes=liveBytesV1(root,path);return bytes===null?undefined:groupHashV1(bytes);};
  const unsent=(path:string):boolean=>{
   let found=newness.get(path);
   if(found===undefined){
    const sha256=options.named===undefined||options.tracked===undefined||!shared(path)?undefined:liveSha(path),known=sha256===undefined?"bytes":options.named!(path,sha256);
    newness.set(path,found=known==="never"?!options.tracked!([path]).has(path):known==="other"&&waited.has(path));
   }
   return found;
  };
  const displaced=new Set(guards().flatMap(group=>group.stale.map(row=>row.path)));
  const toolOf=(set:GuardBinV1):ToolStateV1|undefined=>{
   if(options.tools===undefined||set.missing.length>0||set.stale.length>0)return undefined;
   const found:ToolStateV1|undefined=now>=set.quietAtMs?options.tools.peek(set.paths):options.tools.reaches(set.paths)?{state:"pending",problems:[]}:undefined;
   return found?.state==="passed"?undefined:found;
  };
  const compileOf=(set:GuardBinV1):CompileStateV1|undefined=>{
   if(!holds||options.compile===undefined||set.missing.length>0||set.stale.length>0||set.tool!==undefined||now<set.quietAtMs)return undefined;
   const found=options.compile.peek(set.paths);
   return found.state==="passed"||found.state==="unchecked"?undefined:found;
  };
  const sets=stagedV1(wholeV1(closedSetsV1([...universe].sort().map(path=>({path,deleted:view.text(path)===undefined})),{view,facts:parser.facts,shared}).map(set=>({paths:set.members,missing:set.missing,stale:set.members.filter(path=>options.stale?.(path)===true||displaced.has(path)&&!state.pending.has(path)).map(path=>({path,reason:"base-moved"})),quietAtMs:quietAt(set.members)})),guards()),view,parser.facts,shared,unsent,path=>options.refused?.(path,liveSha(path)!)).map(set=>{const tool=toolOf(set),checked=tool===undefined?set:{...set,tool},compile=compileOf(checked);return compile===undefined?checked:{...checked,compile};});
  state.awaited=new Set(sets.flatMap(set=>set.missing.map(row=>row.path)));
  for(const set of sets){
   if(now<set.quietAtMs)state.dueMs=Math.min(state.dueMs,set.quietAtMs);
   if(set.missing.length>0||set.tool!==undefined||set.compile!==undefined)state.dueMs=Math.min(state.dueMs,now+CHANGE_GROUP_POLICY_V1.recheckMilliseconds);
  }
  if(holds)applyBinsV1(root,guardBinsV1(options.compile===undefined?sets:sets.map(set=>({...set,alone:true}))),clock,now,notice);
  else{
   observeSetsV1(state,sets,now,notice);
   const complete=new Set(sets.filter(set=>set.missing.length===0&&set.stale.length===0).flatMap(set=>set.paths));
   for(const group of guards())if(group.members.every(row=>complete.has(row.path)))judgeGroupV1(root,group,{missing:[]},now);
  }
  for(const set of sets)if(now>=set.quietAtMs&&(holds||set.missing.length===0&&set.stale.length===0&&set.tool===undefined))for(const path of set.paths)state.pending.delete(path);
 }else if(due){
  state.dirty=true;
  if(holds){const held=new Set(guards().flatMap(group=>group.members.map(row=>row.path))),conflicts=openConflictsV1(root),fresh=[...state.pending.keys()].filter(path=>!held.has(path)&&!conflicts.has(path)).sort();
   holdSetsV1(root,Array.from({length:Math.ceil(fresh.length/CHANGE_GROUP_POLICY_V1.maximumMembers)},(_,at)=>({group:idV1(now+at),paths:fresh.slice(at*CHANGE_GROUP_POLICY_V1.maximumMembers,(at+1)*CHANGE_GROUP_POLICY_V1.maximumMembers)})),{...options,author:GUARD_AUTHOR_V1,holdMilliseconds:CHANGE_GROUP_POLICY_V1.noticeMilliseconds});}
 }
 for(const[key,would]of state.would)if(!would.noticed&&now-would.sinceMs>=CHANGE_GROUP_POLICY_V1.noticeMilliseconds){state.would.set(key,{...would,noticed:true});notice("would-still-hold",would.set,would.members,would.problems,would.sinceMs);}
 for(const group of guards()){
  if(!holds){
   if(group.checked&&releasableV1(group,"unchecked")){releaseGroupV1(root,group,"group-released",{how:"unchecked",reason:"switched"},options);notice("switched",group.group,group.members.map(row=>row.path),[],group.openedMs);}
  }
  if(group.state==="held"&&!group.noticed&&now-group.heldSinceMs!>=CHANGE_GROUP_POLICY_V1.noticeMilliseconds){
   appendGroupEventV1(root,{event:"group-noticed",group:group.group,atMs:now});
   notice("still-held",group.group,group.members.map(row=>row.path),[...group.missing,...group.stale,...group.tool??[],...group.broken??[]],group.heldSinceMs!);
  }
 }
 reassertGroupsV1(root,now);
 return notices;
}

/** 🪫️ A turn within the cost limit of one window: every changed file is taken in and marked; parsing what is new stops at `guardCpuMilliseconds` and goes on in the next turn, the files it has not reached stay here as `deferred`. */
export function guardBudgetedTurnV1(root:string,state:GuardStateV1,changed:readonly string[],facts:SourceFactsV1,meter:()=>number,options:GuardTurnOptionsV1=Object.freeze({})):Readonly<{notices:readonly GuardNoticeV1[];deferred:number}>{
 const notices=guardTurnV1(root,state,changed,facts,{...options,spent:meter});
 return {notices,deferred:state.dirty?state.pending.size:0};
}

/** 🧮️ What the guard saw and cost in one window: the changed files it looked at and the processor time its turns took, appended to its log beside the notices. */
export function guardWindowV1(root:string,window:Readonly<{changes:number;deferred?:number;received?:number;unindexed?:number;indexCpuMs?:number;cpuMs:number;windowMs:number;holds:boolean}>,atMs:number=Date.now()):void{
 const file=join(root,guardLogPathV1(guardMachineV1()));mkdirSync(dirname(file),{recursive:true});
 appendFileSync(file,`${JSON.stringify({version:1,atMs,event:"window",...window,openPaths:openConflictsV1(root).size})}\n`);
}

/** 📴️ All the guard does while it is off or only asked: the sets a former version left held are released once, as when the switch is turned to observe. Nothing is watched, indexed or looked at. */
export function guardOffV1(root:string,say:(notice:GuardNoticeV1)=>void,options:GroupClockV1=Object.freeze({})):void{
 const now=(options.now??Date.now)();
 for(const group of openGroupsV1(groupEventsV1(root)))if(group.guard&&group.broken?.length&&group.missing.length===0&&group.stale.length===0&&!group.tool?.length)judgeGroupV1(root,group,{missing:[]},now);
 for(const group of openGroupsV1(groupEventsV1(root)))if(group.guard&&group.checked&&releasableV1(group,"unchecked")){
  releaseGroupV1(root,group,"group-released",{how:"unchecked",reason:"switched"},options);
  const files=group.members.map(row=>row.path),path=files.at(-1)!;
  const notice:GuardNoticeV1={event:"switched",path,members:files.length,missing:[],heldMs:now-group.openedMs,line:groupTextV1(LINES.switched,{path,missing:"",count:files.length,since:new Date(group.openedMs).toISOString()}),set:group.group,machine:guardMachineV1(),files,causes:[]};
  logV1(root,notice,now);say(notice);
 }
}

/** ♾️ Watches the worktree and runs a turn for what changed, until the signal aborts; on abort every complete set is released and every other stays held. With a journal it is brought up to date before the turn; the processor time of that is reported apart from the turns' budget. */
export async function runGuardV1(root:string,facts:SourceFactsV1,signal:AbortSignal,say:(notice:GuardNoticeV1)=>void,journal?:GuardWiringV1,tools?:ToolGateV1):Promise<void>{
 if(!guardWatchesV1(root)){guardOffV1(root,say);return;}
 const state=guardStateV1(),changed=new Set<string>();
 let wake=():void=>{},since=Date.now(),seen=0,deferred=0,cpu=0,indexCpu=0;
 const watcher=watch(root,{recursive:true},(_,name)=>{const path=String(name??"").replaceAll("\\","/");if(guardedPathV1(path)){changed.add(path);wake();}});
 const stop=():void=>wake();
 signal.addEventListener("abort",stop);
 tools?.changed(()=>{state.dirty=true;wake();});
 journal?.compile?.changed(()=>{state.dirty=true;wake();});
 try{
  while(!signal.aborted){
   await new Promise<void>(done=>{if(changed.size>0){done();return;}const timer=setTimeout(done,CHANGE_GROUP_POLICY_V1.guardTickMilliseconds);wake=()=>{clearTimeout(timer);done();};});
   if(signal.aborted)break;
   if(!guardWatchesV1(root)){guardOffV1(root,say);break;}
   const batch=[...changed];changed.clear();
   if(journal!==undefined&&(batch.length>0||Date.now()>=state.dueMs)){
    const indexed=process.cpuUsage();
    try{await journal.refresh(signal);}catch(error){if(signal.aborted)break;say({event:"still-held",path:batch[0]!,members:0,missing:[],heldMs:0,line:groupTextV1("guardFailed",{reason:(error as Error).message})});}
    const used=process.cpuUsage(indexed);indexCpu+=(used.user+used.system)/1000;
   }
   const before=process.cpuUsage();
   const spent=():number=>{const used=process.cpuUsage(before);return cpu+(used.user+used.system)/1000;};
   try{const turn=guardBudgetedTurnV1(root,state,batch,facts,spent,{received:journal?.received,named:journal?.named,tracked:journal?.tracked,refused:journal?.refused,tools,compile:journal?.compile});deferred=turn.deferred;for(const notice of turn.notices)say(notice);}
   catch(error){say({event:"still-held",path:batch[0]??"",members:0,missing:[],heldMs:0,line:groupTextV1("guardFailed",{reason:(error as Error).message})});}
   seen+=batch.length;cpu=spent();
   if(Date.now()-since>=CHANGE_GROUP_POLICY_V1.guardWindowMilliseconds){guardWindowV1(root,{changes:seen,deferred,...(journal===undefined?{}:{...state.seen,indexCpuMs:Math.round(indexCpu)}),cpuMs:Math.round(cpu),windowMs:Date.now()-since,holds:guardHoldsV1(root)});since=Date.now();seen=0;deferred=0;cpu=0;indexCpu=0;state.seen={received:0,unindexed:0};}
  }
 }finally{
  signal.removeEventListener("abort",stop);watcher.close();tools?.stop();
  for(const group of openGroupsV1(groupEventsV1(root)))if(group.guard&&group.checked&&releasableV1(group,"unchecked"))releaseGroupV1(root,group,"group-released",{how:"unchecked",reason:"stopped"},{mayLeave:found=>mayLeaveV1(found,guardHoldsV1(root),journal?.compile&&{...journal.compile,peek:journal.compile.known})});
  journal?.compile?.stop();
 }
}

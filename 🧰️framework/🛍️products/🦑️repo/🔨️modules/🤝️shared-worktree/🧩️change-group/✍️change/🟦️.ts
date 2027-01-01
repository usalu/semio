/** ✍️ The commands of a change made directly in the tree: `begin` holds the named files before they are edited, `publish` checks that nothing is missing and releases them as one set,
 * `release` lets a set go by hand with a reason, `status` lists every held set and how the sets of the last days left,
 * `revert` puts the versions of `begin` back and keeps what there was. Nothing of an open change leaves the machine; after its hold time a complete change leaves, an incomplete one stays.
 * @see ../🟦️.ts `holdPathsV1` */
import {mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {dirname,isAbsolute,join,relative,resolve} from "node:path";
import {typescriptFactsV1} from "../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {closedSetsV1} from "../🧳️closure/🟦️.ts";
import {CHANGE_GROUP_POLICY_V1,GroupRefusalV1,groupEventsV1,groupHashV1,groupTextV1,holdPathsV1,judgeGroupV1,keptTextsV1,liveBytesV1,openGroupsV1,recoverGroupsV1,releaseCountsV1,releaseGroupV1,saveGroupContentV1,type GroupHowV1,type GroupClockV1,type GroupProblemV1,type GroupTextKeyV1,type OpenGroupV1} from "../🟦️.ts";
import {GUARD_AUTHOR_V1,guardModeV1,guardSharedV1,liveViewV1,type GuardWiringV1} from "../🛡️guard/🟦️.ts";
import {compileHowV1,type CompileGateV1} from "../🚦️gate/🚪️release/🟦️.ts";
import {GATE_POLICY_V1,gateTextV1,type GateProgressV1} from "../🚦️gate/🟦️.ts";
import type {ToolGateV1} from "../🧰️tool-gate/🟦️.ts";
import {changeContentsV1,changeWishTextV1,dropChangeWishV1,readChangeWishV1,writeChangeWishV1} from "./📮️request/🟦️.ts";

export type ChangeRequestV1=Readonly<{root:string;cwd:string;words:readonly string[];language:"en"|"de";environment:Readonly<Record<string,string|undefined>>;reason?:string;tools?:ToolGateV1;journal?:GuardWiringV1;signal?:AbortSignal;progress?:(line:string)=>void}>&GroupClockV1;
export type ChangeOutcomeV1=Readonly<{code:0|1|2;lines:readonly string[]}>;

/** 👤️ Who makes the change: the agent session of this shell, else the person. */
export const changeAuthorV1=(environment:Readonly<Record<string,string|undefined>>):string=>[environment.SEMIO_AGENT_ID,environment.CLAUDE_CODE_SESSION_ID,environment.CODEX_THREAD_ID].find(value=>value!==undefined&&/^[A-Za-z0-9._-]{1,64}$/u.test(value))??"person";

const savedOf=(root:string,group:string,path:string):string=>join(root,".cache","f","groups",group,"before",groupHashV1(new TextEncoder().encode(path)));
const missingV1=(root:string,paths:readonly string[]):readonly GroupProblemV1[]=>closedSetsV1(paths.map(path=>({path})),{view:liveViewV1(root),facts:typescriptFactsV1,shared:guardSharedV1(root)}).flatMap(set=>set.missing);

/** 🚦️ The compile gate of this worktree for a change: only a machine whose switch says `asked` or `hold` has one, so nothing changes while it is off. */
const compileOfV1=(request:ChangeRequestV1):CompileGateV1|undefined=>["asked","hold"].includes(guardModeV1(request.root))?request.journal?.compile:undefined;

/** 📥️ The members whose text at `begin` was replaced by one another machine wrote; the journal index must be up to date. */
const replacedV1=(request:ChangeRequestV1,group:OpenGroupV1):readonly GroupProblemV1[]=>compileOfV1(request)===undefined?[]:group.members.flatMap(row=>{const bytes=liveBytesV1(request.root,row.path),sha256=bytes===null?null:groupHashV1(bytes);return sha256!==null&&sha256!==row.before&&request.journal!.received(row.path,sha256)===true?[{path:row.path,reason:"base-moved"}]:[];});

/** 🔌️ The verbs that promise a gate: where the switch says `asked` or `hold` and the caller hands over no journal, they refuse, so that a switch without its land command never lets a set leave unasked; the ways out (`status`, `release`, `revert`) stay open. */
const GATED_VERBS:ReadonlySet<string>=new Set(["begin","add","publish"]);

/** ⏳️ Runs one `change` verb, `publish` only after the tool check and then the compile gate of the own files have answered, the gate telling its stages while it runs. */
export async function runChangeCommandV1(request:ChangeRequestV1):Promise<ChangeOutcomeV1>{
 const compile=compileOfV1(request);
 if(compile===undefined&&GATED_VERBS.has(request.words[0]??"")&&["asked","hold"].includes(guardModeV1(request.root)))return {code:2,lines:[groupTextV1("changeWithoutGate")[request.language]]};
 let waits:string|undefined;
 try{
  if(request.words[0]==="publish"){
   const author=changeAuthorV1(request.environment),group=openGroupsV1(groupEventsV1(request.root)).find(found=>found.pid===0&&found.author===author),members=group?.members.map(row=>row.path);
   if(members!==undefined){
    if(compile!==undefined){await request.journal!.refresh(request.signal);for(const path of members){const bytes=liveBytesV1(request.root,path);if(bytes!==null&&request.journal!.received(path,groupHashV1(bytes))!==true)saveGroupContentV1(request.root,group!.group,path,bytes);}}
    const tool=await request.tools?.settle(members,request.signal);
    if(compile!==undefined&&(tool===undefined||tool.state==="passed")&&missingV1(request.root,members).length===0&&replacedV1(request,group!).length===0){
     const contents=changeContentsV1(request.root,members),earlier=readChangeWishV1(request.root,group!.group),same=earlier!==undefined&&JSON.stringify(earlier.contents)===JSON.stringify(contents);
     writeChangeWishV1(request.root,group!.group,{version:1,author,language:request.language,atMs:same?earlier.atMs:(request.now??Date.now)(),pid:process.pid,told:same&&earlier.told,contents});
     const found=await compile.settle(members,request.signal,event=>request.progress?.(progressLineV1(event)));
     if(found.state==="pending"&&JSON.stringify(changeContentsV1(request.root,members))===JSON.stringify(contents))waits=group!.group;
     else dropChangeWishV1(request.root,group!.group);
     await request.journal!.refresh(request.signal);
    }else if(compile!==undefined)dropChangeWishV1(request.root,group!.group);
   }
  }
  const outcome=runChangeV1(request);
  return waits===undefined?outcome:{...outcome,lines:[...outcome.lines,changeWishTextV1("open")[request.language]]};
 }finally{compile?.stop();}
}

/** 📶️ One line of a running compile gate: its stage, the check it is at, the seconds so far and what the worker printed. */
const progressLineV1=(event:GateProgressV1):string=>[event.stage,event.check,event.cause,`${Math.round(event.elapsedMs/1000)} s`,event.text?.trimEnd()].filter(part=>part!==undefined&&part!=="").join(" · ");

/** ▶️ Runs one `change` verb. Exit code 0 done, 1 the check found something missing, 2 refused. */
export function runChangeV1(request:ChangeRequestV1):ChangeOutcomeV1{
 const {root,language}=request,now=(request.now??Date.now)(),[verb,...rest]=request.words,author=changeAuthorV1(request.environment);
 const say=(key:GroupTextKeyV1,values:Record<string,string|number>={}):string=>groupTextV1(key,values)[language],refused=(key:GroupTextKeyV1,values:Record<string,string|number>={}):ChangeOutcomeV1=>({code:2,lines:[say(key,values)]});
 const inside=(name:string):string=>{const path=relative(root,resolve(request.cwd,name)).replaceAll("\\","/");if(path===""||path.startsWith("..")||isAbsolute(path))throw new GroupRefusalV1("notShared",{path:name});return path;};
 try{
  recoverGroupsV1(root,{...request,mayLeave:found=>mayLeaveV1(request,found),check:paths=>missingV1(root,paths),tool:request.tools&&(paths=>request.tools!.known(paths))});
  const groups=openGroupsV1(groupEventsV1(root)),own=groups.find(group=>group.pid===0&&group.author===author);
  if(verb==="status")return {code:0,lines:[...groups.length===0?[say("changeEmpty")]:groups.map(group=>say("changeListed",{group:group.group,author:group.author,state:group.state,reason:[group.held,...[...group.missing,...group.stale,...group.problems].map(row=>row.path)].filter((part,index,all)=>part!==undefined&&all.indexOf(part)===index).join(" ")||"-",minutes:Math.max(0,Math.floor((now-group.openedMs)/60_000)),paths:group.members.map(row=>row.path).join(", ")})),
   ...releaseCountsV1(groupEventsV1(root)).slice(-7).map(row=>say("changeCounted",{day:row.day,passed:row.passed,unchecked:row.unchecked,byHand:row.byHand,share:Math.round(row.uncheckedShare*100)}))]};
  if(verb==="release"){
   const reason=request.reason?.trim();
   if(!reason)return refused("changeReason");
   const targets=rest.length===0?own===undefined?[]:[own]:rest.map(name=>{const group=groups.find(open=>open.group===name&&(open.author===author||open.author===GUARD_AUTHOR_V1));if(group===undefined)throw new GroupRefusalV1("changeNotYours",{group:name});return group;});
   if(targets.length===0)return refused("changeWhich");
   for(const group of targets)releaseGroupV1(root,group,"group-released",{how:"by-hand",reason:`${author}: ${reason}`},request);
   return {code:0,lines:targets.flatMap(group=>[say("changeReleased",{count:group.members.length,group:group.group,reason}),...keptLinesV1(root,group.group,say)])};
  }
  if(verb==="begin"||verb==="add"){
   if(rest.length===0)return refused("changeUsage");
   if(verb==="begin"&&own!==undefined)return refused("changeOpen",{group:own.group});
   if(verb==="add"&&own===undefined)return refused("changeNone");
   const paths=[...new Set(rest.map(inside))].filter(path=>!own?.members.some(row=>row.path===path));
   if(paths.length===0)return {code:0,lines:[say(begunV1(request),{count:own!.members.length,minutes:Math.ceil((own!.deadlineMs-now)/60_000)})]};
   const before=paths.map(path=>liveBytesV1(root,path)),group=own?.group??`change-${now}-${Math.random().toString(36).slice(2,8)}`;
   paths.forEach((path,index)=>{const bytes=before[index]!;if(bytes===null)return;mkdirSync(dirname(savedOf(root,group,path)),{recursive:true});writeFileSync(savedOf(root,group,path),bytes);});
   const open=holdPathsV1(root,paths,{...request,group,author,pid:0,guard:false,holdMilliseconds:CHANGE_GROUP_POLICY_V1.guardHoldMilliseconds});
   return {code:0,lines:[say(begunV1(request),{count:open.members.length,minutes:Math.round((open.deadlineMs-now)/60_000)})]};
  }
  if(verb!=="publish"&&verb!=="revert")return refused("changeUsage");
  if(own===undefined)return refused("changeNone");
  return verb==="publish"?publishV1(request,own,say):revertV1(request,own,say);
 }catch(error){
  if(!(error instanceof GroupRefusalV1))throw error;
  return refused(error.key,error.values as Record<string,string|number>);
 }
}

/** 🗣️ What `begin` and `add` say: where the compile gate works, a set never leaves by itself unchecked. */
const begunV1=(request:ChangeRequestV1):GroupTextKeyV1=>compileOfV1(request)===undefined?"changeBegun":"changeBegunAsked";

type Say=(key:GroupTextKeyV1,values?:Record<string,string|number>)=>string;

/** 📌️ Names every own text a finished group left outside the tree, with the file and the place. */
const keptLinesV1=(root:string,group:string,say:Say):readonly string[]=>keptTextsV1(root,group).map(row=>say(row.copied?"changeTextKept":"changeTextUnsecured",{path:row.path,place:row.place}));

/** 🙅️ The members the hub refused to send as they are now; asked only where a compile gate works, so nothing changes while the switch is off. */
const refusedV1=(request:ChangeRequestV1,members:readonly string[]):readonly Readonly<{path:string;reason:string}>[]=>compileOfV1(request)===undefined?[]:members.flatMap(path=>{const bytes=liveBytesV1(request.root,path),verdict=bytes===null?undefined:request.journal!.refused?.(path,groupHashV1(bytes));return verdict===undefined?[]:[{path,reason:verdict}];});

/** 🚏️ Whether a held set may leave past the compile gate, which also says how it is counted. */
function mayLeaveV1(request:ChangeRequestV1,group:OpenGroupV1):boolean|Readonly<{how:GroupHowV1;reason:string}>{
 const compile=compileOfV1(request),members=group.members.map(row=>row.path);
 return compile===undefined?true:refusedV1(request,members).length>0?false:compileHowV1(compile.known(members))??false;
}

function publishV1(request:ChangeRequestV1,group:OpenGroupV1,say:Say):ChangeOutcomeV1{
 const members=group.members.map(row=>row.path),missing=missingV1(request.root,members),replaced=replacedV1(request,group),stale=[...group.stale.filter(row=>!replaced.some(other=>other.path===row.path)),...replaced],tool=request.tools?.known(members);
 const compile=missing.length===0&&stale.length===0&&(tool===undefined||tool.state==="passed")?compileOfV1(request)?.known(members):undefined;
 judgeGroupV1(request.root,group,{missing,stale,tool,compile},(request.now??Date.now)());
 if(compile!==undefined&&compileHowV1(compile)===undefined)return {code:1,lines:[...compile.problems.map(row=>say(compile.reason==="lockUnfit"?"changeLockUnfit":"changeCompile",{path:row.path,reason:row.reason.slice(row.reason.indexOf(":")+1)})),...compile.state==="pending"?[say("changeCompileOpen")]:[],say("changeStays")]};
 if(missing.length>0||stale.length>0||tool!==undefined&&tool.state!=="passed")return {code:1,lines:[...missing.map(row=>say("changeMissing",{path:row.reason.split(" <- ")[1]??row.path,missing:row.path})),...stale.map(row=>say("changeMoved",{path:row.path})),...missing.length>0||tool===undefined?[]:tool.state==="red"?tool.problems.map(row=>say("changeTool",{path:row.path,reason:row.reason.split(" <- ")[0]!})):tool.state==="passed"?[]:[say("changeUnchecked",{reason:tool.problems[0]?.reason??tool.state})],say("changeStays")]};
 const held=():ChangeOutcomeV1|undefined=>{
  const rows=refusedV1(request,members);
  if(rows.length===0)return undefined;
  judgeGroupV1(request.root,group,{missing:rows.map(row=>({path:row.path,reason:`new-file-not-sent ${row.reason} <- ${row.path}`})),stale,tool,compile},(request.now??Date.now)());
  return {code:1,lines:[...rows.map(row=>say("changeRefused",row)),say("changeStays")]};
 };
 const before=held();
 if(before)return before;
 if(!releaseGroupV1(request.root,group,"group-released",{how:"unchecked",reason:"published"},{...request,mayLeave:found=>mayLeaveV1(request,found)}))return held()??{code:1,lines:[say("changeCompileOpen"),say("changeStays")]};
 const published=[say("changePublished",{count:group.members.length}),...keptLinesV1(request.root,group.group,say)];
 if(compile?.state==="unchecked")return {code:0,lines:[...published,gateTextV1(compile.reason as Parameters<typeof gateTextV1>[0],{minutes:Math.round(GATE_POLICY_V1.deadlineMs/60_000)})[request.language]]};
 return {code:0,lines:published};
}

function revertV1(request:ChangeRequestV1,group:OpenGroupV1,say:Say):ChangeOutcomeV1{
 const {root}=request,folder=`.cache/f/groups/reverted/${group.group}`;
 for(const row of group.members){
  const current=liveBytesV1(root,row.path),hash=current===null?null:groupHashV1(current);
  if(hash===row.before)continue;
  if(current!==null){mkdirSync(dirname(join(root,folder,row.path)),{recursive:true});writeFileSync(join(root,folder,row.path),current);}
  if(row.before===null)rmSync(join(root,row.path),{force:true});
  else{mkdirSync(dirname(join(root,row.path)),{recursive:true});writeFileSync(join(root,row.path),readFileSync(savedOf(root,group.group,row.path)));}
 }
 releaseGroupV1(root,group,"group-restored",{reason:"reverted"},request);
 return {code:0,lines:[say("changeReverted",{count:group.members.length,folder}),...keptLinesV1(root,group.group,say)]};
}

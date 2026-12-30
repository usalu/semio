/** ✍️ The commands of a change made directly in the tree: `begin` holds the named files before they are edited, `publish` checks that nothing is missing and releases them as one set,
 * `release` lets a set go by hand with a reason, `status` lists every held set and how the sets of the last days left,
 * `revert` puts the versions of `begin` back and keeps what there was. Nothing of an open change leaves the machine; after its hold time a complete change leaves, an incomplete one stays.
 * @see ../🟦️.ts `holdPathsV1` */
import {mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {dirname,isAbsolute,join,relative,resolve} from "node:path";
import {typescriptFactsV1} from "../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {closedSetsV1} from "../🧳️closure/🟦️.ts";
import {CHANGE_GROUP_POLICY_V1,GroupRefusalV1,groupEventsV1,groupHashV1,groupTextV1,holdPathsV1,judgeGroupV1,liveBytesV1,openGroupsV1,recoverGroupsV1,releaseCountsV1,releaseGroupV1,type GroupClockV1,type GroupProblemV1,type GroupTextKeyV1,type OpenGroupV1} from "../🟦️.ts";
import {GUARD_AUTHOR_V1,guardSharedV1,liveViewV1} from "../🛡️guard/🟦️.ts";
import type {ToolGateV1} from "../🧰️tool-gate/🟦️.ts";

export type ChangeRequestV1=Readonly<{root:string;cwd:string;words:readonly string[];language:"en"|"de";environment:Readonly<Record<string,string|undefined>>;reason?:string;tools?:ToolGateV1;signal?:AbortSignal}>&GroupClockV1;
export type ChangeOutcomeV1=Readonly<{code:0|1|2;lines:readonly string[]}>;

/** 👤️ Who makes the change: the agent session of this shell, else the person. */
export const changeAuthorV1=(environment:Readonly<Record<string,string|undefined>>):string=>[environment.SEMIO_AGENT_ID,environment.CLAUDE_CODE_SESSION_ID,environment.CODEX_THREAD_ID].find(value=>value!==undefined&&/^[A-Za-z0-9._-]{1,64}$/u.test(value))??"person";

const savedOf=(root:string,group:string,path:string):string=>join(root,".cache","f","groups",group,"before",groupHashV1(new TextEncoder().encode(path)));
const missingV1=(root:string,paths:readonly string[]):readonly GroupProblemV1[]=>closedSetsV1(paths.map(path=>({path})),{view:liveViewV1(root),facts:typescriptFactsV1,shared:guardSharedV1(root)}).flatMap(set=>set.missing);

/** ⏳️ Runs one `change` verb, `publish` only after the tool check of the own files has answered. */
export async function runChangeCommandV1(request:ChangeRequestV1):Promise<ChangeOutcomeV1>{
 if(request.words[0]==="publish"&&request.tools!==undefined){
  const author=changeAuthorV1(request.environment),own=openGroupsV1(groupEventsV1(request.root)).find(group=>group.pid===0&&group.author===author);
  if(own!==undefined)await request.tools.settle(own.members.map(row=>row.path),request.signal);
 }
 return runChangeV1(request);
}

/** ▶️ Runs one `change` verb. Exit code 0 done, 1 the check found something missing, 2 refused. */
export function runChangeV1(request:ChangeRequestV1):ChangeOutcomeV1{
 const {root,language}=request,now=(request.now??Date.now)(),[verb,...rest]=request.words,author=changeAuthorV1(request.environment);
 const say=(key:GroupTextKeyV1,values:Record<string,string|number>={}):string=>groupTextV1(key,values)[language],refused=(key:GroupTextKeyV1,values:Record<string,string|number>={}):ChangeOutcomeV1=>({code:2,lines:[say(key,values)]});
 const inside=(name:string):string=>{const path=relative(root,resolve(request.cwd,name)).replaceAll("\\","/");if(path===""||path.startsWith("..")||isAbsolute(path))throw new GroupRefusalV1("notShared",{path:name});return path;};
 try{
  recoverGroupsV1(root,{...request,check:paths=>missingV1(root,paths),tool:request.tools&&(paths=>request.tools!.known(paths))});
  const groups=openGroupsV1(groupEventsV1(root)),own=groups.find(group=>group.pid===0&&group.author===author);
  if(verb==="status")return {code:0,lines:[...groups.length===0?[say("changeEmpty")]:groups.map(group=>say("changeListed",{group:group.group,author:group.author,state:group.state,reason:[group.held,...[...group.missing,...group.stale,...group.problems].map(row=>row.path)].filter((part,index,all)=>part!==undefined&&all.indexOf(part)===index).join(" ")||"-",minutes:Math.max(0,Math.floor((now-group.openedMs)/60_000)),paths:group.members.map(row=>row.path).join(", ")})),
   ...releaseCountsV1(groupEventsV1(root)).slice(-7).map(row=>say("changeCounted",{day:row.day,passed:row.passed,unchecked:row.unchecked,byHand:row.byHand,share:Math.round(row.uncheckedShare*100)}))]};
  if(verb==="release"){
   const reason=request.reason?.trim();
   if(!reason)return refused("changeReason");
   const targets=rest.length===0?own===undefined?[]:[own]:rest.map(name=>{const group=groups.find(open=>open.group===name&&(open.author===author||open.author===GUARD_AUTHOR_V1));if(group===undefined)throw new GroupRefusalV1("changeNotYours",{group:name});return group;});
   if(targets.length===0)return refused("changeWhich");
   for(const group of targets)releaseGroupV1(root,group,"group-released",{how:"by-hand",reason:`${author}: ${reason}`},request);
   return {code:0,lines:targets.map(group=>say("changeReleased",{count:group.members.length,group:group.group,reason}))};
  }
  if(verb==="begin"||verb==="add"){
   if(rest.length===0)return refused("changeUsage");
   if(verb==="begin"&&own!==undefined)return refused("changeOpen",{group:own.group});
   if(verb==="add"&&own===undefined)return refused("changeNone");
   const paths=[...new Set(rest.map(inside))].filter(path=>!own?.members.some(row=>row.path===path));
   if(paths.length===0)return {code:0,lines:[say("changeBegun",{count:own!.members.length,minutes:Math.ceil((own!.deadlineMs-now)/60_000)})]};
   const before=paths.map(path=>liveBytesV1(root,path)),group=own?.group??`change-${now}-${Math.random().toString(36).slice(2,8)}`;
   paths.forEach((path,index)=>{const bytes=before[index]!;if(bytes===null)return;mkdirSync(dirname(savedOf(root,group,path)),{recursive:true});writeFileSync(savedOf(root,group,path),bytes);});
   const open=holdPathsV1(root,paths,{...request,group,author,pid:0,guard:false,holdMilliseconds:CHANGE_GROUP_POLICY_V1.guardHoldMilliseconds});
   return {code:0,lines:[say("changeBegun",{count:open.members.length,minutes:Math.round((open.deadlineMs-now)/60_000)})]};
  }
  if(verb!=="publish"&&verb!=="revert")return refused("changeUsage");
  if(own===undefined)return refused("changeNone");
  return verb==="publish"?publishV1(request,own,say):revertV1(request,own,say);
 }catch(error){
  if(!(error instanceof GroupRefusalV1))throw error;
  return refused(error.key,error.values as Record<string,string|number>);
 }
}

type Say=(key:GroupTextKeyV1,values?:Record<string,string|number>)=>string;

function publishV1(request:ChangeRequestV1,group:OpenGroupV1,say:Say):ChangeOutcomeV1{
 const members=group.members.map(row=>row.path),missing=missingV1(request.root,members),tool=request.tools?.known(members);
 judgeGroupV1(request.root,group,{missing,stale:group.stale,tool},(request.now??Date.now)());
 if(missing.length>0||group.stale.length>0||tool!==undefined&&tool.state!=="passed")return {code:1,lines:[...missing.map(row=>say("changeMissing",{path:row.reason.split(" <- ")[1]??row.path,missing:row.path})),...group.stale.map(row=>say("changeMoved",{path:row.path})),...missing.length>0||tool===undefined?[]:tool.state==="red"?tool.problems.map(row=>say("changeTool",{path:row.path,reason:row.reason.split(" <- ")[0]!})):tool.state==="passed"?[]:[say("changeUnchecked",{reason:tool.problems[0]?.reason??tool.state})],say("changeStays")]};
 releaseGroupV1(request.root,group,"group-released",{how:"unchecked",reason:"published"},request);
 return {code:0,lines:[say("changePublished",{count:group.members.length})]};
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
 return {code:0,lines:[say("changeReverted",{count:group.members.length,folder})]};
}

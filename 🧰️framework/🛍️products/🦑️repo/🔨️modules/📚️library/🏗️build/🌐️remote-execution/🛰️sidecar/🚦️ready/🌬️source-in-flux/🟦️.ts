/** 🌬️ Source in flux: a stage that fails on a compile or resolve error in a file a peer changed a moment ago is no failed attempt of this machine, and a stage cuts the live tree only after the replicated tree was quiet. Pure functions over the declared policy.
 * @see ./🧬️schema/🔣️.json
 * @see ./🐍️.py */
import {statSync} from "node:fs";
import {join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const READY_FLUX_POLICY_V1=schema.definitions.Policy.const;
const policy=READY_FLUX_POLICY_V1;

/** 🧾️ The file and error code a stage failed on, with the age of the file: `file` is relative to the checkout root. */
export type ReadySourceInFluxV1=Readonly<{file:string;code:string;ageMs:number}>;

const plainV1=(line:string):string=>line.replace(/\u001b\[[0-9;]*m/gu,"");

/** 🪁️ The path of `file` relative to the checkout `root` (both separators accepted), `null` for a file outside the checkout, in a directory of `ignoredSegments` or an absolute path when the root is unknown; a file of a captured cut (`snapshotRoot`) maps to the same path of the checkout. */
export function readyFluxRelativeV1(file:string,root:string):string|null{
 const path=file.replaceAll("\\","/"),base=root.replaceAll("\\","/").replace(/\/+$/u,""),cut=new RegExp(policy.snapshotRoot,"u").exec(path);
 let relative:string;
 if(cut!==null)relative=path.slice(cut[0].length);
 else if(base!==""&&path.startsWith(`${base}/`))relative=path.slice(base.length+1);
 else if(path.startsWith("/")||/^[A-Za-z]:\//u.test(path))return null;
 else relative=path.replace(/^(?:\.\/)+/u,"");
 if(relative===""||relative.split("/").some(segment=>(policy.ignoredSegments as readonly string[]).includes(segment)))return null;
 return relative;
}

/** 🧾️ One fault the evidence lines name: its error code, the file (relative to the checkout) and whether it is a `replica` fault (a half-applied replica lacks the file). */
export type ReadyFluxFaultV1=Readonly<{file:string;code:string;replica:boolean}>;

type RuleV1=Readonly<{kind:string;pattern:string;code?:string;codeGroup?:number;fileGroup?:number;fileSuffix?:string;replica?:boolean}>;

/** 🔎️ Every fault the evidence lines name in order, whatever the age of its file: the lines are read in order, a `code` rule remembers the error code for the next `file` rule, a `pair` rule carries both; files outside the checkout and in ignored segments are left out.
 * @see ./🧬️schema/🔣️.json */
export function readyFluxFaultsV1(lines:readonly string[],root:string):readonly ReadyFluxFaultV1[]{
 let pending:string|null=null;
 const faults:ReadyFluxFaultV1[]=[],add=(code:string,file:string,replica:boolean)=>{const relative=readyFluxRelativeV1(file,root);if(relative!==null)faults.push({file:relative,code,replica});};
 for(const line of lines.map(plainV1))for(const rule of policy.rules as readonly RuleV1[]){
  const match=new RegExp(rule.pattern,"u").exec(line);
  if(match===null)continue;
  const code=rule.code??match[rule.codeGroup??0]??"";
  if(rule.kind==="code")pending=code;
  else if(rule.kind==="file"){
   if(pending===null)continue;
   add(pending,`${match[rule.fileGroup!]??""}${rule.fileSuffix??""}`,false);
   pending=null;
  }else add(code,`${match[rule.fileGroup!]??""}${rule.fileSuffix??""}`,rule.replica===true);
  break;
 }
 return faults;
}

/** 🌬️ The first fault of the evidence lines whose file changed within `recentMilliseconds`; `ageOf` answers the age of a file or directory (relative to the root) in milliseconds, `null` for one that is not there. A `replica` fault counts as well when the nearest existing directory of its file changed within the window (a module file or manifest that is still arriving) or the replicated tree changed within it (`treeAgeMs`, `null` when unknown). `null` when no fault qualifies, so an error in a file that did not change recently stays a real failure.
 * @see ./🧬️schema/🔣️.json */
export function readySourceInFluxV1(lines:readonly string[],root:string,input:Readonly<{ageOf(relative:string):number|null;treeAgeMs?:number|null}>):ReadySourceInFluxV1|null{
 for(const fault of readyFluxFaultsV1(lines,root)){
  const ages:number[]=[],own=input.ageOf(fault.file);
  if(own!==null)ages.push(own);
  if(fault.replica){
   let directory=fault.file;
   for(let cut=directory.lastIndexOf("/");cut>0;cut=directory.lastIndexOf("/")){
    directory=directory.slice(0,cut);
    const age=input.ageOf(directory);
    if(age!==null){ages.push(age);break;}
   }
   if(input.treeAgeMs!==undefined&&input.treeAgeMs!==null)ages.push(input.treeAgeMs);
  }
  const age=ages.length===0?null:Math.min(...ages);
  if(age!==null&&age<=policy.recentMilliseconds)return {file:fault.file,code:fault.code,ageMs:age};
 }
 return null;
}

/** 🎐️ How long a stage that is about to cut the live tree still waits: zero when the tree is unknown, was quiet for `settleMilliseconds` or the stage waited `settleMaximumMilliseconds` already, else the rest of the quiet window capped by the poll interval. `changedMs` is the time the replicated tree last changed, `waitingSinceMs` the time this wait began.
 * @see ./🧬️schema/🔣️.json */
export function readySettleV1(input:Readonly<{changedMs:number|null;now:number;waitingSinceMs:number|null}>):number{
 if(input.changedMs===null)return 0;
 const quiet=input.now-input.changedMs,held=input.waitingSinceMs===null?0:input.now-input.waitingSinceMs;
 if(quiet>=policy.settleMilliseconds||held>=policy.settleMaximumMilliseconds)return 0;
 return Math.max(1,Math.min(policy.settleMilliseconds-quiet,policy.settleMaximumMilliseconds-held,policy.settlePollMilliseconds));
}

/** 🧭️ The age of a file of the checkout `root` in milliseconds at `now` (modification time, never negative), `null` when it cannot be read: the real `ageOf` of `readySourceInFluxV1`. */
export const readyFluxAgeV1=(root:string,now:number)=>(relative:string):number|null=>{try{return Math.max(0,now-statSync(join(root,...relative.split("/"))).mtimeMs);}catch{return null;}};

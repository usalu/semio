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

/** 🪁️ The path of `file` relative to the checkout `root` (both separators accepted), `null` for a file outside the checkout, in a directory of `ignoredSegments` or an absolute path when the root is unknown. */
export function readyFluxRelativeV1(file:string,root:string):string|null{
 const path=file.replaceAll("\\","/"),base=root.replaceAll("\\","/").replace(/\/+$/u,"");
 let relative:string;
 if(base!==""&&path.startsWith(`${base}/`))relative=path.slice(base.length+1);
 else if(path.startsWith("/")||/^[A-Za-z]:\//u.test(path))return null;
 else relative=path.replace(/^(?:\.\/)+/u,"");
 if(relative===""||relative.split("/").some(segment=>(policy.ignoredSegments as readonly string[]).includes(segment)))return null;
 return relative;
}

/** 🌬️ The first failure of the evidence lines whose file lies in the checkout and changed within `recentMilliseconds`: the lines are read in order, a `code` rule remembers the error code for the next `file` rule, a `pair` rule carries both; `ageOf` answers the age of a file (relative to the root) in milliseconds, `null` for a file that is not there. `null` when no failure names such a file, so an error in a file that did not change recently stays a real failure.
 * @see ./🧬️schema/🔣️.json */
export function readySourceInFluxV1(lines:readonly string[],root:string,input:Readonly<{ageOf(relative:string):number|null}>):ReadySourceInFluxV1|null{
 let pending:string|null=null;
 const judge=(code:string,file:string):ReadySourceInFluxV1|null=>{
  const relative=readyFluxRelativeV1(file,root);
  if(relative===null)return null;
  const age=input.ageOf(relative);
  return age!==null&&age<=policy.recentMilliseconds?{file:relative,code,ageMs:age}:null;
 };
 for(const line of lines.map(plainV1))for(const rule of policy.rules as readonly Readonly<{kind:string;pattern:string;code?:string;codeGroup?:number;fileGroup?:number;fileSuffix?:string}>[]){
  const match=new RegExp(rule.pattern,"u").exec(line);
  if(match===null)continue;
  const code=rule.code??match[rule.codeGroup??0]??"";
  if(rule.kind==="code")pending=code;
  else if(rule.kind==="file"){
   if(pending===null)continue;
   const found=judge(pending,`${match[rule.fileGroup!]??""}${rule.fileSuffix??""}`);
   pending=null;
   if(found!==null)return found;
  }else{
   const found=judge(code,`${match[rule.fileGroup!]??""}${rule.fileSuffix??""}`);
   if(found!==null)return found;
  }
  break;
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

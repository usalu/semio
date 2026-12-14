import {createHash} from "node:crypto";
import {readFileSync,statSync} from "node:fs";
import {resolve} from "node:path";
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {readLandPolicyV1,type LandChangesetV1,type LandEntryV1} from "../🚉️land/🟦️.ts";
import {landRemoteFleetV1,type LandRemotePortV1} from "../🚉️land/🛰️remote/🟦️.ts";
import typecheckTexts from "../🔬️typecheck/📖️texts/🔣️.json" with {type:"json"};
import {readTypecheckPolicyV1,validateTypecheckDocumentV1,type TypecheckResultV1,type TypecheckTouchedV1} from "../🔬️typecheck/🟦️.ts";
import {fleetRunTextV1,type FleetRunLanguageV1} from "./📖️texts/🟦️.ts";
import {bumpOffloadCountersV1} from "../🌐️remote-execution/🚀️offload/📊️counters/🟦️.ts";
import {unreadableAnswerCauseV1} from "./🔎️answer-cause/🟦️.ts";

/** 📐️ The closed policy of the fleet-by-default commands.
 * @see ./🧬️schema/🔣️.json */
export type FleetRunPolicyV1=Readonly<typeof policy>;
/** 🧭️ What the routing decision reads. */
export type FleetRequestV1=Readonly<{command:"typecheck";flags:readonly string[];words:readonly string[];local:boolean;mode?:string}>;
/** 🏁️ Where a call goes and why: `auto` asks an idle worker, every other reason keeps the call here. */
export type FleetDecisionV1=Readonly<{where:"fleet"|"local";reason:"auto"|"forced"|"disabled"|"options";detail:string}>;
/** 📍️ Where a call ran, in every result: on a worker (name, seconds) or here with the reason. */
export type FleetRanV1=Readonly<{where:"fleet"|"local";worker?:string;seconds?:number;reason:string;detail:string}>;

const rules=policy as FleetRunPolicyV1;

/** 🛡️ Reads the policy under its closed schema. */
export function readFleetRunPolicyV1(value:unknown=policy):FleetRunPolicyV1{
 const errors=validateJsonSchemaSubset({$ref:"#/definitions/Policy"},value,schema as never);
 if(errors.length)throw Error("fleet-run-policy-invalid:"+JSON.stringify(errors[0]));
 return value as FleetRunPolicyV1;
}

/** 🛂️ Validates a request, a decision, a ran row or a case table against its closed schema; the problems are returned, never thrown. */
export function validateFleetRunDocumentV1(definition:"Request"|"Decision"|"Ran"|"Cases"|"Policy",value:unknown):readonly string[]{
 return validateJsonSchemaSubset({$ref:`#/definitions/${definition}`},value,schema as never).map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error)));
}

/** 🧮️ Decides where a call goes, first rule first: `--local` keeps it here (`forced`), the offload mode of the machine (which every worker sets for its children) keeps it here (`disabled`), an option the worker run cannot carry keeps it here (`options`, the first such option named), else an idle worker is asked (`auto`). Pure: the independent Python oracle reads the same table. */
export function fleetRouteV1(request:FleetRequestV1,limits:FleetRunPolicyV1=rules):FleetDecisionV1{
 if(request.local)return {where:"local",reason:"forced",detail:"--local"};
 if(request.mode===limits.mode.disabled)return {where:"local",reason:"disabled",detail:limits.mode.variable+"="+limits.mode.disabled};
 const option=request.flags.find(flag=>limits.commands[request.command].localOptions.includes(flag));
 if(option!==undefined)return {where:"local",reason:"options",detail:option};
 return {where:"fleet",reason:"auto",detail:""};
}

const digestOf=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");

/** 🪪️ The identity delta of a call: every named file modified within `identity.recentSeconds` (newest first, at most `maximumEntries`, then by path) as a write whose base and after are the digest of this machine's copy, so the worker proves that its replica holds exactly the caller's bytes (it waits for the replica, else it refuses) and checks them; the one overlay notion the land gate ships. When nothing was modified recently the first named file stands as the sample (a request carries at least one entry); files not modified recently are covered by the replica cut the request carries. */
export function fleetIdentityV1(root:string,files:readonly string[],nowMs:number,limits:FleetRunPolicyV1=rules):LandChangesetV1{
 const known=files.flatMap(path=>{try{const info=statSync(resolve(root,path));return info.isFile()?[{path,time:info.mtimeMs}]:[];}catch{return [];}}),recent=known.filter(row=>nowMs-row.time<=limits.identity.recentSeconds*1000);
 const chosen=(recent.length?recent.sort((left,right)=>right.time-left.time||(left.path<right.path?-1:1)).slice(0,limits.identity.maximumEntries):known.slice(0,1)).sort((left,right)=>left.path<right.path?-1:1),bytes=new Map<string,Uint8Array>(),entries:LandEntryV1[]=[];
 for(const row of chosen){const data=new Uint8Array(readFileSync(resolve(root,row.path))),digest=digestOf(data);bytes.set(row.path,data);entries.push({path:row.path,op:"write",base:digest,after:digest,area:"fleet"});}
 return {stage:{version:1,id:"fleet",lane:"fleet",title:"",bases:Object.fromEntries(entries.map(entry=>[entry.path,entry.base])),deletes:[]},entries,bytes};
}

const NUMBER=new Set(["line","column","files","importers","elsewhere","seconds","errors","drift","found","expected"]);
const templateOf=(template:string):RegExp=>new RegExp("^"+template.replace(/[.*+?^$()|[\]\\]/gu,"\\$&").replace(/\{(\w+)\}/gu,(_,name:string)=>NUMBER.has(name)?`(?<${name}>\\d+(?:\\.\\d+)?)`:`(?<${name}>.+?)`)+"$","u");
const forms=(key:string):RegExp[]=>Object.values((typecheckTexts.messages as Record<string,Record<string,string>>)[key]!).map(templateOf);
const ROW={error:forms("row.error"),undeclared:forms("row.drift.undeclared"),phantom:forms("row.drift.phantom"),arity:forms("row.drift.arity"),passed:forms("totals.passed"),failed:forms("totals.failed")};
const match=(line:string,patterns:readonly RegExp[]):Record<string,string>|undefined=>{for(const pattern of patterns){const found=pattern.exec(line);if(found?.groups!==undefined)return {...found.groups};}return undefined;};

/** 🔬️ Reads the printed result of a `repo typecheck` run (the rows and the totals line of either language, as the command renders them) back into its closed result; `undefined` when the totals line is missing or the result does not satisfy its schema. The tail a worker returns is the last part of its output, so rows cut off at the head are not read: the totals carry the counts. */
export function parseTypecheckTailV1(tail:string):TypecheckResultV1|undefined{
 const limits=readTypecheckPolicyV1(),diagnostics:TypecheckResultV1["diagnostics"][number][]=[],drift:TypecheckResultV1["drift"][number][]=[];let totals:{status:"passed"|"failed";values:Record<string,string>}|undefined;
 const scriptOf=(declaration:string):string=>{const extension=limits.declarationExtensions.find(candidate=>declaration.endsWith(candidate));return extension===undefined?declaration:declaration.slice(0,declaration.length-extension.length)+limits.scriptExtensions[0]!;};
 for(const line of tail.split("\n").map(text=>text.trimEnd())){
  const error=match(line,ROW.error),undeclared=match(line,ROW.undeclared),phantom=match(line,ROW.phantom),arity=match(line,ROW.arity),passed=match(line,ROW.passed),failed=match(line,ROW.failed);
  if(error)diagnostics.push({file:error.file!,line:Number(error.line),column:Number(error.column),code:error.code!,message:error.message!,checked:true});
  else if(undeclared)drift.push({declaration:undeclared.declaration!,script:scriptOf(undeclared.declaration!),kind:"undeclared",name:undeclared.name!});
  else if(phantom)drift.push({declaration:phantom.declaration!,script:phantom.script!,kind:"phantom",name:phantom.name!});
  else if(arity)drift.push({declaration:arity.declaration!,script:arity.script!,kind:"arity",name:arity.name!,found:arity.found!,expected:arity.expected!});
  else if(passed)totals={status:"passed",values:passed};
  else if(failed)totals={status:"failed",values:failed};
 }
 if(totals===undefined)return undefined;
 const number=(name:string):number=>Number(totals!.values[name]??0),result:TypecheckResultV1={version:1,status:totals.status,seconds:number("seconds"),files:number("files"),importers:number("importers"),truncated:false,errors:number("errors"),elsewhere:number("elsewhere"),drift,diagnostics};
 return validateTypecheckDocumentV1("Result",result).length?undefined:result;
}

/** 🗣️ The one line that says where a call ran, in the language of the run. */
export function fleetRanLineV1(command:string,ran:FleetRanV1,language:FleetRunLanguageV1):string{
 if(ran.where==="fleet")return fleetRunTextV1(language,"ran.fleet",{command,worker:ran.worker??"",seconds:ran.seconds??0});
 const known=["forced","disabled","options","no-idle-machine","queue-timeout","no-endpoint","unreadable-result","cancelled"];
 const why=known.includes(ran.reason)?fleetRunTextV1(language,("why."+ran.reason) as never,["disabled","options"].includes(ran.reason)?{detail:ran.detail}:{}):fleetRunTextV1(language,"why.other",{reason:ran.reason,detail:ran.detail});
 return fleetRunTextV1(language,"ran.local",{command,why});
}

/** 🔌️ The seams of the fleet type check: the fleet port (the one the land gate uses), the clock, the progress lines and the cancellation; tests replace them. */
export type FleetTypecheckPortsV1=Readonly<{remote?:LandRemotePortV1;now?:()=>number;notice?:(line:string)=>void;signal?:AbortSignal}>;

/** 🛰️ Runs the type check of a call on an idle worker through the port of the land gate: the named files (and each pair's script and declaration) travel as the identity delta, the worker runs `repo typecheck -- <files>` in its overlay of its own replica, waits for an idle worker at most `wait.seconds` (progress lines, cancellable), and its printed result is read back into the closed result. Never throws and never fails for fleet reasons: every other outcome is a `local` row with the fleet's reason and the caller runs the check here.
 * @see ../🚉️land/🛰️remote/🟦️.ts */
export async function typecheckViaFleetV1(input:Readonly<{root:string;environment:NodeJS.ProcessEnv;touched:TypecheckTouchedV1;language:FleetRunLanguageV1}>,ports:FleetTypecheckPortsV1={},limits:FleetRunPolicyV1=rules):Promise<Readonly<{ran:FleetRanV1;result?:TypecheckResultV1}>>{
 const local=(reason:string,detail=""):Readonly<{ran:FleetRanV1}>=>({ran:{where:"local",reason,detail:detail.slice(0,readLandPolicyV1().gates.remote.detailCharacters)}}),files=[...new Set([...input.touched.check,...input.touched.pairs.flatMap(pair=>[pair.script,pair.declaration])])].sort();
 if(!files.length||files.length>limits.gate.maximumPaths)return local("options","paths");
 try{
  const changeset=fleetIdentityV1(input.root,files,(ports.now??Date.now)(),limits);
  if(!changeset.entries.length)return local("no-files",files[0]);
  const land=readLandPolicyV1(),remote=ports.remote??landRemoteFleetV1(input.root,input.environment,{},{...land,gates:{...land.gates,remote:{...land.gates.remote,waitSeconds:limits.wait.seconds,pollSeconds:limits.wait.pollSeconds}}});
  ports.notice?.(fleetRunTextV1(input.language,"progress.asking",{command:"typecheck"}));
  const done=await remote({gate:{kind:"typecheck",paths:files},changeset,language:input.language,...ports.notice?{notice:ports.notice}:{},...ports.signal?{signal:ports.signal}:{}});
  if(done.kind==="unavailable")return local(done.reason,done.detail);
  const tail=done.tail??done.lines.join("\n"),result=parseTypecheckTailV1(tail),totals=tail.split("\n").some(line=>match(line.trimEnd(),ROW.passed)!==undefined||match(line.trimEnd(),ROW.failed)!==undefined);
  const cause=unreadableAnswerCauseV1({tail,passed:done.passed,totals,parsed:result===undefined?"invalid":(result.status==="passed")===done.passed?"agrees":"disagrees"});
  if(result===undefined||cause!==undefined){const named=cause??"schema-invalid";bumpOffloadCountersV1(input.root,{},"unreadable-result");return local("unreadable-result",named+" "+done.worker);}
  return {ran:{where:"fleet",worker:done.worker,seconds:done.seconds,reason:"auto",detail:""},result};
 }catch(error){return local("fault",String((error as Error)?.message??error));}
}

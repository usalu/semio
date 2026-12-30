/** 🔬️ The cause of a readiness stage run that did not pass: the first real error line of its output, how it ended (exit status or signal), who stopped it and the bilingual sentence, so no failed, stalled, interrupted or cancelled run is ever fixed blind; the readiness loop records it in the timed run of `ready-timings.json`.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️vectors.json
 * @see ./🐍️.py
 * @see ../🧬️schema/🔣️.json `StageCause` */
import {cutCodePoints} from "../../../../../../🚧️blockers/✂️text/🟦️.ts";
import {readyFluxRelativeV1} from "../🌬️source-in-flux/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const P=schema.definitions.CausePolicy.const;
type RuleV1=Readonly<{rank:number;regex:RegExp;render:string;next:boolean;then:readonly RegExp[];path:boolean}>;
const ERRORS:readonly RuleV1[]=(P.errorPatterns as readonly Readonly<{rank:number;pattern:string;render?:string;next?:boolean;then?:readonly string[];path?:boolean}>[]).map(row=>({rank:row.rank,regex:new RegExp(row.pattern,"u"),render:row.render??"{1}",next:row.next===true,then:(row.then??[]).map(pattern=>new RegExp(pattern,"u")),path:row.path===true}));
const WRAPPERS=P.wrapperPatterns.map(pattern=>new RegExp(pattern,"u")),WAITS=P.waitingPatterns.map(row=>({regex:new RegExp(row.pattern,"u"),key:row.key})),ANSI=new RegExp(P.ansi,"gu"),TAIL=new RegExp(P.bilingualTail,"u");
const fill=(text:string,values:Readonly<Record<string,string>>):string=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>values[key]??"");
const groups=(match:RegExpExecArray):Record<string,string>=>Object.fromEntries(match.slice(1).map((value,at)=>[String(at+1),value??""]));
const english=(text:string):string=>text.replace(TAIL,"").trim();
const rowsOf=(lines:readonly string[]):string[]=>lines.map(line=>line.replace(ANSI,"")).filter(row=>row.trim().length>0);
const wrapper=(row:string):boolean=>WRAPPERS.some(regex=>regex.test(row));
const matched=(rule:RuleV1,rows:readonly string[],index:number):RegExpExecArray|null=>rule.then.every((regex,at)=>regex.test(rows[index+1+at]??""))?rule.regex.exec(rows[index]!):null;

/** 🧭️ What ended a run. */
export type ReadyStageCauseKindV1="error"|"exit"|"signal"|"stalled"|"timeout"|"cancelled"|"warden"|"no-output";
/** 🛑️ Who stopped a run. */
export type ReadyStageStopperV1="supervisor"|"warden"|"timeout"|"cancel"|"outside";
/** 🔬️ The cause of one stage run: `summary` is the stable English text its blocker is keyed on, `en` and `de` the full sentences. */
export type ReadyStageCauseV1=Readonly<{kind:ReadyStageCauseKindV1;firstError:string|null;exitCode:number|null;signal:string|null;stoppedBy:ReadyStageStopperV1|null;summary:string;en:string;de:string}>;
/** 🧾️ The facts of one run the cause is read from: its output lines in order, exit status, signal, outcome, the sender kind and stop reason the supervisor recorded, the warden cancel and the run's seconds (`null` when unknown). */
export type ReadyStageCauseInputV1=Readonly<{lines:readonly string[];exit:number|null;signal:string|null;outcome:string;sender?:string|null;stopReason?:string|null;warden?:Readonly<{reason:string;megabytes:number}>|null;seconds:number|null;root?:string}>;

/** 📜️ The declared policy (patterns and texts). */
export const READY_STAGE_CAUSE_POLICY_V1=P;
/** 🧬️ The schema of the cause. */
export const READY_STAGE_CAUSE_SCHEMA_V1=schema;

/** 🛑️ Who stopped a run: the host warden when it cancelled the run, else the recorded stop reason, else the sender kind, else what the outcome implies (a stall is the supervisor's, a timeout the deadline's, an interruption came from outside), else nobody. */
export function readyStageStopperV1(input:Pick<ReadyStageCauseInputV1,"outcome"|"sender"|"stopReason"|"warden">):ReadyStageStopperV1|null{
 const pick=(table:Readonly<Record<string,string>>,key:string|null|undefined)=>key==null?undefined:table[key] as ReadyStageStopperV1|undefined;
 return input.warden!=null?"warden":pick(P.stopReasons,input.stopReason)??pick(P.senders,input.sender)??pick(P.outcomeStoppers,input.outcome)??null;
}

/** 📂️ The files of the checkout `root` that the output lines name as missing (a `path` rule of `errorPatterns`), in order. */
export function readyStageMissingFilesV1(lines:readonly string[],root:string):readonly string[]{
 const rows=rowsOf(lines),rules=ERRORS.filter(rule=>rule.path);
 return rows.flatMap((_,index)=>rules.flatMap(rule=>{const match=matched(rule,rows,index),file=match===null?null:readyFluxRelativeV1(match[1]!,root);return file===null?[]:[file];}));
}

/** 🎯️ The first real error of output lines: every non-wrapper line is matched against the declared error patterns (the first matching pattern gives its rank and rendering), the lowest rank wins and the earliest line among equals; the German tail of a bilingual line is dropped. `null` when no line is an error. */
export function readyStageFirstErrorV1(lines:readonly string[],root:string=""):string|null{
 const rows=rowsOf(lines);
 let rank=Infinity,found:string|null=null;
 for(const [index,row] of rows.entries()){
  if(wrapper(row))continue;
  for(const rule of ERRORS){
   const match=matched(rule,rows,index);
   if(match===null)continue;
   const values=groups(match),text=rule.rank<rank?english(fill(rule.render,rule.path?{...values,"1":readyFluxRelativeV1(values["1"]!,root)??values["1"]!}:values)+(rule.next&&rows[index+1]!==undefined?`: ${rows[index+1]!.trim()}`:"")):"";
   if(text.length>0){rank=rule.rank;found=cutCodePoints(text,P.maximumErrorCharacters);}
   break;
  }
 }
 return found;
}

/** ⏳️ The last line that says something, read from the end: a waiting line (with its stable key) or a line that is no wrapper; `null` when the output holds neither. */
export function readyStageLastLineV1(lines:readonly string[]):Readonly<{line:string;key:string;waiting:boolean}>|null{
 for(const row of rowsOf(lines).reverse()){
  const line=cutCodePoints(english(row),P.maximumLineCharacters);
  for(const rule of WAITS){const match=rule.regex.exec(row);if(match!==null)return {line,key:fill(rule.key,groups(match)).trim(),waiting:true};}
  if(!wrapper(row))return {line,key:line,waiting:false};
 }
 return null;
}

/** 🔬️ The cause of one run: the stopper decides the kind when there is one (stalled, timeout, cancelled, warden, signal from outside); otherwise the first real error, then a signal, then the last line with the exit status, then "no output". The sentences carry the seconds and the whole last line, the summary only stable keys. */
export function readyStageCauseV1(input:ReadyStageCauseInputV1):ReadyStageCauseV1{
 const stoppedBy=readyStageStopperV1(input),firstError=readyStageFirstErrorV1(input.lines,input.root),last=readyStageLastLineV1(input.lines);
 const kind=(stoppedBy!==null?P.kinds[stoppedBy]:firstError!==null?"error":input.signal!==null?"signal":last===null?"no-output":"exit") as ReadyStageCauseKindV1;
 const variant=last?.waiting===true?"waiting":firstError!==null?"error":last!==null?"line":"none",unknown=P.texts.unknown;
 const values=(language:"en"|"de",stable:boolean):Record<string,string>=>{
  const line=variant==="error"?firstError!:stable?last?.key??"":last?.line??"";
  return {error:firstError??"",line:stable?last?.key??"":last?.line??"",detail:fill(P.texts.detail[variant][language],{line}),seconds:input.seconds===null?unknown:String(input.seconds),reason:input.warden?.reason??unknown,megabytes:input.warden==null?unknown:String(input.warden.megabytes),
   ending:input.exit!==null?fill(P.texts.ending.exit[language],{exit:String(input.exit)}):input.signal!==null?fill(P.texts.ending.signal[language],{signal:input.signal}):P.texts.ending.none[language]};
 };
 return Object.freeze({kind,firstError,exitCode:input.exit,signal:input.signal,stoppedBy,summary:fill(P.texts.summaries[kind],values("en",true)).trim(),en:fill(P.texts.kinds[kind].en,values("en",false)).trim(),de:fill(P.texts.kinds[kind].de,values("de",false)).trim()});
}

/** 🖋️ The bilingual cause line a failed or stalled stage's log ends with. */
export const readyStageCauseLineV1=(cause:ReadyStageCauseV1):string=>`${fill(P.texts.line.en,{text:cause.en})} / ${fill(P.texts.line.de,{text:cause.de})}`;

/** 🏃️ The cause of a run result of the readiness loop: its fault line first when the output lacks it, then its failure lines (else its tail), then the extra lines the loop knows (a wrong compiler), with the recorded sender, stop reason (else the stop the flags imply) and warden cancel. */
export function readyStageCauseOfRunV1(run:Readonly<{tail:readonly string[];failure?:readonly string[];fault?:string;exit:number|null;signal?:string|null;sender?:string;stopBy?:Readonly<{reason:string}>;wardenCancel?:Readonly<{reason:string;megabytes:number}>;timedOut:boolean;cancelled:boolean;stalled:boolean;startedMs:number}>,outcome:string,endedMs:number,extra:readonly string[]=[],root:string=""):ReadyStageCauseV1{
 const output=run.failure??run.tail,lines=[...run.fault!==undefined&&!output.includes(run.fault)?[run.fault]:[],...output,...extra];
 const stopReason=run.stopBy?.reason??(run.timedOut?"timeout":run.cancelled?"cancel":run.stalled?"stall":null);
 return readyStageCauseV1({lines,exit:run.exit,signal:run.signal??null,outcome,sender:run.sender??null,stopReason,warden:run.wardenCancel??null,seconds:Math.max(0,Math.round((endedMs-run.startedMs)/1000)),root});
}

/** 🩹️ The cause of a recorded stage failure (no run at hand: degraded readiness): its fault and tail lines, exit and signal, the stopper its failure code implies, no seconds. */
export function readyStageCauseOfFailureV1(failure:Readonly<{code:string;exit:number|null;signal?:string|null;tail:readonly string[];fault?:string}>,root:string=""):ReadyStageCauseV1{
 const lines=[...failure.fault!==undefined&&!failure.tail.includes(failure.fault)?[failure.fault]:[],...failure.tail];
 return readyStageCauseV1({lines,exit:failure.exit,signal:failure.signal??null,outcome:failure.code,seconds:null,root});
}

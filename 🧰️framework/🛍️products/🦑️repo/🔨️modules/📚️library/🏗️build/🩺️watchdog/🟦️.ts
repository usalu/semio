import policyData from"./🔣️.json"with{type:"json"};
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{validateJsonSchemaSubset}from"../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{noticeLanguagesV1}from"../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";

/** 🩺️ Stuck-operation watchdog: every long operation declares its stages with a time budget and registers the stage it is in; a pure scan names each operation that stays in one stage beyond its budget (stuck, slow, orphaned) in English and German, and a cancel-first step runner makes every step check cancellation before it does any work.
 * @see ./🧬️schema/🔣️.json the records, ./🔣️.json the budgets and the EN/DE texts, ./🗄️store/🟦️.ts the registry, ./🚢️fleet/🟦️.ts the fleet status adapter */
export type WatchLanguageV1="en"|"de";
export type WatchPolicyV1=Readonly<typeof policyData>;
export type WatchStageV1=Readonly<{id:string;budgetMilliseconds:number}>;
export type WatchEnteredV1=Readonly<{id:string;enteredAtMilliseconds:number;budgetMilliseconds:number;declared:boolean}>;
export type WatchLeftV1=Readonly<{id:string;enteredAtMilliseconds:number;leftAtMilliseconds:number}>;
export type WatchOutcomeV1="ok"|"failed"|"cancelled";
export type WatchOperationV1=Readonly<{version:1;id:string;kind:string;agent:string;pid:number;startedAtMilliseconds:number;declared:readonly WatchStageV1[];stage:WatchEnteredV1|null;beatAtMilliseconds:number;progress:Readonly<{done:number;total:number|null}>|null;history:readonly WatchLeftV1[];endedAtMilliseconds:number|null;outcome:WatchOutcomeV1|null}>;
export type WatchStateV1="slow"|"stuck"|"orphaned";
export type WatchFindingV1=Readonly<{version:1;operation:string;kind:string;agent:string;pid:number;stage:string;state:WatchStateV1;inStageMilliseconds:number;budgetMilliseconds:number;overMilliseconds:number;quietMilliseconds:number;declared:boolean;message:Readonly<{en:string;de:string}>}>;
export type WatchFleetFindingV1=Readonly<{id:"operation-stuck"|"operation-slow"|"operation-orphaned";severity:"alert"|"warn";subject:string;values:Readonly<Record<string,string|number>>;text:string}>;
export type WatchDocumentV1="Operation"|"Finding"|"FleetFinding"|"Policy";

export const watchPolicyV1:WatchPolicyV1=policyData;

/** ✅️ Validates a document against the closed schema; an empty list means valid. */
export function validateWatchDocumentV1(definition:WatchDocumentV1,value:unknown):readonly string[]{
 return validateJsonSchemaSubset({$ref:`#/definitions/${definition}`},value,schema as never).map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error)));
}

/** 🗣️ The languages to answer in: the chosen one, else both (no default language). */
export const watchLanguagesV1=(environment:Readonly<Record<string,string|undefined>>=process.env,policy:WatchPolicyV1=watchPolicyV1):readonly WatchLanguageV1[]=>noticeLanguagesV1(policy.languages as unknown as readonly WatchLanguageV1[],environment);

/** ⏱️ `1 h 02 min 03 s` / `1 Std. 02 Min. 03 s`; below a minute only seconds; milliseconds are cut off. */
export function watchDurationV1(language:WatchLanguageV1,milliseconds:number,policy:WatchPolicyV1=watchPolicyV1):string{
 const total=Math.max(0,Math.floor(milliseconds/1000)),hours=Math.floor(total/3600),minutes=Math.floor(total%3600/60),seconds=total%60,pad=(value:number)=>String(value).padStart(2,"0");
 const hour=policy.texts.unitHour[language],minute=policy.texts.unitMinute[language],second=policy.texts.unitSecond[language];
 if(hours>0)return`${hours} ${hour} ${pad(minutes)} ${minute} ${pad(seconds)} ${second}`;
 if(minutes>0)return`${minutes} ${minute} ${pad(seconds)} ${second}`;
 return`${seconds} ${second}`;
}

const fill=(template:string,values:Readonly<Record<string,string|number>>):string=>template.replace(/\{(\w+)\}/gu,(_all,key:string)=>String(values[key]??"?"));

/** 📣️ The bilingual sentence of a finding: what is stuck, where, for how long against which budget; a stage without a declared budget says so. */
export function watchMessageV1(state:WatchStateV1,operation:WatchOperationV1,stage:WatchEnteredV1,now:number,policy:WatchPolicyV1=watchPolicyV1):Readonly<{en:string;de:string}>{
 const inStage=Math.max(0,now-stage.enteredAtMilliseconds),quiet=Math.max(0,now-operation.beatAtMilliseconds),texts=policy.texts as unknown as Record<string,Readonly<{en:string;de:string}>>;
 const say=(language:WatchLanguageV1):string=>{
  const values={operation:operation.id,kind:operation.kind,agent:operation.agent,pid:operation.pid,stage:stage.id,inStage:watchDurationV1(language,inStage,policy),budget:watchDurationV1(language,stage.budgetMilliseconds,policy),quiet:watchDurationV1(language,quiet,policy)};
  const main=fill(texts[state]![language],values);
  return stage.declared?main:`${main} (${fill(texts.undeclared![language],values)})`;
 };
 return{en:say("en"),de:say("de")};
}

const RANK:Record<WatchStateV1,number>={orphaned:0,stuck:1,slow:2};

/** 🔎️ The pure scan. An unfinished operation is orphaned when its process is gone and it was silent for the grace, else stuck when it is over its stage budget and silent for the quiet window, else slow when it is over budget but alive and progressing; everything else is fine and not named. */
export function scanWatchV1(records:readonly WatchOperationV1[],now:number,options:Readonly<{alive:(pid:number)=>boolean;policy?:WatchPolicyV1}>):readonly WatchFindingV1[]{
 const policy=options.policy??watchPolicyV1,found:WatchFindingV1[]=[];
 for(const operation of records){
  if(operation.endedAtMilliseconds!==null||operation.stage===null)continue;
  const stage=operation.stage,inStage=Math.max(0,now-stage.enteredAtMilliseconds),quiet=Math.max(0,now-operation.beatAtMilliseconds),over=Math.max(0,inStage-stage.budgetMilliseconds);
  let state:WatchStateV1|undefined;
  if(quiet>=policy.scan.orphanGraceMilliseconds&&!options.alive(operation.pid))state="orphaned";
  else if(inStage>stage.budgetMilliseconds)state=quiet>=policy.scan.quietMilliseconds?"stuck":"slow";
  if(state===undefined)continue;
  found.push({version:1,operation:operation.id,kind:operation.kind,agent:operation.agent,pid:operation.pid,stage:stage.id,state,inStageMilliseconds:inStage,budgetMilliseconds:stage.budgetMilliseconds,overMilliseconds:over,quietMilliseconds:quiet,declared:stage.declared,message:watchMessageV1(state,operation,stage,now,policy)});
 }
 return found.sort((left,right)=>RANK[left.state]-RANK[right.state]||right.overMilliseconds-left.overMilliseconds||(left.operation<right.operation?-1:left.operation>right.operation?1:0));
}

/** 📜️ The lines of the status text in the given languages; with nothing stuck the single line says so. */
export function renderWatchV1(languages:readonly WatchLanguageV1[],findings:readonly WatchFindingV1[],policy:WatchPolicyV1=watchPolicyV1):readonly string[]{
 const labelled=languages.length>1,lines:string[]=[];
 if(findings.length===0){for(const language of languages)lines.push((labelled?language.toUpperCase()+": ":"")+policy.texts.none[language]);return lines;}
 for(const finding of findings)for(const language of languages)lines.push((labelled?language.toUpperCase()+": ":"")+finding.message[language]);
 return lines;
}

/** 🚢️ The findings in the shape of the fleet status `Finding` rows (id, severity, subject, values, text in one language). */
export function fleetFindingsOfWatchV1(findings:readonly WatchFindingV1[],language:WatchLanguageV1,policy:WatchPolicyV1=watchPolicyV1):readonly WatchFleetFindingV1[]{
 return findings.map(finding=>{
  const row=policy.findings[finding.state];
  return{id:row.id as WatchFleetFindingV1["id"],severity:row.severity as WatchFleetFindingV1["severity"],subject:`${finding.agent} ${finding.operation}`,values:{operation:finding.operation,kind:finding.kind,agent:finding.agent,stage:finding.stage,pid:finding.pid,inStage:watchDurationV1(language,finding.inStageMilliseconds,policy),budget:watchDurationV1(language,finding.budgetMilliseconds,policy)},text:finding.message[language]};
 });
}

/** 🛑 Raised by a step that found its operation cancelled; the step did no work. */
export class WatchCancelledErrorV1 extends Error{
 readonly code="cancelled";
 readonly stage: string;
 readonly operation: string;
 constructor(stage:string,operation:string,text:Readonly<{en:string;de:string}>){super(`${text.en} / ${text.de}`); this.stage=stage;this.operation=operation;this.name="WatchCancelledErrorV1";}
}

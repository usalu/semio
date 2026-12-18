/** 📣️ The readiness supervisor's blocker reports: every failed stage and every degraded readiness becomes a fleet-scoped blocker of the blockers domain, one blocker per fault across workers (volatile parts normalized away), reported once per supervisor epoch, and a failing report never fails the supervisor.
 * @see ./🧬️schema/🔣️.json
 * @see ../../../../../../🚧️blockers/🟦️.ts */
import {Blockers,fingerprint,type ReportRequest} from "../../../../../../🚧️blockers/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.ReportPolicy.const;
const fill=(text:string,values:Readonly<Record<string,string>>):string=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>values[key]??"");

/** 🧾️ One stage outcome the supervisor saw: the stage, whether it failed or left readiness degraded, its outcome code, attempts, exit status and the last log lines. */
export type ReadyBlockerOccurrenceV1=Readonly<{stage:string;state:"failed"|"degraded";code:string;attempts:number;exit:number|null;lines:readonly string[]}>;

/** 🔌️ The effects of a reporter: the origin it reports for, a line to the supervisor log, a deferral of the report and its submission to the blockers store. */
export type ReadyBlockerPortsV1=Readonly<{origin:string;say(line:string):void;schedule(run:()=>void):void;submit(request:ReportRequest&Readonly<{evidence:readonly string[]}>):unknown}>;

/** 🧼️ The normalized blocker summary of one stage failure line: the declared rules strip time stamps, references, process ids, paths and digests; an empty result falls back to the outcome code. */
export function readyBlockerSummaryV1(line:string,code:string):string{
 const text=policy.summaryRules.reduce((value,rule)=>value.replace(new RegExp(rule.pattern,"gu"),rule.replacement),line).trim().slice(0,policy.maximumSummaryCharacters).trim();
 return text.length>0?text:code;
}

/** 🎯️ The cause line of a stage's last log lines: the last line matching a declared cause pattern, else the last non-empty line that is no declared noise (run endings, exit codes, records, disk facts), else the last non-empty line. */
export function readyBlockerCauseV1(lines:readonly string[]):string{
 const rows=[...lines].reverse().filter(row=>row.trim().length>0),test=(patterns:readonly string[],row:string)=>patterns.some(pattern=>new RegExp(pattern,"u").test(row));
 return rows.find(row=>test(policy.causePatterns,row))??rows.find(row=>!test(policy.noisePatterns,row))??rows[0]??"";
}

/** 📮️ The fleet-scoped blocker report of one occurrence (blocking when the stage failed, degrading when readiness is degraded) with its bilingual suggestion and store evidence, or null for an outcome that is no fault. */
export function readyBlockerRequestV1(origin:string,occurrence:ReadyBlockerOccurrenceV1):(ReportRequest&{area:string;evidence:string[]})|null{
 if(policy.ignoredCodes.includes(occurrence.code))return null;
 const values={origin,stage:occurrence.stage},log=fill(policy.logPath,values),record=fill(policy.recordPath,values),line=readyBlockerCauseV1(occurrence.lines);
 const suggestion=`${fill(policy.texts.suggestion.en,{log,stage:occurrence.stage})} / ${fill(policy.texts.suggestion.de,{log,stage:occurrence.stage})}`;
 return {agent:policy.agent,summary:readyBlockerSummaryV1(line,occurrence.code),detail:occurrence.lines.slice(-policy.maximumDetailLines).join("\n"),category:policy.category,severity:policy.severities[occurrence.state],area:`${policy.areaPrefix} ${occurrence.stage}`,suggestion:{summary:suggestion,kind:policy.suggestionKind,scope:policy.scope},evidence:[log,record]};
}

/** 📣️ A reporter that submits each distinct fault and severity once per epoch (the reporter's lifetime), deferred through `schedule`, and only says a failure of its own. */
export function createReadyBlockerReporterV1(ports:ReadyBlockerPortsV1):(occurrence:ReadyBlockerOccurrenceV1)=>void{
 const reported=new Set<string>();
 const failed=(error:unknown)=>{try{const reason=String((error as Error)?.message??error);ports.say(`${fill(policy.texts.failed.en,{reason})} / ${fill(policy.texts.failed.de,{reason})}`);}catch{}};
 return occurrence=>{
  try{
   const request=readyBlockerRequestV1(ports.origin,occurrence);
   if(request===null)return;
   const key=`${fingerprint(request.category,request.area,request.summary)}:${request.severity}`;
   if(reported.has(key))return;
   reported.add(key);
   ports.schedule(()=>{try{const outcome=ports.submit(request);if(outcome instanceof Promise)outcome.catch(failed);}catch(error){failed(error);}});
  }catch(error){failed(error);}
 };
}

/** 🏭️ The reporter of a running supervisor: submits to the blockers of the worktree `root` for `origin` after the current turn of the event loop. */
export function createRealReadyBlockerReporterV1(input:Readonly<{root:string;origin:string;say(line:string):void}>):(occurrence:ReadyBlockerOccurrenceV1)=>void{
 return createReadyBlockerReporterV1({origin:input.origin,say:input.say,schedule:run=>{setImmediate(run);},submit:request=>new Blockers(input.root,input.origin).report({...request,evidence:[...request.evidence]})});
}

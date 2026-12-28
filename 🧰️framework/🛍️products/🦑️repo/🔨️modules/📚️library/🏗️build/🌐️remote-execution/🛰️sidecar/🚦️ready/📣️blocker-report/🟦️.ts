/** 📣️ The readiness supervisor's blocker reports: every failed stage and every degraded readiness becomes a fleet-scoped blocker of the blockers domain keyed on the stage run's cause, one blocker per cause across workers (volatile parts normalized away, whatever the stage), reported once per supervisor epoch, and a failing report never fails the supervisor.
 * @see ./🧬️schema/🔣️.json
 * @see ../🔬️stage-cause/🟦️.ts
 * @see ../🧬️schema/🔣️.json `Timings`
 * @see ../../../../../../🚧️blockers/🟦️.ts */
import {Blockers,cutCodePoints,fingerprint,type ReportRequest} from "../../../../../../🚧️blockers/🟦️.ts";
import {readyStageCauseLineV1,type ReadyStageCauseV1} from "../🔬️stage-cause/🟦️.ts";
import ready from "../🧬️schema/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.ReportPolicy.const;
const plain=(row:string):string=>row.replace(new RegExp(policy.ansi,"gu"),"");
const fill=(text:string,values:Readonly<Record<string,string>>):string=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>values[key]??"");

/** 🧾️ One stage outcome the supervisor saw: the stage, whether it failed or left readiness degraded, its outcome code, attempts, exit status, the cause of the run and the last log lines. */
export type ReadyBlockerOccurrenceV1=Readonly<{stage:string;state:"failed"|"degraded"|"in-flux"|"deferred";code:string;attempts:number;exit:number|null;cause:ReadyStageCauseV1;lines:readonly string[];file?:string;errorCode?:string}>;

/** 🔌️ The effects of a reporter: the origin it reports for, a line to the supervisor log, a deferral of the report and its submission to the blockers store. */
export type ReadyBlockerPortsV1=Readonly<{origin:string;say(line:string):void;schedule(run:()=>void):void;submit(request:ReportRequest&Readonly<{evidence:readonly string[]}>):unknown;now?():number;firstSeen?(fingerprint:string):number|undefined;writerOf?(file:string):string|undefined|Promise<string|undefined>}>;

/** 🧼️ The normalized blocker summary of one stage failure line: the declared rules strip time stamps, references, process ids, paths, digests and sizes; an empty result falls back to the outcome code. */
export function readyBlockerSummaryV1(line:string,code:string):string{
 const text=cutCodePoints(policy.summaryRules.reduce((value,rule)=>value.replace(new RegExp(rule.pattern,"gu"),rule.replacement),line).trim(),policy.maximumSummaryCharacters).trim();
 return text.length>0?text:code;
}

/** 🎯️ The cause line of a stage's last log lines: the last line matching a declared cause pattern, else the last non-empty line that is no declared noise (run endings, exit codes, records, disk facts), else the last non-empty line. A cause that only names the command and its exit status (an opaque pattern: executable and script paths and `failed (1)`) gives way to the nearest line before it that is no declared noise, because that is what the failed command said; an umbrella line (`error: could not compile`, `error: aborting due to`: it names the crate and the number of errors, never the error) gives way to the nearest specific cause line before it, so different compile errors are different blockers. */
export function readyBlockerCauseV1(lines:readonly string[]):string{
 const rows=[...lines].reverse().map(plain).filter(row=>row.trim().length>0),test=(patterns:readonly string[],row:string)=>patterns.some(pattern=>new RegExp(pattern,"u").test(row));
 const index=rows.findIndex(row=>test(policy.causePatterns,row));
 if(index<0)return rows.find(row=>!test(policy.noisePatterns,row))??rows[0]??"";
 const found=rows[index]!;
 if(test(policy.umbrellaPatterns,found))return rows.slice(index+1).find(row=>test(policy.causePatterns,row)&&!test(policy.umbrellaPatterns,row)&&!test(policy.opaquePatterns,row))??found;
 return test(policy.opaquePatterns,found)?rows.slice(index+1).find(row=>!test(policy.noisePatterns,row)&&!test(policy.opaquePatterns,row))??found:found;
}

/** 📮️ The fleet-scoped blocker report of one occurrence (blocking when the stage failed, degrading when readiness is degraded), keyed on the normalized stable summary of the run's cause, with the cause in the detail and the bilingual suggestion and store evidence (log, record, the worker's timed runs with their causes), or null for an outcome that is no fault. */
export function readyBlockerRequestV1(origin:string,occurrence:ReadyBlockerOccurrenceV1):(ReportRequest&{area:string;evidence:string[]})|null{
 if(policy.ignoredCodes.includes(occurrence.code))return null;
 const values={origin,stage:occurrence.stage,file:ready.definitions.Policy.const.timingsName},log=fill(policy.logPath,values),record=fill(policy.recordPath,values),timings=fill(policy.timingsPath,values),cause=occurrence.cause;
 const suggestion=`${fill(policy.texts.suggestion.en,{log,timings,stage:occurrence.stage,cause:cause.en})} / ${fill(policy.texts.suggestion.de,{log,timings,stage:occurrence.stage,cause:cause.de})}`;
 return {agent:policy.agent,summary:readyBlockerSummaryV1(cause.summary,occurrence.code),detail:[readyStageCauseLineV1(cause),`${fill(policy.texts.stage.en,{stage:occurrence.stage})} / ${fill(policy.texts.stage.de,{stage:occurrence.stage})}`,...occurrence.lines.slice(-policy.maximumDetailLines)].join("\n"),category:policy.category,severity:policy.severities[occurrence.state==="in-flux"||occurrence.state==="deferred"?"failed":occurrence.state],area:policy.area,suggestion:{summary:suggestion,kind:policy.suggestionKind,scope:policy.scope},evidence:[log,record,timings]};
}

/** 🌬️ The severity of a source-in-flux fault: `friction` while it is young, `blocking` once the blocker of the fault was first seen `persistMilliseconds` ago (`firstSeenMs` is `null` for a fault seen the first time). */
export function readyBlockerFluxPersistingV1(firstSeenMs:number|null,nowMs:number):boolean{return firstSeenMs!==null&&nowMs-firstSeenMs>=policy.inFlux.persistMilliseconds;}

/** 🌬️ The fleet-scoped blocker report of a failure that is source in flux: one blocker per failing file and error code, whatever the worker, stage or attempt (the summary names only file and code), `friction` while young and `blocking` when it persists (a different summary, so the persisting report is a blocker of its own); the detail names the file, the error code and, when known, the last writer origin. `null` for an occurrence without a file. */
export function readyBlockerFluxRequestV1(origin:string,occurrence:ReadyBlockerOccurrenceV1,input:Readonly<{persisting:boolean;writer?:string}>):(ReportRequest&{area:string;evidence:string[]})|null{
 if(occurrence.file===undefined||occurrence.errorCode===undefined)return null;
 const texts=policy.inFlux.texts,values={origin,stage:occurrence.stage,file:occurrence.file,code:occurrence.errorCode,minutes:String(Math.round(policy.inFlux.persistMilliseconds/60000))},log=fill(policy.logPath,values),record=fill(policy.recordPath,values);
 const state=input.persisting?"persisting":"watching",suggestion=`${fill(texts.suggestion.en,values)} / ${fill(texts.suggestion.de,values)}`;
 const detail=[`${fill(texts.detail.en,values)} / ${fill(texts.detail.de,values)}`,...input.writer===undefined?[]:[`${fill(texts.writer.en,{origin:input.writer})} / ${fill(texts.writer.de,{origin:input.writer})}`],...occurrence.lines.slice(-policy.maximumDetailLines)].join("\n");
 return {agent:policy.agent,summary:fill(texts.summary[state],values),detail,category:policy.category,severity:policy.inFlux.severities[state],area:policy.area,suggestion:{summary:suggestion,kind:policy.suggestionKind,scope:policy.scope},evidence:[log,record,occurrence.file]};
}

/** 🛌️ The fleet-scoped `friction` blocker of a promotion that stayed deferred for memory past the declared duration: one blocker for every worker and stage (the summary names no stage), with the bilingual detail, the suggestion and the evidence of the worker record.
 * @see ../🛌️promotion-deferred/🧬️schema/🔣️.json */
export function readyBlockerDeferredRequestV1(origin:string,occurrence:ReadyBlockerOccurrenceV1):ReportRequest&{area:string;evidence:string[]}{
 const texts=policy.deferred.texts,values={origin,stage:occurrence.stage},log=fill(policy.logPath,values),record=fill(policy.recordPath,values),suggestion=`${fill(texts.suggestion.en,{record})} / ${fill(texts.suggestion.de,{record})}`;
 return {agent:policy.agent,summary:texts.summary,detail:[`${fill(texts.detail.en,values)} / ${fill(texts.detail.de,values)}`,...occurrence.lines.slice(-policy.maximumDetailLines)].join("\n"),category:policy.category,severity:policy.deferred.severity,area:policy.area,suggestion:{summary:suggestion,kind:policy.suggestionKind,scope:policy.scope},evidence:[log,record]};
}

/** 🪂️ The fleet-scoped, degrading blocker report of a readiness role that runs from a sealed code snapshot because the live tree does not import: the summary names the normalized cause (the same import fault of many workers is one blocker), the detail carries both texts and the facts of the fallback, the suggestion says how the role returns, the evidence is the record that carries the fallback. */
export function readyBlockerFallbackRequestV1(origin:string,fallback:Readonly<{digest:string;crashes:number;exit:number|null;reason:string;en:string;de:string}>):ReportRequest&{area:string;evidence:string[]}{
 const record=fill(policy.recordPath,{origin,stage:""}),suggestion=`${fill(policy.texts.fallback.suggestion.en,{record})} / ${fill(policy.texts.fallback.suggestion.de,{record})}`;
 return {agent:policy.agent,summary:fill(policy.texts.fallback.summary,{cause:readyBlockerSummaryV1(fallback.reason,"sealed-fallback")}),detail:[fallback.en,fallback.de,`snapshot ${fallback.digest}, crashes ${fallback.crashes}, exit ${fallback.exit??"-"}`,fallback.reason].join("\n"),category:policy.category,severity:policy.severities.degraded,area:policy.area,suggestion:{summary:suggestion,kind:policy.suggestionKind,scope:policy.scope},evidence:[record]};
}

/** 🔖️ Whether a degraded readiness is reported: a held stage files nothing, and a failure files once, only when it is newer than the last one this worker reported for its stage. `reported` (kept with the local readiness state, so a role restart does not repeat a report) is returned with the failure marked, else `null`.
 * @see ./🧪️vectors.json */
export function readyDegradedReportV1(input:Readonly<{stage:string;atMs:number;held:boolean;reported?:Readonly<Record<string,number>>}>):Readonly<Record<string,number>>|null{
 return input.held||input.atMs<=(input.reported?.[input.stage]??-Infinity)?null:Object.freeze({...input.reported,[input.stage]:input.atMs});
}

/** 📣️ A reporter that submits each distinct fault and severity once per epoch (the reporter's lifetime), deferred through `schedule`, and only says a failure of its own. */
export function createReadyBlockerReporterV1(ports:ReadyBlockerPortsV1):(occurrence:ReadyBlockerOccurrenceV1)=>void{
 const reported=new Set<string>();
 const failed=(error:unknown)=>{try{const reason=String((error as Error)?.message??error);ports.say(`${fill(policy.texts.failed.en,{reason})} / ${fill(policy.texts.failed.de,{reason})}`);}catch{}};
 const seen=new Map<string,number>();
 const flux=(occurrence:ReadyBlockerOccurrenceV1):void=>{
  const watching=readyBlockerFluxRequestV1(ports.origin,occurrence,{persisting:false});
  if(watching===null)return;
  const print=fingerprint(watching.category,watching.area,watching.summary);
  let first=seen.get(print);
  if(first===undefined){first=ports.firstSeen?.(print);if(first!==undefined)seen.set(print,first);}
  const persisting=readyBlockerFluxPersistingV1(first??null,(ports.now??Date.now)()),key=`${print}:${persisting?"persisting":"watching"}`;
  if(reported.has(key)||reported.has(`${print}:persisting`))return;
  reported.add(key);
  ports.schedule(()=>{
   Promise.resolve().then(()=>ports.writerOf?.(occurrence.file!)).catch(()=>undefined).then(writer=>{
    const request=readyBlockerFluxRequestV1(ports.origin,occurrence,{persisting,...writer===undefined?{}:{writer}});
    return request===null?undefined:ports.submit(request);
   }).catch(failed);
  });
 };
 return occurrence=>{
  try{
   if(occurrence.state==="in-flux"){flux(occurrence);return;}
   const request=occurrence.state==="deferred"?readyBlockerDeferredRequestV1(ports.origin,occurrence):readyBlockerRequestV1(ports.origin,occurrence);
   if(request===null)return;
   const key=`${fingerprint(request.category,request.area,request.summary)}:${request.severity}`;
   if(reported.has(key))return;
   reported.add(key);
   ports.schedule(()=>{try{const outcome=ports.submit(request);if(outcome instanceof Promise)outcome.catch(failed);}catch(error){failed(error);}});
  }catch(error){failed(error);}
 };
}

/** 🏭️ The reporter of a running supervisor: submits to the blockers of the worktree `root` for `origin` after the current turn of the event loop. */
export function createRealReadyBlockerReporterV1(input:Readonly<{root:string;origin:string;say(line:string):void;storeRoot?:string;signal?:AbortSignal}>):(occurrence:ReadyBlockerOccurrenceV1)=>void{
 const blockers=()=>new Blockers(input.root,input.origin);
 return createReadyBlockerReporterV1({origin:input.origin,say:input.say,schedule:run=>{setImmediate(run);},submit:request=>blockers().report({...request,evidence:[...request.evidence]}),
  firstSeen:print=>{const rows=blockers().list({},Date.now()).blockers.filter(row=>row.fingerprint===print&&row.status!=="resolved");return rows.length===0?undefined:Math.min(...rows.map(row=>row.firstAt));},
  ...input.storeRoot===undefined?{}:{writerOf:(file:string)=>readyBlockerWriterV1(input.storeRoot!,file,input.signal===undefined?{}:{signal:input.signal})}});
}

/** 🖋️ The origin that holds a live claim over `file` (relative to the worktree), the last writer the replica knows of: `undefined` when no live claim covers the file or the claims cannot be read. */
export async function readyBlockerWriterV1(storeRoot:string,file:string,options:Readonly<{signal?:AbortSignal;read?:(store:string,signal?:AbortSignal)=>Promise<readonly Readonly<{origin:string;path:string}>[]>}>={}):Promise<string|undefined>{
 try{
  const signal=options.signal;signal?.throwIfAborted();
  const read=options.read??(async(store:string,abort?:AbortSignal)=>{
   const{readdir}=await import("node:fs/promises"),{join}=await import("node:path"),{replicaLiveClaimsAsyncV1}=await import("../../../../../../🤝️shared-worktree/🔁️replica/🏷️claims/🟦️.ts");
   const origins=join(store,"v1","origins"),names=await readdir(origins);abort?.throwIfAborted();
   return replicaLiveClaimsAsyncV1(names.map(name=>join(origins,name,"claims")),Date.now(),undefined,abort);
  });
  const task=read(storeRoot,signal);
  const claims=signal===undefined?await task:await new Promise<Awaited<typeof task>>((resolve,reject)=>{
   const abort=()=>{signal.removeEventListener("abort",abort);reject(signal.reason);};
   signal.addEventListener("abort",abort,{once:true});
   task.then(value=>{signal.removeEventListener("abort",abort);resolve(value);},error=>{signal.removeEventListener("abort",abort);reject(error);});
   if(signal.aborted)abort();
  });
  return claims.find(claim=>file===claim.path||file.startsWith(`${claim.path}/`)||claim.path.startsWith(`${file}/`))?.origin||undefined;
 }catch(error){if(options.signal?.aborted)throw options.signal.reason;return undefined;}
}

/** 🪂️ Reports the fallback of `origin` to the blockers of the worktree `root` after the current turn of the event loop; a failing report only says so. */
export function reportReadyFallbackV1(input:Readonly<{root:string;origin:string;say(line:string):void;fallback:Parameters<typeof readyBlockerFallbackRequestV1>[1]}>):void{
 const request=readyBlockerFallbackRequestV1(input.origin,input.fallback),failed=(error:unknown)=>{try{const reason=String((error as Error)?.message??error);input.say(`${fill(policy.texts.failed.en,{reason})} / ${fill(policy.texts.failed.de,{reason})}`);}catch{}};
 setImmediate(()=>{try{const outcome=new Blockers(input.root,input.origin).report({...request,evidence:[...request.evidence]}) as unknown;if(outcome instanceof Promise)outcome.catch(failed);}catch(error){failed(error);}});
}

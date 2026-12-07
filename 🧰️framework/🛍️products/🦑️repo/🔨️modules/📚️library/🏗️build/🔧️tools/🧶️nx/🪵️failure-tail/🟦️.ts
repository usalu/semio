import{refuseBuildV1}from"../../../📖️texts/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {churnLanguagesV1,retryOnConcurrentEditV1,type ChurnOptionsV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {declaredRefusalClassOfTextV1,failureChurnOfTailsV1,refusalClassOfTextV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧾️refusals/🟦️.ts";

const policy=schema.definitions.Policy.const;
/** 🪵️ The authored numbers of the Nx output tail. */
export const NX_FAILURE_TAIL_POLICY_V1=policy;
/** ✂️ The last characters an Nx process printed. */
export type NxFailureTailV1=Readonly<{push(chunk:string|Uint8Array,channel?:"stdout"|"stderr"):void;text():string}>;
/** 🏁️ What one finished Nx invocation left: its exit code and the tail of its output. */
export type NxRunResultV1=Readonly<{code:number;tail:string;sender?:string}>;

/** 🚨️ Keeps the last `maximumCharacters` characters of every chunk pushed, in arrival order; a byte chunk is decoded as a stream per channel, so a sequence cut between two chunks of the same stream is completed by the next one of that stream and the two streams never corrupt each other. Besides the tail it keeps, bounded by the policy, every complete line that names a refusal class by its own words (decided when the line arrives, per channel, so a line cut between two chunks is decided once it is complete and the unfinished last line is decided when the text is read): `text()` returns the kept lines that the tail no longer holds, then the tail. */
export function createNxFailureTailV1(maximumCharacters:number=policy.maximumTailCharacters):NxFailureTailV1{
 if(!Number.isSafeInteger(maximumCharacters)||maximumCharacters<1||maximumCharacters>policy.maximumTailCharacters)throw refuseBuildV1("invalid","nx.failure-tail-size-required");
 const decoders={stdout:new TextDecoder("utf-8"),stderr:new TextDecoder("utf-8")},pending={stdout:"",stderr:""},evidence:string[]=[],footer:string[]=[],ansi=new RegExp(summaryPolicy.ansiPattern,"gu"),footerHeading=new RegExp(summaryPolicy.footerHeadingPattern,"u");let kept="",footerOpen=false;
 const evidenceOf=(line:string):string|undefined=>declaredRefusalClassOfTextV1(line)===undefined?undefined:line.slice(0,policy.maximumEvidenceLineCharacters);
 const keep=(line:string):void=>{const found=evidenceOf(line);if(found===undefined||evidence.includes(found))return;if(evidence.length>=policy.maximumEvidenceLines)evidence.shift();evidence.push(found);};
 const keepFooter=(line:string):void=>{
  const plain=line.replace(ansi,"").replace(/\r$/u,"");
  if(footerHeading.test(plain))footerOpen=true;else if(!footerOpen||!(plain.startsWith("- ")||plain.trim()===""))footerOpen=false;
  if(!footerOpen)return;
  footer.push(plain);if(footer.length>policy.maximumFooterLines)footer.shift();
 };
 const lines=(channel:"stdout"|"stderr",text:string):void=>{
  const parts=(pending[channel]+text).split("\n");pending[channel]=parts.pop()!;
  for(const line of parts){keep(line);keepFooter(line);}
  if(pending[channel].length>policy.maximumPendingLineCharacters){keep(pending[channel]);pending[channel]="";}
 };
 return Object.freeze({
  push(chunk:string|Uint8Array,channel:"stdout"|"stderr"="stdout"):void{const text=typeof chunk==="string"?chunk:decoders[channel].decode(chunk,{stream:true});kept+=text;if(kept.length>maximumCharacters)kept=kept.slice(kept.length-maximumCharacters);lines(channel,text);},
  text:()=>{
   const unfinished=[pending.stdout,pending.stderr].flatMap(line=>{const found=evidenceOf(line);return found===undefined||evidence.includes(found)?[]:[found];});
   const missing=[...new Set([...evidence,...unfinished])].filter(line=>!kept.includes(line)),footerText=footer.join("\n").trim(),lost=footerText===""||kept.includes(footerText)?[]:[footerText];
   const before=[...lost,...missing];
   return before.length===0?kept:before.join("\n")+"\n"+kept;
  },
 });
}

/** 🔁️ Classifies a failed Nx invocation by the output of its tasks, exactly as the Bazel lane classifies the tail of a failed action: the stale implementation error when a task yielded for an outdated implementation, a concurrent edit of the `build` layer when task inputs were edited while it ran, `undefined` when the failure stands. */
export function nxFailureChurnV1(tail:string,label:string):Error|undefined{return failureChurnOfTailsV1([{task:label,text:tail}]);}

/** 🏃️ Settles a finished Nx invocation under the churn policy: a success or an unclassified failure keeps its exit code, a stale task ends with the stale implementation error, and a task whose inputs were edited runs the whole invocation again through `rerun`, bounded by the `build` layer (pauses, announcements in the declared languages and cancellation of the policy); when the bound is used up the exhausted edit is raised, so the process layer may start the command again. */
export function settleNxRunV1(first:NxRunResultV1,label:string,rerun:()=>Promise<NxRunResultV1>,options:ChurnOptionsV1={}):Promise<number>{
 let current=first;
 return retryOnConcurrentEditV1("build",async attempt=>{
  if(attempt>1)current=await rerun();
  if(current.code===0)return 0;
  const churn=nxFailureChurnV1(current.tail,label);if(churn)throw churn;
  return current.code;
 },options);
}

const summaryPolicy=schema.definitions.Summary.const;
/** 🗂️ The authored numbers and texts of the failure summary. */
export const NX_FAILURE_SUMMARY_POLICY_V1=summaryPolicy;
/** 🎯️ Whether a rerun of the whole run is likely to help one failed task: `inputs` (a peer edited what the task reads), `implementation` (the command starts again with the current implementation) or `no` (the task itself failed). */
export type NxRerunVerdictV1="inputs"|"implementation"|"no";
/** 🧾️ One task that failed, the first line that says why, and whether a rerun is likely to help. */
export type NxFailedTaskV1=Readonly<{task:string;reason:string;rerun:NxRerunVerdictV1}>;
/** 📋️ The failed tasks of one finished Nx invocation and the tasks that did not run because of them. */
export type NxFailureSummaryV1=Readonly<{failed:readonly NxFailedTaskV1[];notRun:readonly string[]}>;
const reasonPattern=new RegExp(summaryPolicy.reasonPattern,"u"),listOf=(lines:readonly string[],heading:RegExp):string[]=>{const at=lines.findIndex(line=>heading.test(line));if(at<0)return[];const rows:string[]=[];for(let index=at+1;index<lines.length;index++){const line=lines[index]!;if(line.startsWith("- ")){rows.push(line.slice(2).trim());continue;}if(line.trim()===""&&rows.length===0)continue;break;}return rows;};
const plainLine=(line:string):string=>line.replace(new RegExp(summaryPolicy.ansiPattern,"gu"),"").replace(/\r$/u,"");
const sectionsOf=(lines:readonly string[],failed:readonly string[]):Map<string,string[]>=>{
 const sections=new Map<string,string[]>(),wanted=new Set(failed);let current:string|undefined;
 for(const line of lines){
  const header=/^(?:> |✖\s+)nx run (\S+)/u.exec(line);if(header){current=header[1];continue;}
  if(/^(?:✔|✓)\s+nx run /u.test(line)||/^ NX /u.test(line)){current=undefined;continue;}
  const prefixed=/^(\S+?): (.*)$/u.exec(line),owner=prefixed&&wanted.has(prefixed[1]!)?prefixed[1]:current;
  if(owner===undefined||!wanted.has(owner))continue;
  (sections.get(owner)??sections.set(owner,[]).get(owner)!).push(prefixed&&prefixed[1]===owner?prefixed[2]!:line);
 }
 return sections;
};
/** 🔬️ Reads the failed and the not-run tasks from the footer of an Nx transcript and, for each failed task, why it failed from the lines that Nx printed under its header or with its prefix (colour codes removed); `undefined` when the transcript has no footer. */
export function nxFailureSummaryOfTailV1(tail:string):NxFailureSummaryV1|undefined{
 const lines=tail.split("\n").map(plainLine),failed=listOf(lines,/^Failed tasks:\s*$/u);if(failed.length===0)return;
 const notRun=listOf(lines,/^Tasks not run because their dependencies failed/u),sections=sectionsOf(lines,failed);
 const reasonOf=(rows:readonly string[]):string=>{const usable=rows.filter(line=>line.trim()!==""&&!/^\[script\]/u.test(line)&&!/^\s*\d+ \|/u.test(line)&&!/^\s*\^/u.test(line)),found=usable.find(line=>reasonPattern.test(line))??usable.at(-1)??"";return[...found.trim()].slice(0,summaryPolicy.maximumReasonCharacters).join("");};
 return Object.freeze({failed:Object.freeze(failed.map(task=>{const rows=sections.get(task)??[],hit=refusalClassOfTextV1(rows.join("\n"));return Object.freeze({task,reason:reasonOf(rows),rerun:hit===undefined||hit.disposition==="fatal"?"no" as const:hit.disposition==="reexec"?"implementation" as const:"inputs" as const});})),notRun:Object.freeze(notRun)});
}
const orphansOf=(lines:readonly string[]):string[]=>{
 const rows:string[]=[];let current:string|undefined;
 for(const line of lines){
  if(/^ NX /u.test(line))break;
  const header=/^(?:> |✖\s+)nx run (\S+)/u.exec(line);if(header){current=header[1];continue;}
  if(/^(?:✔|✓)\s+nx run /u.test(line)){current=undefined;continue;}
  if(current===undefined)rows.push(line);
 }
 return rows;
};
const bothLanguagesV1=(key:"unattributed"|"silent"):string=>(summaryPolicy.texts.en as Record<string,string>)[key]+" / "+(summaryPolicy.texts.de as Record<string,string>)[key];
const errorLinePattern=/^(?:error|Error)(?:\[\w+\])?:/u;
/** 🧯️ One failed task and the last lines of its own output. */
export type NxFailedTaskTailV1=Readonly<{task:string;lines:readonly string[]}>;
/** 🪵️ The last `count` lines of the own output of every failed task of an Nx transcript (colour codes, progress rows and blank lines left out, each line cut to the declared width, at most `maximumTasks` tasks), so a failure log that floods with progress rows still holds why each task failed; empty when the transcript has no footer. */
export function nxFailedTaskTailsV1(tail:string,count:number=summaryPolicy.maximumTailLines):readonly NxFailedTaskTailV1[]{
 const lines=tail.split("\n").map(plainLine),failed=listOf(lines,/^Failed tasks:\s*$/u),sections=sectionsOf(lines,failed),noise=new RegExp(summaryPolicy.tailNoisePattern,"u"),usable=(rows:readonly string[])=>rows.filter(line=>line.trim()!==""&&!noise.test(line));
 const orphans=usable(orphansOf(lines)),cut=(rows:readonly string[])=>rows.map(line=>[...line].slice(0,summaryPolicy.maximumTailLineCharacters).join(""));
 const unattributed=():readonly string[]=>{
  if(orphans.length===0)return[bothLanguagesV1("silent")];
  const tailRows=orphans.slice(-count),at=orphans.findLastIndex(line=>errorLinePattern.test(line)),cause=at>=0&&at<orphans.length-count?orphans.slice(at,at+3):[];
  return[bothLanguagesV1("unattributed"),...cut([...cause,...tailRows])];
 };
 return Object.freeze(failed.slice(0,summaryPolicy.maximumTasks).map(task=>{const own=usable(sections.get(task)??[]);return Object.freeze({task,lines:Object.freeze(own.length>0?cut(own.slice(-count)):unattributed())});}));
}
/** 🖨️ The lines that say, in the declared languages, which tasks failed, why, and whether a rerun is likely to help; the tasks beyond the bound are counted. */
export function nxFailureSummaryLinesV1(summary:NxFailureSummaryV1,reruns:number,environment:Readonly<Record<string,string|undefined>>=process.env):readonly string[]{
 const fill=(language:string,key:string,values:Readonly<Record<string,string|number>>)=>(summaryPolicy.texts as Record<string,Record<string,string>>)[language]![key]!.replace(/\{([a-z]+)\}/gu,(_,name:string)=>String(values[name]));
 return churnLanguagesV1(environment).flatMap(language=>{
  const shown=summary.failed.slice(0,summaryPolicy.maximumTasks),out=[fill(language,"header",{failed:summary.failed.length,reruns})];
  for(const row of shown)out.push(fill(language,"task",{task:row.task,reason:row.reason,verdict:fill(language,row.rerun,{})}));
  if(summary.failed.length>shown.length)out.push(fill(language,"more",{more:summary.failed.length-shown.length}));
  if(summary.notRun.length>0)out.push(fill(language,"notRun",{count:summary.notRun.length,tasks:summary.notRun.slice(0,summaryPolicy.maximumTasks).join(", ")}));
  return out;
 });
}
/** 🛬️ The exit status of an Nx invocation whose process was signalled: a signal that arrived only after the Nx process had ended in a failure (`cancelledAtMs` not before `closedAtMs`) is a consequence and never the cause, so the failure keeps its own status and the lines name the failed tasks and say in the declared languages that the signal came afterwards; a signal during the run keeps 130 (SIGINT) or 143, and says that its sender is unknown. */
export function nxFinalStatusV1(input:Readonly<{code:number;signal?:string;cancelledAtMs?:number;closedAtMs:number;tail:string}>,environment:Readonly<Record<string,string|undefined>>=process.env):Readonly<{status:number;lines:readonly string[]}>{
 if(input.signal===undefined)return Object.freeze({status:input.code,lines:Object.freeze([])});
 const late=input.code!==0&&(input.cancelledAtMs??Number.POSITIVE_INFINITY)>=input.closedAtMs,status=late?input.code:input.signal==="SIGINT"?130:143,tasks=nxFailureSummaryOfTailV1(input.tail)?.failed.map(row=>row.task).join(", ")||"-";
 const fill=(language:string,key:string)=>(summaryPolicy.texts as Record<string,Record<string,string>>)[language]![key]!.replace(/\{([a-z]+)\}/gu,(_,name:string)=>String({signal:input.signal,code:input.code,tasks,status}[name as"signal"]));
 return Object.freeze({status,lines:Object.freeze(churnLanguagesV1(environment).map(language=>fill(language,late?"lateSignal":"signal")))});
}
/** 🧭️ The signal whose exit status (128 plus the signal number) `code` is, or `undefined`: Nx ends a run it did not complete (a task stopped or without result, or a signal it received itself) with the status of SIGINT, whether or not any signal was sent to the process that started it. */
export function nxExitSignalV1(code:number):string|undefined{return(summaryPolicy.exitSignals as Record<string,string|undefined>)[String(code)];}
/** 🧭️ The signal an Nx run ended by: the exit status of its last failed task when the transcript prints one that is a signal's (`(exit status: 143)` is SIGTERM although Nx itself exits 130), else the signal of the exit status of the run; `undefined` for neither. */
export function nxRunSignalV1(result:Readonly<{code:number;tail:string}>):string|undefined{
 let found:string|undefined;
 for(const match of result.tail.matchAll(new RegExp(summaryPolicy.taskExitPattern,"gu")))found=nxExitSignalV1(Number(match[1]))??found;
 return found??nxExitSignalV1(result.code);
}
/** 🤐️ The failed tasks of a transcript that printed nothing of their own under their header (a task stopped by a foreign signal is cut before it prints a line); `undefined` when the transcript has no footer that names a failed task. */
export function nxSilentFailedTasksV1(tail:string):readonly string[]|undefined{
 const lines=tail.split("\n").map(plainLine),failed=listOf(lines,/^Failed tasks:\s*$/u);if(failed.length===0)return;
 const sections=sectionsOf(lines,failed),noise=new RegExp(summaryPolicy.tailNoisePattern,"u");
 return Object.freeze(failed.filter(task=>(sections.get(task)??[]).every(line=>line.trim()===""||noise.test(line))));
}
/** 🪦️ Whether the signal status of a transcript is only Nx's own accounting of a plain task failure: Nx 23 ends a run with the status of SIGINT whenever a task it never started (a dependent skipped after its dependency failed) has no result, so a footer that names failed tasks and not-run dependents but no stopped task describes a failure that stands, not an interruption. */
export function nxStatusFromSkippedDependentsV1(tail:string):boolean{
 const lines=tail.split("\n").map(plainLine),summary=nxFailureSummaryOfTailV1(tail);
 return summary!==undefined&&summary.failed.length>0&&summary.notRun.length>0&&listOf(lines,/^Tasks stopped before they finished/u).length===0;
}
/** 🎯️ Whether a run ended with the exit status of a signal that no signal explains and none of its failed tasks says anything of its own: a run that an outside sender interrupted, as opposed to a task that failed (its own output names why), so one rerun is worth its cost (the tasks that finished come from the Nx cache). */
export function nxInterruptedFromOutsideV1(result:NxRunResultV1):boolean{
 if(nxExitSignalV1(result.code)===undefined)return false;
 const silent=nxSilentFailedTasksV1(result.tail),summary=nxFailureSummaryOfTailV1(result.tail);
 return silent===undefined||silent.length===summary!.failed.length;
}
/** 🛰️ The lines that say, in the declared languages, that Nx ended with the exit status of a signal (130 is SIGINT through a shell, 143 is SIGTERM; the signal of a failed task wins), which tasks failed, and who sent it when known (`sender`, for example the cancel record of the host warden) or that it is unknown; empty for any other status. */
export function nxUnsignalledStatusLinesV1(input:Readonly<{code:number;tail:string;sender?:string}>,environment:Readonly<Record<string,string|undefined>>=process.env):readonly string[]{
 if(nxExitSignalV1(input.code)===undefined)return[];
 const signal=nxRunSignalV1(input)!,tasks=nxFailureSummaryOfTailV1(input.tail)?.failed.map(row=>row.task).join(", ")||"-",skipped=nxStatusFromSkippedDependentsV1(input.tail);
 return Object.freeze(churnLanguagesV1(environment).map(language=>{const texts=(summaryPolicy.texts as Record<string,Record<string,string>>)[language]!,values:Record<string,string|number>={signal,code:input.code,tasks,sender:input.sender??texts.senderUnknown!};return(skipped?texts.skippedDependents!:texts.unsignalled!).replace(/\{([a-z]+)\}/gu,(_,name:string)=>String(values[name]));}));
}
/** 🛑️ {@link settleNxRunV1} that also says, when the run ends in a failure that stands or in an exhausted rerun, which tasks failed, why, whether another rerun is likely to help, and the last lines of each failed task's own output (or that it printed none). A run that ended with the exit status of a signal that did not reach this process is named so, with its sender when `sender` knows it, and, when none of its failed tasks printed anything of its own, runs again `maximumInterruptionReruns` times before the failure stands. */
export async function settleNxRunReportedV1(first:NxRunResultV1,label:string,rerun:()=>Promise<NxRunResultV1>,options:ChurnOptionsV1={},write:(line:string)=>void=line=>{process.stderr.write(line+"\n");}):Promise<number>{
 let latest=first,reruns=0,interruptions=0;
 const environment=options.environment??process.env,say=(lines:readonly string[]):void=>{for(const line of lines)write(line);};
 const report=():void=>{
  say(nxUnsignalledStatusLinesV1(latest,environment));
  const summary=nxFailureSummaryOfTailV1(latest.tail);
  if(summary){say(nxFailureSummaryLinesV1(summary,reruns,environment));for(const row of nxFailedTaskTailsV1(latest.tail)){write(`[nx] failed task ${row.task}, its last ${row.lines.length} output lines / Fehlgeschlagene Aufgabe ${row.task}, ihre letzten ${row.lines.length} Ausgabezeilen`);say(row.lines);}return;}
  say(nxUnreportedTailLinesV1(latest.tail));
 };
 let start=first;
 while(nxInterruptedFromOutsideV1(start)&&interruptions<summaryPolicy.maximumInterruptionReruns){
  say(nxUnsignalledStatusLinesV1(start,environment));
  say(churnLanguagesV1(environment).map(language=>(summaryPolicy.texts as Record<string,Record<string,string>>)[language]!.interruptedRerun!));
  interruptions++;reruns++;start=latest=await rerun();
 }
 let code:number;
 try{code=await settleNxRunV1(start,label,async()=>{reruns++;latest=await rerun();return latest;},options);}catch(error){report();throw error;}
 if(code!==0)report();
 return code;
}

/** 🧯️ The last lines of the output of an Nx run that failed without a footer that names a failed task (a crash, a task runner that died, an exit status set after the tasks ended): the last `maximumTailLines` lines without colour codes, progress rows and blank lines, each cut to the declared width, under a bilingual header; empty when the run printed nothing usable. */
export function nxUnreportedTailLinesV1(tail:string,count:number=summaryPolicy.maximumTailLines):readonly string[]{
 const noise=new RegExp(summaryPolicy.tailNoisePattern,"u"),rows=tail.split("\n").map(plainLine).filter(line=>line.trim()!==""&&!noise.test(line)).slice(-count).map(line=>[...line].slice(0,summaryPolicy.maximumTailLineCharacters).join(""));
 return rows.length===0?[]:[`[nx] no failed task is named; the last ${rows.length} output lines of the run follow / Keine fehlgeschlagene Aufgabe ist benannt; es folgen die letzten ${rows.length} Ausgabezeilen des Laufs`,...rows];
}

/** 🔎️ Watches who sets a non-zero `exitCode` on `target` (the process): while installed every assignment of a status other than 0 keeps the first caller stack (at most `frames` frames) as the origin, so a run that ended clean but still fails with a status set from elsewhere names the setter instead of only the number; `stop` puts the property back as found. */
export function watchExitCodeOriginV1(target:{exitCode?:unknown}=process,frames:number=6):Readonly<{origin:()=>string|undefined;stop:()=>void}>{
 const original=Object.getOwnPropertyDescriptor(target,"exitCode"),accessor=original?.get!==undefined||original?.set!==undefined;let value=target.exitCode,found:string|undefined;
 const read=():unknown=>accessor?original!.get?.call(target):value,write=(next:unknown):void=>{if(accessor)original!.set?.call(target,next);else value=next;};
 try{Object.defineProperty(target,"exitCode",{configurable:true,enumerable:original?.enumerable??true,get:read,set:next=>{if(found===undefined&&next!==undefined&&next!==null&&Number(next)!==0)found=(new Error().stack??"").split("\n").slice(2,2+frames).map(line=>line.trim()).join(" <- ");write(next);}});}catch{return Object.freeze({origin:()=>undefined,stop:()=>{}});}
 return Object.freeze({origin:()=>found,stop:()=>{try{Object.defineProperty(target,"exitCode",accessor?original!:{value:read(),writable:true,configurable:true,enumerable:true});}catch{}}});
}

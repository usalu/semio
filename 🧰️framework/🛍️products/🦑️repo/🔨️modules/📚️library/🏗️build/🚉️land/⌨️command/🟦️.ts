import {existsSync,readdirSync,statSync} from "node:fs";
import {resolve} from "node:path";
import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {writeDiagnosticLineV1,writeResultLineV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {landArgumentsV1,landCacheDirectoryV1,landChangesetV1,landCheckoutV1,landDeleteV1,readLandPolicyV1,validateLandDocumentV1,type LandPolicyV1} from "../🟦️.ts";
import {landBatchV1,type LandBatchResultV1} from "../🧺️batch/🟦️.ts";
import {landFixedWindowV1,landReadSummariesV1} from "../🚦️admission/🟦️.ts";
import type {LandKeptV1} from "../🔁️recheck/🟦️.ts";
import {landShadowStartV1} from "../🪞️shadow/🟦️.ts";
import {connectChangeJournalV1} from "../../🏡️resident/📜️journal/🟦️.ts";
import {landResultProblemsV1,landRunV1,landWaitingTextV1,type LandFlowPortsV1,type LandResultV1} from "../🧭️flow/🟦️.ts";
import {landRemoteFleetV1} from "../🛰️remote/🟦️.ts";
import {landBaselineScopeV1,landBaselineV1} from "../📒️baseline/🟦️.ts";
import {runLandBaselineV1,type LandBaselineCommandPortsV1} from "../📒️baseline/⌨️command/🟦️.ts";
import {landTestsV1,landTypecheckLiveV1} from "../🔬️gates/🟦️.ts";
import {landTypecheckBaselineV1} from "../📒️baseline/🔬️typecheck/🟦️.ts";
import {landReleaseV1} from "../✋️hold/🟦️.ts";
import {landHasJudgeV1,landMergedLinesV1} from "../🧑‍⚖️judged/🟦️.ts";
import {landBrakeV1} from "../🧯️brake/🟦️.ts";
import {landNativeBuiltV1,landNativeNoticeV1,landNativeViewV1,landNativePhaseV1} from "../🧬️native/🟦️.ts";
import {landTextV1,landUnverifiedKeyV1,refuseLandV1,type LandLanguageV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";
import {landCancelV1} from "../✂️child/🟦️.ts";
import {landLiveTextV1} from "../📖️live-read/🟦️.ts";

/** 🎛️ What the command touches besides the checkout: the working directory, the notices and the ports of the run; tests replace them. */
export type LandCommandPortsV1=Readonly<{directory?:string;notice?:(line:string)=>void;run?:LandFlowPortsV1;policy?:LandPolicyV1;reads?:Parameters<typeof landReadSummariesV1>[1];baseline?:LandBaselineCommandPortsV1}>;

/** 🛰️ The fleet ports of a landing: the fleet port of the gates and, for every landing that applies or checks a stage (not a `verify` of files that are already live), the live baselines (tests and type check) that tell a red caused by the stage from a red of the live tree. */
export const landFleetPortsV1=(root:string,environment:NodeJS.ProcessEnv,policy:LandPolicyV1,baseline:boolean):LandFlowPortsV1=>{
 const remote=landRemoteFleetV1(root,environment,{},policy);
 const journal=connectChangeJournalV1(root,environment);
 return baseline?{remote,journal,baseline:landBaselineV1({root,remote,tests:landTestsV1,scope:()=>landBaselineScopeV1(root,policy.gates.suiteLaw)}),typecheckBaseline:landTypecheckBaselineV1({root,run:landTypecheckLiveV1})}:{remote,journal};
};

/** 🏗️ Says before the gates which files of the changesets are built into the native program; a changeset that cannot be read is left to the landing, which refuses it with its reason. */
/** 🧭️ Reports each bounded native scan and checks cancellation before entering it. */
export const sayNativeV1=(root:string,directories:readonly string[],policy:LandPolicyV1,language:LandLanguageV1,notice:(line:string)=>void,signal:AbortSignal):void=>{
 for(const directory of directories){
  if(signal.aborted)throw refuseLandV1("cancelled","cancelled");notice(landNativePhaseV1(language,"scan-start",directory));
  let line:string|undefined,changes:ReturnType<typeof landChangesetV1>;try{changes=landChangesetV1(directory,policy);}catch{notice(landNativePhaseV1(language,"scan-done",directory));continue;}
  if(signal.aborted)throw refuseLandV1("cancelled","cancelled");try{line=landNativeNoticeV1(language,landNativeBuiltV1(root,changes.entries.map(entry=>entry.path),landNativeViewV1(root,changes.entries,changes.bytes)));}catch{}notice(landNativePhaseV1(language,"scan-done",directory));
  if(line!==undefined)notice(line);
 }
};

const modes=new Set(["checkout","delete","check","verify","apply","batch","rollback","release","status","baseline","change"]);

/** 🔁️ Whether a failed landing only lacks verification: some gate is unverified (no worker had room, the budget expired), none found an error. Nothing was applied and the landing is to be retried later, which the command reports as exit code 3 like a queued one. */
export const landRetryLaterV1=(result:Pick<LandResultV1,"status"|"gates">):boolean=>result.status==="failed"&&result.gates.some(row=>row.status==="unverified")&&!result.gates.some(row=>row.status==="failed");

/** 🖨️ Renders the verdict of every gate with where it ran and the lines of a failed one. */
export function renderLandGatesV1(result:LandResultV1,language:LandLanguageV1):string[]{
 const text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(language,key,values),lines:string[]=[];
 for(const row of result.gates){
  lines.push(row.status==="skipped"?text("gate.skipped",{gate:row.id,reason:row.detail[0]??""}):row.status==="unverified"?text(landUnverifiedKeyV1(row.id,row.reason),{gate:row.id,seconds:row.seconds,running:row.detail[0]??""}):text(row.status==="passed"?"gate.passed":"gate.failed",{gate:row.id,seconds:row.seconds}));
  if(row.unsteady?.length)lines.push(text("gate.unsteady",{gate:row.id,files:row.unsteady.join(", ")}));
  if(row.unjudged)lines.push("  "+text("gate.unjudged",{count:row.unjudged.length,files:row.unjudged.slice(0,20).join(", ")}));
  if(row.omitted)lines.push("  "+text("tests.omitted",row.omitted));
  if(row.unplaced)lines.push("  "+text("tests.unplaced",row.unplaced));
  if(row.ran!==undefined)lines.push(row.ran.kind==="fleet"?text("gate.ran-fleet",{worker:row.ran.detail}):row.ran.detail===""?text("gate.ran-here"):text("gate.ran-local",{reason:row.ran.detail}));
  if(row.status==="failed"||row.status==="unverified")lines.push(...row.detail.slice(row.status==="unverified"?1:0).map(line=>"  "+line));
 }
 return lines;
}

/** 🧾️ The last lines of a landing: first every merged file nothing judged, then what it landed on unseen, then the other merged files with what judged them; each with the time of live's other change and the landing it came from. */
export function landAfterLinesV1(result:LandResultV1,language:LandLanguageV1):string[]{
 if(result.status!=="landed")return [];
 const text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(language,key,values),drifted=result.drifted;
 const lines=landMergedLinesV1(result.merged??[],language),unjudged=(result.merged??[]).filter(row=>!landHasJudgeV1(row.judged)).length;
 return [...lines.slice(0,unjudged),...drifted?[text("totals.drifted",{count:drifted.count,paths:drifted.paths.join(", ")+(drifted.count>drifted.paths.length?", …":"")})]:[],...lines.slice(unjudged)];
}

/** 🖨️ Renders a result: the verdict of every gate with the lines of a failed one, then the total. */
export function renderLandResultV1(result:LandResultV1,language:LandLanguageV1):string{
 const text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(language,key,values),lines:string[]=renderLandGatesV1(result,language);
 if(result.reason&&result.status==="refused")lines.push(...result.reason.split("\n"));
 const areas=result.areas.join(", ");
 lines.push(result.status==="landed"?text("totals.landed",{count:result.entries.length,areas,rollback:result.rollback}):result.status==="rolled-back"?text("totals.rolled-back",{count:result.entries.length,id:result.id}):result.status==="checked"?text("totals.checked",{count:result.entries.length,areas}):result.status==="held"?text("totals.held",{count:result.entries.length,areas}):result.status==="failed"?text(landRetryLaterV1(result)?"totals.retry-later":"totals.failed",{count:result.gates.filter(row=>row.status==="failed"||row.status==="unverified").length}):result.status==="queued"?text("totals.queued",{id:result.id,what:landWaitingTextV1(result.admission,language)}):text("totals.refused",{count:Math.max(1,(result.reason??"").split("\n").filter(Boolean).length)}));
 if(result.unpublished?.length)lines.push(text("totals.unpublished",{count:result.unpublished.length}));
 lines.push(...landAfterLinesV1(result,language));
 return lines.join("\n");
}

/** ▶️ Runs `repo land checkout|delete <dir> <path>...`, `repo land [check|apply] <dir>`, `repo land batch <dir>...` (an ordered list of file-disjoint changesets, judged as one cumulative overlay and applied together), `repo land verify <path>...` (the gates over files that are already live, nothing applied), `repo land rollback <id>`, `repo land release <id>` and `repo land status` with `[--json] [--dry-run] [--hold] [--await-release] [--outage] [--no-rebase] [--resolve-added-lines] [--no-wait] [--lane] [--title] [--wave]`. Exit code: 0 landed, checked, rolled back or released; 1 a gate failed; 2 refused (stale base, locks, usage, cancelled); 3 queued until it is admitted; 4 held: every gate passed and nothing was applied. Ctrl-C and SIGTERM cancel everything before the apply; the apply is never interrupted. */
export async function runLandCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void=writeResultLineV1,ports:LandCommandPortsV1={}):Promise<number>{
 const language=resolveLanguageV1(["en","de"] as const,args,environment).language as LandLanguageV1,notice=ports.notice??writeDiagnosticLineV1,cancelling=()=>landCancelV1((key,values)=>notice(landTextV1(language,key,values)));
 const brake=landBrakeV1(root,environment);environment=brake.environment;
 try{
  const options=landArgumentsV1(args),shown=options.language??language,policy=ports.policy??readLandPolicyV1(),cwd=ports.directory??process.cwd(),text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(shown,key,values);
  const keyword=modes.has(options.words[0]!)?options.words[0]!:"apply",rest=modes.has(options.words[0]!)?options.words.slice(1):options.words,lane=options.lane??environment.SEMIO_LAND_LANE??"agent";
  if(keyword==="change"){
   const {runChangeCommandV1}=await import("../../../../🤝️shared-worktree/🧩️change-group/✍️change/🟦️.ts"),{guardPortsV1}=await import("../../../../🤝️shared-worktree/🧩️change-group/🔌️adapters/🟦️.ts");
   const{tools,journal}=guardPortsV1(root),stopped=new AbortController(),abort=():void=>stopped.abort();
   process.once("SIGINT",abort);
   const outcome=await runChangeCommandV1({root,cwd,words:rest,language:shown,environment,reason:options.reason,tools,journal,signal:stopped.signal,progress:notice}).finally(()=>{process.off("SIGINT",abort);tools.stop();});
   write(options.json?JSON.stringify({version:1,code:outcome.code,lines:outcome.lines},null,2):outcome.lines.join("\n"));
   return outcome.code;
  }
  if(options.awaitRelease&&(keyword!=="apply"||options.dryRun||options.hold||options.noWait))throw refuseLandV1("usage","usage");
  if(keyword==="release"){
   if(rest.length!==1)throw refuseLandV1("usage","usage");
   landReleaseV1(ports.run?.cacheDirectory??landCacheDirectoryV1(root,environment,policy),rest[0]!,Date.now());
   write(options.json?JSON.stringify({version:1,released:rest[0]},null,2):text("hold.release-sent",{id:rest[0]!}));
   return 0;
  }
  if(keyword==="checkout"||keyword==="delete"){
   const directory=resolve(cwd,rest[0]??"");
   if(rest.length<2)throw refuseLandV1("usage","usage");
   const lines:string[]=[];
   if(keyword==="checkout"){
    const {rows}=landCheckoutV1(root,directory,rest.slice(1),{lane,title:options.title??""},cwd,policy);
    for(const row of rows)lines.push(text(row.state==="new"?"checkout.new":"checkout.existing",{path:row.path}));
   }else{landDeleteV1(root,directory,rest.slice(1),cwd,policy);for(const path of rest.slice(1))lines.push(text("checkout.deleted",{path}));}
   lines.push(text("checkout.done",{count:rest.length-1,directory}));
   write(options.json?JSON.stringify({version:1,directory,paths:rest.slice(1)},null,2):lines.join("\n"));
   return 0;
  }
  if(keyword==="status"){
   const lockRoot=resolve(root,policy.locks.root),held=existsSync(lockRoot)?readdirSync(lockRoot).filter(name=>name.startsWith(policy.locks.directoryPrefix)).sort().map(name=>({area:name.slice(policy.locks.directoryPrefix.length),owner:(()=>{try{return landLiveTextV1(resolve(lockRoot,name,policy.locks.ownerFile)).trim();}catch{return "?";}})()})):[],at=Date.now(),window=landFixedWindowV1(at,at,-new Date(at).getTimezoneOffset(),policy),reads=await landReadSummariesV1(root,ports.reads),next=new Date(window.nextMs).toTimeString().slice(0,5);
   if(options.json)write(JSON.stringify({version:1,fixed:{open:window.open,next},reads:reads??null,locks:held},null,2));
   else write([text("status.fixed",{state:text(window.open?"state.open":"state.closed"),next:window.open?"now":next}),reads===undefined?text("status.unknown-reads"):reads.length?text("status.reads",{reads:reads.map(row=>row.id+" ("+row.command+")").join("; ")}):text("status.no-reads"),...(held.length?held.map(row=>text("status.held",row)):[text("status.free")])].join("\n"));
   return 0;
  }
  if(keyword==="baseline"){
   if(rest.length)throw refuseLandV1("usage","usage");
   const stop=cancelling();
   try{await runLandBaselineV1(root,{list:options.list,json:options.json,dryRun:options.dryRun,language:shown,port:ports.run?.baseline??landFleetPortsV1(root,environment,policy,true).baseline!,write,notice,signal:stop.signal,cancelled:()=>refuseLandV1("cancelled","cancelled")},ports.baseline);}
   finally{stop.close();}
   return 0;
  }
  if(keyword==="batch"){
   const stop=cancelling();
   let batch:LandBatchResultV1;
   try{sayNativeV1(root,rest.map(name=>resolve(cwd,name)),policy,shown,notice,stop.signal);batch=await landBatchV1(root,{directories:rest.map(name=>resolve(cwd,name)),template:{options,language:shown,environment}},{notice,signal:stop.signal,...(ports.run??landFleetPortsV1(root,environment,policy,true))},policy);}
   finally{stop.close();}
   const problems=validateLandDocumentV1("BatchResult",batch);
   if(problems.length)throw refuseLandV1("failed","result.invalid",{details:problems.slice(0,3).join("; ")});
   const stopped=batch.status==="checked"||batch.status==="held",together=batch.results.filter(result=>result.status==="landed"||result.status==="held"||(result.status==="checked"&&!result.deferred?.length));
   write(options.json?JSON.stringify(batch,null,2):[...(together[0]===undefined?[]:renderLandGatesV1(together[0],shown)),...batch.results.filter(result=>result.status==="failed"||(result.status==="checked"&&!together.includes(result))).map(result=>renderLandResultV1(result,shown)),...batch.results.filter(result=>result.unpublished?.length).map(result=>text("totals.unpublished",{count:result.unpublished!.length})),...stopped?[text(batch.status==="held"?"batch.held":"batch.checked",{count:together.length,ids:together.map(result=>result.id).join(", ")})]:together.map(result=>text("batch.stage",{id:result.id,count:result.entries.length,rollback:result.rollback||"-"})),text("batch.totals",{landed:batch.landed.length,total:batch.results.length,left:batch.left.length?batch.left.map(row=>text("batch.left",{id:row.id,reason:text(`batch.left.${row.reason}` as LandTextKeyV1)+(row.detail?" ("+row.detail+")":"")})).join("; "):"-"}),...(batch.reason?[batch.reason]:[]),...new Set(batch.results.flatMap(result=>landAfterLinesV1(result,shown)))].join("\n"));
   return batch.status==="held"?4:batch.status==="queued"?3:batch.status==="failed"||batch.results.some(result=>result.unpublished?.length)?1:batch.status==="refused"?2:0;
  }
  const verify=keyword==="verify",directory=keyword==="rollback"?undefined:verify?cwd:resolve(cwd,rest[0]??"");
  if(rest.length<1||(directory!==undefined&&!(existsSync(directory)&&statSync(directory).isDirectory())))throw directory===undefined?refuseLandV1("usage","usage"):refuseLandV1("missing","stage.missing",{directory:rest[0]??""});
  const stop=cancelling();
  let result:LandResultV1;
  const skipped:LandKeptV1[]=[];
  try{if(keyword!=="rollback"&&!verify)sayNativeV1(root,[directory!],policy,shown,notice,stop.signal);result=await landRunV1(root,{mode:keyword==="rollback"?"rollback":keyword==="check"||verify?"check":"land",directory,paths:verify?rest:undefined,id:keyword==="rollback"?rest[0]:undefined,options,language:shown,environment},{notice,signal:stop.signal,...(ports.run??landFleetPortsV1(root,environment,policy,!verify)),skipped:kept=>{skipped.push(kept);}},policy);}
  finally{stop.close();}
  const problems=landResultProblemsV1(result);
  if(problems.length)throw refuseLandV1("failed","result.invalid",{details:problems.slice(0,3).join("; ")});
  write(options.json?JSON.stringify(result,null,2):renderLandResultV1(result,shown));
  if(result.status==="landed"&&skipped.length&&landShadowStartV1(root,landCacheDirectoryV1(root,environment,policy),result.id,skipped,policy.recheck,environment))notice(text("recheck.shadow",{id:result.id}));
  return result.status==="held"?4:result.status==="queued"||landRetryLaterV1(result)?3:result.status==="failed"||result.unpublished?.length?1:result.status==="refused"?2:0;
 }catch(error){
  if(!isRepoErrorV1(error))throw error;
  notice(renderRepoErrorV1(error,language));
  return 2;
 }finally{brake.release();}
}

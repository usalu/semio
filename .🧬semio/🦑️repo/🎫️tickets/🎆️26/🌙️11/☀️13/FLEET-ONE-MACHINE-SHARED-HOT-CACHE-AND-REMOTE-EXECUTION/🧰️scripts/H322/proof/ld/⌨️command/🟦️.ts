import {existsSync,readdirSync,readFileSync,statSync} from "node:fs";
import {resolve} from "node:path";
import {resolveLanguageV1} from "../../../../../../../../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {writeDiagnosticLineV1,writeResultLineV1} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {landArgumentsV1,landCheckoutV1,landDeleteV1,readLandPolicyV1,validateLandDocumentV1,type LandPolicyV1} from "../🟦️.ts";
import {landBatchV1,type LandBatchResultV1} from "../🧺️batch/🟦️.ts";
import {landFixedWindowV1,landRunningReadsV1} from "../🚦️admission/🟦️.ts";
import {landResultProblemsV1,landRunV1,landWaitingTextV1,type LandFlowPortsV1,type LandResultV1} from "../🧭️flow/🟦️.ts";
import {landRemoteFleetV1} from "../🛰️remote/🟦️.ts";
import {landTextV1,refuseLandV1,type LandLanguageV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";

/** 🎛️ What the command touches besides the checkout: the working directory, the notices and the ports of the run; tests replace them. */
export type LandCommandPortsV1=Readonly<{directory?:string;notice?:(line:string)=>void;run?:LandFlowPortsV1;policy?:LandPolicyV1;reads?:Parameters<typeof landRunningReadsV1>[1]}>;

const modes=new Set(["checkout","delete","check","verify","apply","batch","rollback","status"]);

/** 🖨️ Renders the verdict of every gate with where it ran and the lines of a failed one. */
export function renderLandGatesV1(result:LandResultV1,language:LandLanguageV1):string[]{
 const text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(language,key,values),lines:string[]=[];
 for(const row of result.gates){
  lines.push(row.status==="skipped"?text("gate.skipped",{gate:row.id,reason:row.detail[0]??""}):row.status==="unverified"?text("gate.unverified",{gate:row.id,seconds:row.seconds,running:row.detail[0]??""}):text(row.status==="passed"?"gate.passed":"gate.failed",{gate:row.id,seconds:row.seconds}));
  if(row.ran!==undefined)lines.push(row.ran.kind==="fleet"?text("gate.ran-fleet",{worker:row.ran.detail}):row.ran.detail===""?text("gate.ran-here"):text("gate.ran-local",{reason:row.ran.detail}));
  if(row.status==="failed"||row.status==="unverified")lines.push(...row.detail.slice(row.status==="unverified"?1:0).map(line=>"  "+line));
 }
 return lines;
}

/** 🖨️ Renders a result: the verdict of every gate with the lines of a failed one, then the total. */
export function renderLandResultV1(result:LandResultV1,language:LandLanguageV1):string{
 const text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(language,key,values),lines:string[]=renderLandGatesV1(result,language);
 if(result.reason&&result.status==="refused")lines.push(...result.reason.split("\n"));
 const areas=result.areas.join(", ");
 lines.push(result.status==="landed"?text("totals.landed",{count:result.entries.length,areas,rollback:result.rollback}):result.status==="rolled-back"?text("totals.rolled-back",{count:result.entries.length,id:result.id}):result.status==="checked"?text("totals.checked",{count:result.entries.length,areas}):result.status==="failed"?text("totals.failed",{count:result.gates.filter(row=>row.status==="failed"||row.status==="unverified").length}):result.status==="queued"?text("totals.queued",{id:result.id,what:landWaitingTextV1(result.admission,language)}):text("totals.refused",{count:Math.max(1,(result.reason??"").split("\n").filter(Boolean).length)}));
 return lines.join("\n");
}

/** ▶️ Runs `repo land checkout|delete <dir> <path>...`, `repo land [check|apply] <dir>`, `repo land batch <dir>...` (an ordered list of file-disjoint changesets, judged as one cumulative overlay and applied together), `repo land verify <path>...` (the gates over files that are already live, nothing applied), `repo land rollback <id>` and `repo land status` with `[--json] [--dry-run] [--outage] [--rebase] [--no-wait] [--lane] [--title] [--wave]`. Exit code: 0 landed, checked or rolled back; 1 a gate failed; 2 refused (stale base, locks, usage, cancelled); 3 queued until it is admitted. Ctrl-C and SIGTERM cancel everything before the apply; the apply is never interrupted. */
export async function runLandCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void=writeResultLineV1,ports:LandCommandPortsV1={}):Promise<number>{
 const language=resolveLanguageV1(["en","de"] as const,args,environment).language as LandLanguageV1,notice=ports.notice??writeDiagnosticLineV1,controller=new AbortController(),abort=():void=>controller.abort();
 try{
  const options=landArgumentsV1(args),shown=options.language??language,policy=ports.policy??readLandPolicyV1(),cwd=ports.directory??process.cwd(),text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(shown,key,values);
  const keyword=modes.has(options.words[0]!)?options.words[0]!:"apply",rest=modes.has(options.words[0]!)?options.words.slice(1):options.words,lane=options.lane??environment.SEMIO_LAND_LANE??"agent";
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
   const lockRoot=resolve(root,policy.locks.root),held=existsSync(lockRoot)?readdirSync(lockRoot).filter(name=>name.startsWith(policy.locks.directoryPrefix)).map(name=>({area:name.slice(policy.locks.directoryPrefix.length),owner:(()=>{try{return readFileSync(resolve(lockRoot,name,policy.locks.ownerFile),"utf8").trim();}catch{return "?";}})()})):[],at=Date.now(),window=landFixedWindowV1(at,at,-new Date(at).getTimezoneOffset(),policy),reads=await landRunningReadsV1(root,ports.reads),next=new Date(window.nextMs).toTimeString().slice(0,5);
   if(options.json)write(JSON.stringify({version:1,fixed:{open:window.open,next},reads:reads===undefined?null:reads.map(row=>({id:row.id,command:row.command,etaMs:row.etaMs})),locks:held},null,2));
   else write([text("status.fixed",{state:text(window.open?"state.open":"state.closed"),next:window.open?"now":next}),reads===undefined?text("status.unknown-reads"):reads.length?text("status.reads",{reads:reads.map(row=>row.id+" ("+row.command+")").join("; ")}):text("status.no-reads"),...(held.length?held.map(row=>text("status.held",row)):[text("status.free")])].join("\n"));
   return 0;
  }
  if(keyword==="batch"){
   process.once("SIGINT",abort);process.once("SIGTERM",abort);
   let batch:LandBatchResultV1;
   try{batch=await landBatchV1(root,{directories:rest.map(name=>resolve(cwd,name)),template:{options,language:shown,environment}},{notice,signal:controller.signal,...(ports.run??{remote:landRemoteFleetV1(root,environment,{},policy)})},policy);}
   finally{process.off("SIGINT",abort);process.off("SIGTERM",abort);}
   const problems=validateLandDocumentV1("BatchResult",batch);
   if(problems.length)throw refuseLandV1("failed","result.invalid",{details:problems.slice(0,3).join("; ")});
   const together=batch.results.filter(result=>result.status==="landed"||(result.status==="checked"&&!result.deferred?.length));
   write(options.json?JSON.stringify(batch,null,2):[...(together[0]===undefined?[]:renderLandGatesV1(together[0],shown)),...batch.results.filter(result=>result.status==="failed"||(result.status==="checked"&&!together.includes(result))).map(result=>renderLandResultV1(result,shown)),...together.map(result=>text("batch.stage",{id:result.id,count:result.entries.length,rollback:result.rollback||"-"})),text("batch.totals",{landed:batch.landed.length,total:batch.results.length,left:batch.left.length?batch.left.map(row=>text("batch.left",{id:row.id,reason:text(`batch.left.${row.reason}` as LandTextKeyV1)+(row.detail?" ("+row.detail+")":"")})).join("; "):"-"}),...(batch.reason?[batch.reason]:[])].join("\n"));
   return batch.status==="queued"?3:batch.status==="failed"?1:batch.status==="refused"?2:0;
  }
  const verify=keyword==="verify",directory=keyword==="rollback"?undefined:verify?cwd:resolve(cwd,rest[0]??"");
  if(rest.length<1||(directory!==undefined&&!(existsSync(directory)&&statSync(directory).isDirectory())))throw directory===undefined?refuseLandV1("usage","usage"):refuseLandV1("missing","stage.missing",{directory:rest[0]??""});
  process.once("SIGINT",abort);process.once("SIGTERM",abort);
  let result:LandResultV1;
  try{result=await landRunV1(root,{mode:keyword==="rollback"?"rollback":keyword==="check"||verify?"check":"land",directory,paths:verify?rest:undefined,id:keyword==="rollback"?rest[0]:undefined,options,language:shown,environment},{notice,signal:controller.signal,...(ports.run??{remote:landRemoteFleetV1(root,environment,{},policy)})},policy);}
  finally{process.off("SIGINT",abort);process.off("SIGTERM",abort);}
  const problems=landResultProblemsV1(result);
  if(problems.length)throw refuseLandV1("failed","result.invalid",{details:problems.slice(0,3).join("; ")});
  write(options.json?JSON.stringify(result,null,2):renderLandResultV1(result,shown));
  return result.status==="queued"?3:result.status==="failed"?1:result.status==="refused"?2:0;
 }catch(error){
  if(!isRepoErrorV1(error))throw error;
  notice(renderRepoErrorV1(error,language));
  return 2;
 }
}

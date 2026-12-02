import {snapshotRetireBaseV1} from "../../📸️snapshot/🟦️.ts";
import {appendFileSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {landAppendLandingV1,landCadencePathsV1,landApplyV1,landAreaOfV1,landBaseProblemsV1,landCacheDirectoryV1,landOverlayBaseV1,landChangesetV1,landLiveHashV1,landLockV1,landVerifyChangesetV1,landMergeGitV1,landRebaseV1,landRecordRollbackV1,landRollbackChangesetV1,readLandPolicyV1,validateLandDocumentV1,type LandApplyPortsV1,type LandBaseProblemV1,type LandChangesetV1,type LandMergeV1,type LandOptionsV1,type LandPolicyV1} from "../🟦️.ts";
import {landChangedLiveV1,landChangesetInputsV1,landRecheckScopeV1,landSnapshotV1,type LandRecheckScopeV1,type LandSnapshotV1} from "../🔁️recheck/🟦️.ts";
import {landAdmitV1,landAwaitAdmissionV1,landRunningReadsV1,type LandCadencePathsV1,type LandRunningV1,type LandVerdictV1} from "../🚦️admission/🟦️.ts";
import {landBuildOverlayV1,landOverlayRootV1,landRemoveOverlayV1,landPauseV1} from "../🪟️overlay/🟦️.ts";
import {landRunGatesV1,landTestsV1,type LandGatePortsV1,type LandGateRowV1} from "../🔬️gates/🟦️.ts";
import {landTextV1,refuseLandV1,type LandLanguageV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";
import {landClaimLinesV1,type LandClaimsPortV1} from "../🛎️claims/🟦️.ts";

/** 📤️ The structured result of one run. */
export type LandResultV1=Readonly<{version:1;mode:"land"|"check"|"rollback";status:"landed"|"checked"|"failed"|"refused"|"queued"|"rolled-back";id:string;lane:string;seconds:number;areas:readonly string[];admission:LandAdmissionInfoV1;entries:readonly Readonly<{path:string;op:"write"|"delete";base:string|null;after:string|null;area:string}>[];gates:readonly LandGateRowV1[];rollback:string;landings:boolean;reason?:string;deferred?:readonly string[]}>;
/** 🚦️ What the result says about admission: whether a path is bound to a cadence, whether it may apply, the next fixed opening (`now` when open) and the operations it waits for. */
export type LandAdmissionInfoV1=Readonly<{bound:boolean;open:boolean;next:string;waiting:readonly Readonly<{id:string;command:string;paths:number;etaMs:number|null}>[]}>;
/** 🔌️ The seams of a run; tests replace the clock, the waits, the merge, the gates and the apply. */
export type LandFlowPortsV1=LandGatePortsV1&Readonly<{cacheDirectory?:string;merge?:LandMergeV1;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;apply?:Partial<Omit<LandApplyPortsV1,"lockRoot">>;lockPollMilliseconds?:number;running?:()=>Promise<readonly LandRunningV1[]|undefined>;claims?:LandClaimsPortV1;healthy?:(paths:readonly string[],say:(line:string)=>void)=>Promise<unknown>}>;
/** 🎬️ What one run is asked to do; `paths` (with `directory` as their base) verifies live files instead of a stage: only a check, nothing is applied; `changeset` is a changeset that is already built and settled (the cumulative one of a batch): only a check. */
export type LandRequestV1=Readonly<{mode:"land"|"check"|"rollback";directory?:string;paths?:readonly string[];changeset?:LandChangesetV1;id?:string;options:LandOptionsV1;language:LandLanguageV1;environment:NodeJS.ProcessEnv}>;

const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};

/** 🕐️ The local `HH:MM` of an epoch time. */
const clockOf=(ms:number):string=>new Date(ms).toTimeString().slice(0,5);

/** 🗣️ What an admission waits for in words: the running operations with their estimated end, else the next fixed window. */
export function landWaitingTextV1(state:Readonly<{next:string;waiting:readonly Readonly<{id:string;command:string;etaMs:number|null}>[]}>,language:LandLanguageV1):string{
 if(!state.waiting.length)return landTextV1(language,"admission.window",{next:state.next});
 return landTextV1(language,"admission.operations",{operations:state.waiting.map(row=>row.etaMs===null?landTextV1(language,"admission.operation",{id:row.id,command:row.command}):landTextV1(language,"admission.operation-eta",{id:row.id,command:row.command,eta:clockOf(row.etaMs)})).join("; ")});
}

/** 📝️ One line per moved base, in the chosen language. */
export const landProblemLinesV1=(problems:readonly LandBaseProblemV1[],language:LandLanguageV1):string[]=>problems.map(problem=>landTextV1(language,problem.kind==="stale"?"base.stale":problem.kind==="exists"?"base.exists":problem.kind==="gone"?"base.gone":"base.deleted-changed",{path:problem.path}));

/** 🔁️ Compares the bases of a changeset with the live tree and, with `rebase`, merges every stale file three-way onto the live version (the staged `directory` holds the bases); the one implementation of a single landing and of every changeset of a batch. A merge that conflicts, or without a merge tool, stays a problem and is named. `held` is the output of the stages that land before it (see `landBaseProblemsV1`): a base on such an output is compared with it and never rebased. */
export function landSettleBasesV1(root:string,directory:string|undefined,changeset:LandChangesetV1,rebase:boolean,merge:LandMergeV1,notice:(line:string)=>void,language:LandLanguageV1,held:ReadonlyMap<string,string|null>=new Map()):Readonly<{changeset:LandChangesetV1;problems:readonly LandBaseProblemV1[]}>{
 let problems=landBaseProblemsV1(root,changeset,held),settled=changeset;
 if(problems.length&&rebase&&directory!==undefined){
  const chained=problems.filter(problem=>held.has(problem.path)),rebased=landRebaseV1(root,directory,changeset,problems.filter(problem=>!held.has(problem.path)),merge);
  settled=rebased.changeset;problems=[...rebased.remaining,...chained];
  for(const path of rebased.merged)notice(landTextV1(language,"rebase.merged",{path}));
  if(rebased.unavailable)notice(landTextV1(language,"rebase.unavailable",{reason:"git merge-file"}));
  for(const problem of problems)if(problem.kind==="stale"&&!rebased.unavailable)notice(landTextV1(language,"rebase.conflict",{path:problem.path}));
 }
 return {changeset:settled,problems};
}

/** 🩸 Before the overlay of a landing is built: waits, bounded, while a record of the fleet store states a broken tree (typed wait naming the breaking origin and files); a stage that touches the failing files is the fix and never waits.
 * @see ../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts */
async function landWaitHealthyV1(root:string,environment:NodeJS.ProcessEnv,paths:readonly string[],language:LandLanguageV1,say:(line:string)=>void):Promise<unknown>{
 const{waitForHealthyTreeV1}=await import("../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts");
 return waitForHealthyTreeV1({root,environment,operation:"land",paths,languages:[language],say}).catch(()=>undefined);
}

/** 🔒️ Takes the overlay of one lane for this process (the run removes the overlay again when its gates are done: it is rebuilt from the live tree by every run, and a kept clone keeps every file of the tree as an entry on the host volume); an overlay held by a live process of another run is refused, one left by a dead process is taken over. */
function takeOverlayV1(overlay:string):()=>void{
 const lock=overlay+".lock";
 mkdirSync(resolve(overlay,".."),{recursive:true});
 for(let attempt=0;attempt<2;attempt++){
  try{mkdirSync(lock);writeFileSync(join(lock,"pid"),String(process.pid));return ()=>rmSync(lock,{recursive:true,force:true});}
  catch(error){
   if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;
   let pid=0;try{pid=Number(readFileSync(join(lock,"pid"),"utf8"));}catch{}
   if(pid>0&&alive(pid)&&pid!==process.pid)throw refuseLandV1("refused","overlay.busy",{lane:overlay.split(/[\\/]/u).pop()!});
   rmSync(lock,{recursive:true,force:true});
  }
 }
 throw refuseLandV1("refused","overlay.busy",{lane:overlay.split(/[\\/]/u).pop()!});
}

/** 🧭️ Runs one landing: stale-base check (or 3-way rebase), overlay build, the gates against the overlay, the slot wait, the area locks, the atomic apply, the rollback point and the landings entry. Refusals and failed gates apply nothing; a cancellation before the apply applies nothing; the apply itself is never interrupted. */
export async function landRunV1(root:string,request:LandRequestV1,ports:LandFlowPortsV1={},limits:LandPolicyV1=readLandPolicyV1()):Promise<LandResultV1>{
 const now=ports.now??Date.now,begin=now(),language=request.language,notice=ports.notice??(()=>{}),sleep=ports.sleep??landPauseV1,text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(language,key,values),lockRoot=resolve(root,limits.locks.root),cacheDirectory=ports.cacheDirectory??landCacheDirectoryV1(root,request.environment,limits);
 let changeset:LandChangesetV1,gates:readonly LandGateRowV1[]=[],id="",lane=request.options.lane??request.environment.SEMIO_LAND_LANE??"agent";
 const done=(status:LandResultV1["status"],extra:Partial<LandResultV1>={}):LandResultV1=>({version:1,mode:request.mode,status,id,lane,seconds:Math.round((now()-begin)/10)/100,areas:[...new Set(changeset?.entries.map(entry=>entry.area)??[])].sort(),admission:admissionInfo(),entries:changeset?.entries.map(entry=>({...entry}))??[],gates,rollback:"",landings:false,...deferred.length?{deferred:[...deferred]}:{},...extra});
 let bound=false,memo:LandSnapshotV1|undefined,verdict:LandVerdictV1|undefined,waitStart:number|undefined,paths:LandCadencePathsV1={closure:[],fixed:[]};const deferred:string[]=[];
 const admissionInfo=():LandAdmissionInfoV1=>({bound,open:verdict?.open??!bound,next:verdict===undefined?"":verdict.open?"now":verdict.next,waiting:(verdict?.waiting??[]).map(row=>({...row}))});
 const judge=async():Promise<LandVerdictV1>=>{const at=now();verdict=landAdmitV1({paths,nowMs:at,beginMs:begin,waitedMs:waitStart===undefined?0:at-waitStart,offsetMinutes:-new Date(at).getTimezoneOffset(),running:paths.closure.length?await (ports.running??(()=>landRunningReadsV1(root)))():[]},limits);return verdict;};
 const problemLines=(problems:readonly LandBaseProblemV1[]):string[]=>landProblemLinesV1(problems,language);
 if(request.mode==="rollback"){
  changeset=landRollbackChangesetV1(root,cacheDirectory,request.id!,limits);
  lane=request.options.lane??changeset.stage.lane;
 }else{
  if(request.paths!==undefined&&request.mode!=="check")throw refuseLandV1("usage","usage");
  if(request.changeset!==undefined&&request.mode!=="check")throw refuseLandV1("usage","usage");
  changeset=request.changeset??(request.paths!==undefined?landVerifyChangesetV1(root,request.directory!,request.paths,{lane,title:request.options.title??""},limits):landChangesetV1(request.directory!,limits));
  if(!changeset.entries.length)throw refuseLandV1("refused","changeset.empty");
  lane=request.options.lane??changeset.stage.lane;
 }
 id=changeset.stage.id;
 paths=landCadencePathsV1(changeset.entries.map(entry=>entry.path),limits);bound=paths.closure.length+paths.fixed.length>0;
 const verify=async():Promise<LandResultV1|undefined>=>{
  if(request.mode==="rollback")return undefined;
  notice(text("progress.bases",{count:changeset.entries.length}));
  const settled=request.changeset===undefined?landSettleBasesV1(root,request.directory,changeset,request.options.rebase,ports.merge??landMergeGitV1,notice,language):{changeset,problems:[]},problems=settled.problems;
  changeset=settled.changeset;
  if(problems.length)return done("refused",{reason:problemLines(problems).join("\n")});
  for(const line of await landClaimLinesV1(root,request.environment,lane,changeset.entries.map(entry=>entry.path),language,now(),ports.claims))notice(line);
  await(ports.healthy??((paths,say)=>landWaitHealthyV1(root,request.environment,paths,language,say)))(changeset.entries.map(entry=>entry.path),line=>{notice(line);});
  let scope:LandRecheckScopeV1|undefined;
  if(memo!==undefined){
   const changed=landChangedLiveV1(root,memo);
   scope=landRecheckScopeV1(memo,changed);
   if(!scope.stale.size){notice(text("recheck.unchanged"));gates=memo.rows;return undefined;}
   notice(text("recheck.scoped",{count:changed.length,gates:[...scope.stale].sort().join(", ")}));
  }
  const overlay=landOverlayRootV1(ports.cacheDirectory===undefined?landOverlayBaseV1(root,request.environment,limits):join(cacheDirectory,"overlay"),lane),release=takeOverlayV1(overlay);
  try{
   notice(text("progress.overlay",{directory:overlay}));
   await landBuildOverlayV1(root,overlay,changeset,ports,limits);
   const recorded=landSnapshotV1(root,changeset,landChangesetInputsV1(overlay,changeset,cacheDirectory,limits,root),[]);
   gates=await landRunGatesV1({root,overlay,cacheDirectory,changeset,language,bench:request.options.bench,...scope?{scope}:{}},{...ports,notice,deferred},limits);
   memo={...recorded,rows:gates};
  }finally{try{const stuck=limits.overlay.retain?undefined:await landRemoveOverlayV1(overlay,{...ports,sleep},limits);if(stuck!==undefined)notice(text("overlay.left",{directory:overlay,code:stuck}));else if(!limits.overlay.retain)await snapshotRetireBaseV1(overlay,request.environment).catch(()=>false);}finally{release();}}
  const failed=gates.filter(row=>row.status==="failed"||row.status==="unverified");
  if(failed.length)return done("failed",{reason:failed.map(row=>row.id+": "+row.detail.join(" | ")).join("\n")});
  return undefined;
 };
 try{
  const first=await verify();
  if(first)return first;
  if(request.mode==="check"||request.options.dryRun){if(bound)await judge();return done("checked");}
  const guard=(): void=>{if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");};
  guard();
  if(bound&&!request.options.outage){
   const judged=await landAwaitAdmissionV1({judge,now,sleep,signal:ports.signal,noWait:request.options.noWait,guard,begin:()=>{waitStart=now();},report:row=>notice(text("progress.admission-waiting",{what:landWaitingTextV1(row,language),seconds:Math.max(1,Math.round((row.nextMs!-now())/1000))}))});
   if(!judged.open){
    const what=landWaitingTextV1(judged,language);
    appendFileSync(join(lockRoot,limits.locks.admissionQueueFile),`${lane} ${id} ${new Date(now()).toTimeString().slice(0,8)} ${what}\n`);
    notice(text("admission.queued",{what}));
    return done("queued",{reason:text("totals.queued",{id,what})});
   }
   notice(text("progress.admitted",{reason:text(`reason.${judged.reason}` as LandTextKeyV1)}));
   if(waitStart!==undefined){
    notice(text("progress.recheck"));
    const second=await verify();
    if(second)return second;
   }
  }
  guard();
  notice(text("progress.lock",{areas:[...new Set(changeset.entries.map(entry=>entry.area))].sort().join(", ")}));
  const locks=await landLockV1(lockRoot,changeset.entries.map(entry=>entry.area),lane+" land",{now,sleep,signal:ports.signal,notice:(_key,values)=>notice(text("lock.waiting",values))},limits);
  let rollback="";
  try{
   if(request.mode==="land"){const late=landBaseProblemsV1(root,changeset);if(late.length)return done("refused",{reason:problemLines(late).join("\n")});}
   guard();
   rollback=landRecordRollbackV1(root,changeset,cacheDirectory,now());
   notice(text("progress.apply",{count:changeset.entries.length}));
   landApplyV1(root,changeset,{lockRoot,...ports.apply},limits);
   notice(text("progress.verify"));
   for(const entry of changeset.entries)if(landLiveHashV1(root,entry.path)!==entry.after)throw refuseLandV1("failed","apply.verify-failed",{path:entry.path});
  }finally{locks.release();}
  notice(text("rollback.recorded",{id:rollback}));
  const wave=request.options.wave??request.environment.SEMIO_LAND_WAVE??limits.landings.defaultWave;
  const file=landAppendLandingV1(root,wave,changeset,{rollback,areas:locks.areas,gates:gates.map(row=>row.id+" "+row.status+(row.notVerified?.length?" ("+text("landings.not-verified",{files:row.notVerified.join(", ")})+")":"")),heldMilliseconds:locks.heldMilliseconds(),atMs:now()},limits);
  notice(text("landings.appended",{file}));
  if(deferred.length&&request.mode==="land"){
   const live=await (ports.tests??landTestsV1)({overlay:root,files:[...new Set(deferred)],signal:ports.signal});
   if(!live.passed){
    for(const row of live.failures??[])notice(text("tests.live-red",{file:row.file}));
    const back=await landRunV1(root,{...request,mode:"rollback",id:rollback,options:{...request.options,outage:true}},ports,limits);
    return done("failed",{reason:[text("tests.live-red",{file:deferred.join(", ")}),...live.lines].join("\n"),rollback,landings:true,areas:[...locks.areas],...(back.status==="rolled-back"?{}:{})});
   }
  }
  return done(request.mode==="rollback"?"rolled-back":"landed",{rollback,landings:true,areas:[...locks.areas]});
 }catch(error){
  if(isRepoErrorV1(error)&&(error as {code?:string}).code==="cancelled"){notice(renderRepoErrorV1(error,language));return done("refused",{reason:text("cancelled")});}
  throw error;
 }
}

/** 🔎️ Whether a result document satisfies its closed schema; the problems are returned. */
export const landResultProblemsV1=(result:LandResultV1):readonly string[]=>validateLandDocumentV1("Result",result);

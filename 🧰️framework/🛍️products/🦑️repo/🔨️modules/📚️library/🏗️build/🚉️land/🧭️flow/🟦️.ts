import {snapshotRetireBaseV1} from "../../📸️snapshot/🪨️lane-store/🟦️.ts";
import {landTakenBackGateV1} from "../🕰️taken-back/🟦️.ts";
import {landJudgedV1,landMergedLinesV1,type LandJudgedMergeV1} from "../🧑‍⚖️judged/🟦️.ts";
import {appendFileSync} from "node:fs";
import {join,resolve,dirname} from "node:path";
import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {landAppendLandingV1,landCadencePathsV1,landAreaOfV1,landBaseProblemsV1,landHashV1,landCacheDirectoryV1,landChangesetV1,landLiveHashV1,landLockV1,landRollbackBeforeV1,landVerifyAppliedV1,landVerifyRefusalV1,landVerifyChangesetV1,landMergeGitV1,landMissingOriginalsV1,landPresentV1,landSourceV1,type LandConflictTextsV1,type LandMergedV1,landRebaseV1,landRecordRollbackV1,landRollbackChangesetV1,readLandPolicyV1,validateLandDocumentV1,type LandApplyPortsV1,type LandVerifyPortsV1,type LandVerifyProblemV1,type LandBaseProblemV1,type LandChangesetV1,type LandMergeV1,type LandOptionsV1,type LandPolicyV1} from "../🟦️.ts";
import {landOverlayBaseV1} from "../🏠️overlay-base/🟦️.ts";
import {landGroupedApplyV1} from "../🧩️group/🟦️.ts";
import {landAwaitPublishedV1,landPublishMarkV1,type LandPublishEntryV1,type LandPublishMarkV1} from "../📡️published/🟦️.ts";
import {announceLandingReadyV1,landingReadyDirectoryV1,refreshYieldPolicyV1,withdrawLandingReadyV1} from "../../🪪️graph-state/🙋️wanted/🚦️yield/🟦️.ts";
import {landShadowRuleV1} from "../🪞️shadow/🟦️.ts";
import {landChangedLiveV1,landChangedStagedV1,landLateChangesV1,landChangesetSnapshotV1,landDriftedV1,landKeptV1,landRecheckScopeV1,landSettleSnapshotV1,type LandRecheckScopeV1,type LandSnapshotV1} from "../🔁️recheck/🟦️.ts";
import {landLiveGapsV1} from "../🩺️live-gaps/🟦️.ts";
import {landGraphRoundV1,landStepV1,landSelectAffectedV1,landSourceProgressV1} from "../🕸️round/🟦️.ts";
import {landAdmitV1,landAwaitAdmissionV1,landRunningReadsV1,type LandCadencePathsV1,type LandRunningV1,type LandVerdictV1} from "../🚦️admission/🟦️.ts";
import {landRemoveOverlayV1,landPauseV1} from "../🪟️overlay/🟦️.ts";
import {landMarkGatesV1,landRecordGateWritesV1,landRefreshedBuildV1} from "../🪟️overlay/🔄️refresh/🟦️.ts";
import type {StageSyncJournalV1} from "../🎭️stage-run/🔁️change-sync/🟦️.ts";
import {stageRunReasonV1} from "../🎭️stage-run/📖️texts/🟦️.ts";
import {landAwaitOverlaySlotV1,readLandOverlaySlotPolicyV1} from "../🪟️overlay/🎰️slots/🟦️.ts";
import {landAffectedTestsV1,landRunGatesV1,landTestsV1,type LandGatePortsV1,type LandGateRowV1} from "../🔬️gates/🟦️.ts";
import {landTextV1,refuseLandV1,type LandLanguageV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";
import {landHoldAwaitV1,landHoldBlindV1} from "../✋️hold/🟦️.ts";
import {landClaimHoldV1,landClaimLinesV1,type LandClaimsPortV1} from "../🛎️claims/🟦️.ts";

/** 📤️ The structured result of one run. */
export type LandResultV1=Readonly<{version:1;mode:"land"|"check"|"rollback";status:"landed"|"checked"|"held"|"failed"|"refused"|"queued"|"rolled-back";id:string;lane:string;seconds:number;areas:readonly string[];admission:LandAdmissionInfoV1;entries:readonly Readonly<{path:string;op:"write"|"delete";base:string|null;after:string|null;area:string}>[];gates:readonly LandGateRowV1[];rollback:string;landings:boolean;reason?:string;deferred?:readonly string[];refusal?:"caused"|"infrastructure";causes?:readonly string[];unpublished?:readonly string[];conflicts?:readonly Readonly<{path:string}&LandConflictTextsV1>[];merged?:readonly LandJudgedMergeV1[];drifted?:Readonly<{count:number;paths:readonly string[]}>}>;
/** 🚦️ What the result says about admission: whether a path is bound to a cadence, whether it may apply, the next fixed opening (`now` when open) and the operations it waits for. */
export type LandAdmissionInfoV1=Readonly<{bound:boolean;open:boolean;next:string;waiting:readonly Readonly<{id:string;command:string;paths:number;etaMs:number|null}>[]}>;
/** 🔌️ The seams of a run; tests replace the clock, the waits, the merge, the gates and the apply. */
export type LandFlowPortsV1=LandGatePortsV1&Readonly<{takenBack?:typeof landTakenBackGateV1;snapshot?:(snapshot:LandSnapshotV1)=>void;liveGaps?:typeof landLiveGapsV1;skipped?:(kept:import("../🔁️recheck/🟦️.ts").LandKeptV1)=>void;cacheDirectory?:string;merge?:LandMergeV1;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;apply?:Partial<Omit<LandApplyPortsV1,"lockRoot">>;verify?:LandVerifyPortsV1;lockPollMilliseconds?:number;running?:()=>Promise<readonly LandRunningV1[]|undefined>;claims?:LandClaimsPortV1;healthy?:(paths:readonly string[],say:(line:string)=>void,signal?:AbortSignal)=>Promise<unknown>;journal?:StageSyncJournalV1|null;journalMark?:Parameters<typeof landChangesetSnapshotV1>[0]["journal"]}>;
/** 🎬️ What one run is asked to do; `paths` (with `directory` as their base) verifies live files instead of a stage: only a check, nothing is applied; `changeset` is a changeset that is already built and settled (the cumulative one of a batch): only a check. */
export type LandRequestV1=Readonly<{mode:"land"|"check"|"rollback";directory?:string;paths?:readonly string[];changeset?:LandChangesetV1;id?:string;options:LandOptionsV1;language:LandLanguageV1;environment:NodeJS.ProcessEnv}>;


/** 📡️ Waits until the replica took the applied entries as edits, says what it waits for and returns the paths it did not publish. */
export async function landConfirmPublishedV1(root:string,entries:readonly LandPublishEntryV1[],mark:LandPublishMarkV1|undefined,signal:AbortSignal|undefined,notice:(line:string)=>void,language:LandLanguageV1,limits:LandPolicyV1):Promise<readonly string[]>{
 if(mark===undefined)return [];
 const text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(language,key,values);
 const verdict=await landAwaitPublishedV1(root,entries,mark,{...signal?{signal}:{},report:(published,total)=>notice(text("publication.waiting",{published,total}))},limits);
 if(verdict.pending.length===0){notice(text("publication.done",{count:verdict.published.length}));return [];}
 for(const row of verdict.pending)notice(text(row.reason==="held"?"publication.held":"publication.unpublished",{path:row.path}));
 return verdict.pending.map(row=>row.path);
}

/** 🕐️ The local `HH:MM` of an epoch time. */
const clockOf=(ms:number):string=>new Date(ms).toTimeString().slice(0,5);

/** 🗣️ What an admission waits for in words: the running operations with their estimated end, else the next fixed window. */
export function landWaitingTextV1(state:Readonly<{next:string;waiting:readonly Readonly<{id:string;command:string;etaMs:number|null}>[]}>,language:LandLanguageV1):string{
 if(!state.waiting.length)return landTextV1(language,"admission.window",{next:state.next});
 return landTextV1(language,"admission.operations",{operations:state.waiting.map(row=>row.etaMs===null?landTextV1(language,"admission.operation",{id:row.id,command:row.command}):landTextV1(language,"admission.operation-eta",{id:row.id,command:row.command,eta:clockOf(row.etaMs)})).join("; ")});
}

/** 📝️ One line per moved base, in the chosen language. */
export const landProblemLinesV1=(problems:readonly LandBaseProblemV1[],language:LandLanguageV1):string[]=>problems.flatMap(problem=>problem.texts?[landTextV1(language,"base.stale",{path:problem.path}),...(["stage","live","base"]as const).map(side=>landTextV1(language,`conflict.${side}`,{path:problem.texts![side]}))]:[problem.kind==="original"?landTextV1(language,"base.original",{path:problem.path,base:problem.base!}):landTextV1(language,problem.kind==="stale"?"base.stale":problem.kind==="exists"?"base.exists":problem.kind==="gone"?"base.gone":"base.deleted-changed",{path:problem.path})]);

/** 🔁️ Compares the bases of a changeset with the live tree and, with `rebase`, first names every original missing in the staged `directory` and then merges every stale file three-way onto the live version; the one implementation of a single landing and of every changeset of a batch. A merge that conflicts, or without a merge tool, stays a problem and is named. `held` is the bytes the stages that land before it leave (`null` for a deletion): a base on such a path is compared with them and, with `rebase`, merged against them instead of the live file (see `landBaseProblemsV1`). */
export function landSettleBasesV1(root:string,directory:string|undefined,changeset:LandChangesetV1,rebase:boolean,merge:LandMergeV1,notice:(line:string)=>void,language:LandLanguageV1,held:ReadonlyMap<string,Uint8Array|null>=new Map(),merging:Readonly<{asked?:boolean;keep?:string;records?:string;limits?:LandPolicyV1}>={}):Readonly<{changeset:LandChangesetV1;problems:readonly LandBaseProblemV1[];merged:readonly LandMergedV1[]}>{
 const missing=rebase&&directory!==undefined?landMissingOriginalsV1(directory,changeset):[];
 if(missing.length)return {changeset,problems:missing,merged:[]};
 const merged:LandMergedV1[]=[];
 const present=landPresentV1(changeset,landBaseProblemsV1(root,changeset,new Map([...held].map(([path,bytes])=>[path,bytes===null?null:landHashV1(bytes)]))));
 let problems=present.remaining,settled=present.changeset;
 for(const path of present.present)notice(landTextV1(language,"base.present",{path}));
 if(problems.length&&rebase&&directory!==undefined){
  const rebased=landRebaseV1(root,directory,settled,problems,merge,held,merging);
  for(const path of rebased.merged)merged.push({path,...held.has(path)?{at:new Date().toISOString(),from:null}:landSourceV1(root,merging.records,path,rebased.changeset.entries.find(entry=>entry.path===path)!.base!,merging.limits)});
  settled=rebased.changeset;problems=rebased.remaining;
  for(const path of rebased.merged)notice(landTextV1(language,rebased.beside.includes(path)?"rebase.beside":"rebase.merged",{path}));
  if(rebased.unavailable)notice(landTextV1(language,"rebase.unavailable",{reason:"git merge-file"}));
  for(const problem of problems){
   const hunk=rebased.hunks.get(problem.path);
   if(hunk!==undefined)notice(landTextV1(language,"rebase.hunk",{path:problem.path,line:hunk.line,staged:hunk.staged,live:hunk.live,count:hunk.count}));
   else if(problem.kind==="stale"&&!rebased.unavailable)notice(landTextV1(language,"rebase.conflict",{path:problem.path}));
  }
 }
 return {changeset:settled,problems,merged};
}

/** 🩸 Before the overlay of a landing is built: waits, bounded, while a record of the fleet store states a broken tree (typed wait naming the breaking origin and files); a stage that touches the failing files is the fix and never waits.
 * @see ../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts */
async function landWaitHealthyV1(root:string,environment:NodeJS.ProcessEnv,paths:readonly string[],language:LandLanguageV1,say:(line:string)=>void,signal?:AbortSignal):Promise<unknown>{
 const{waitForHealthyTreeV1}=await import("../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts");
 return waitForHealthyTreeV1({root,environment,operation:"land",paths,languages:[language],say,...signal?{signal}:{}}).catch(()=>undefined);
}

/** 🧭️ Runs one landing: stale-base check (or 3-way rebase), overlay build, the gates against the overlay (the admission wait of a running operation starts beside them), the rest of that wait, the area locks, the atomic apply, the rollback point and the landings entry. Refusals and failed gates apply nothing; a cancellation before the apply applies nothing; the apply itself is never interrupted. */
export async function landRunV1(root:string,request:LandRequestV1,ports:LandFlowPortsV1={},limits:LandPolicyV1=readLandPolicyV1()):Promise<LandResultV1>{
 const now=ports.now??Date.now,begin=now(),language=request.language,notice=ports.notice??(()=>{}),sleep=ports.sleep??landPauseV1,text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(language,key,values),lockRoot=resolve(root,limits.locks.root),cacheDirectory=ports.cacheDirectory??landCacheDirectoryV1(root,request.environment,limits);
 const merged=new Map<string,LandMergedV1>();
 let changeset:LandChangesetV1,gates:readonly LandGateRowV1[]=[],id="",lane=request.options.lane??request.environment.SEMIO_LAND_LANE??"agent";
 const done=(status:LandResultV1["status"],extra:Partial<LandResultV1>={}):LandResultV1=>({version:1,mode:request.mode,status,id,lane,seconds:Math.round((now()-begin)/10)/100,areas:[...new Set(changeset?.entries.map(entry=>entry.area)??[])].sort(),admission:admissionInfo(),entries:changeset?.entries.map(entry=>({...entry}))??[],gates,rollback:"",landings:false,...deferred.length?{deferred:[...deferred]}:{},...extra});
 const repeated=ports.repeated??new Set<string>();
 let bound=false,rechecks=0,openedMs=begin,memo:LandSnapshotV1|undefined,verdict:LandVerdictV1|undefined,waitStart:number|undefined,paths:LandCadencePathsV1={closure:[],fixed:[]};const deferred:string[]=[];
 const admissionInfo=():LandAdmissionInfoV1=>({bound,open:verdict?.open??!bound,next:verdict===undefined?"":verdict.open?"now":verdict.next,waiting:(verdict?.waiting??[]).map(row=>({...row}))});
 const judge=async():Promise<LandVerdictV1>=>{const at=now();verdict=landAdmitV1({paths,nowMs:at,beginMs:openedMs,waitedMs:waitStart===undefined?0:at-waitStart,offsetMinutes:-new Date(at).getTimezoneOffset(),running:paths.closure.length?await (ports.running??(()=>landRunningReadsV1(root)))():[]},limits);return verdict;};
 const problemLines=(problems:readonly LandBaseProblemV1[]):string[]=>landProblemLinesV1(problems,language);
 if(request.mode==="rollback"){
  changeset=landRollbackChangesetV1(root,cacheDirectory,request.id!,limits);
  lane=request.options.lane??changeset.stage.lane;
 }else{
  if(request.paths!==undefined&&request.mode!=="check")throw refuseLandV1("usage","usage");
  if(request.changeset!==undefined&&request.mode!=="check")throw refuseLandV1("usage","usage");
  changeset=request.changeset??(request.paths!==undefined?landVerifyChangesetV1(root,request.directory!,request.paths,{lane,title:request.options.title??""},limits):landChangesetV1(request.directory!,limits));
  if(request.changeset===undefined&&(changeset.stage.closure!==undefined||changeset.stage.lockGroup!==undefined||Object.keys(changeset.stage.requires??{}).length))throw refuseLandV1("invalid","stage.invalid",{directory:request.directory??"",details:"prerequisite receipts require a batch"});
  if(!changeset.entries.length)throw refuseLandV1("refused","changeset.empty");
  lane=request.options.lane??changeset.stage.lane;
 }
 id=changeset.stage.id;
 paths=landCadencePathsV1(changeset.entries.map(entry=>entry.path),limits);bound=paths.closure.length+paths.fixed.length>0;
 const verify=async():Promise<LandResultV1|undefined>=>{
  if(request.mode==="rollback")return undefined;
  notice(text("progress.bases",{count:changeset.entries.length}));
  const settled=request.changeset===undefined?landSettleBasesV1(root,request.paths===undefined?request.directory:undefined,changeset,request.options.rebase,ports.merge??landMergeGitV1,notice,language,new Map(),{asked:request.options.resolveAddedLines,keep:join(cacheDirectory,"conflicts"),records:cacheDirectory,limits}):{changeset,problems:[],merged:[]},problems=settled.problems;
  changeset=settled.changeset;
  for(const row of settled.merged)merged.set(row.path,row);
  const conflicts=problems.flatMap(problem=>problem.texts?[{path:problem.path,...problem.texts}]:[]);
  if(problems.length)return done("refused",{reason:problemLines(problems).join("\n"),...conflicts.length?{conflicts}:{}});
  for(const line of await landClaimLinesV1(root,request.environment,lane,changeset.entries.map(entry=>entry.path),language,now(),ports.claims))notice(line);
  await(ports.healthy??((paths,say,signal)=>landWaitHealthyV1(root,request.environment,paths,language,say,signal)))(changeset.entries.map(entry=>entry.path),line=>{notice(line);},ports.signal);
  ports.signal?.throwIfAborted();
  const taken=await (ports.takenBack??landTakenBackGateV1)({root,changeset,...request.directory===undefined?{}:{stages:dirname(resolve(request.directory))},cacheDirectory,now:now(),language,notice,limits});
  if(taken.length)return done("refused",{reason:taken.join("\n")});
  const gaps=await (ports.liveGaps??landLiveGapsV1)({root,changeset,environment:request.environment??process.env,language,notice,log:join(cacheDirectory,"live-gaps",changeset.stage.id+".txt"),...ports.signal?{signal:ports.signal}:{}});
  if(gaps.length)return done("refused",{reason:gaps.join("\n")});
  let scope:LandRecheckScopeV1|undefined;
  if(memo!==undefined){
   await landSettleSnapshotV1(memo);
   const rule=landShadowRuleV1(cacheDirectory,limits.recheck),changed=[...landChangedLiveV1(root,memo,rule),...landChangedStagedV1(changeset,memo)];
   scope=landRecheckScopeV1(memo,changed,rule);
   const kept=landKeptV1(memo,scope,changed.length);
   if(changed.length&&kept.gates.length+kept.tests.length){notice(text("recheck.kept-report",{count:changed.length,kept:[...kept.gates,...kept.tests].join(", ")}));ports.skipped?.(kept);}
   if(!scope.stale.size){notice(text("recheck.unchanged"));gates=memo.rows;return undefined;}
   notice(text("recheck.scoped",{count:changed.length,gates:[...scope.stale].sort().join(", ")}));
  }
  const {overlay,release}=await landAwaitOverlaySlotV1(ports.cacheDirectory===undefined?landOverlayBaseV1(root,request.environment):join(cacheDirectory,"overlay"),{...ports.signal?{signal:ports.signal}:{},report:row=>notice(text("overlay.queued",row)),sleep},readLandOverlaySlotPolicyV1());
  let gated:number|undefined;
  try{
   notice(text("progress.overlay",{directory:overlay}));
   await landRefreshedBuildV1(root,overlay,changeset,ports,limits,{journal:ports.journal??null,now,render:(code,detail)=>stageRunReasonV1(language,code,detail),text,notice,...ports.signal?{signal:ports.signal}:{}});
   gated=landMarkGatesV1(overlay);
   let selection:ReturnType<typeof landAffectedTestsV1>|undefined;
   const affected:typeof landAffectedTestsV1=asked=>selection??=landStepV1({language,notice},"step.affected",async()=>ports.affected?ports.affected(asked):landSelectAffectedV1(asked,{language,notice}),files=>files.length);
   await landGraphRoundV1({root,overlay,changeset,limits,environment:request.environment??process.env,language,notice,...ports.signal?{signal:ports.signal}:{}},async()=>{
    const recorded=await landChangesetSnapshotV1({root,overlay,changeset,cacheDirectory,limits,environment:request.environment??process.env,affected,step:(name,work,count)=>landStepV1({language,notice},name,work,count),...ports.journalMark?{journal:ports.journalMark}:{},reading:{...ports.signal?{signal:ports.signal}:{},tick:landSourceProgressV1({language,notice})},unselected:reason=>notice(text("tests.affected-unrecorded",{reason})),...ports.stages===undefined?{}:{stages:ports.stages}});
    if(request.mode==="land"&&bound&&waitStart===undefined&&!(request.options.outage||request.options.dryRun||request.options.hold||request.options.awaitRelease)&&(await judge()).reason==="busy")waitStart=now();
    gates=await landRunGatesV1({root,overlay,cacheDirectory,changeset,language,bench:request.options.bench,...scope?{scope}:{}},{...ports,affected,notice,deferred,repeated},limits);
    memo={...recorded,rows:gates};
    ports.snapshot?.(memo);
   });
  }finally{try{if(gated!==undefined&&limits.overlay.retain)landRecordGateWritesV1(overlay,gated,{journal:ports.journal??null,text,notice,...ports.signal?{signal:ports.signal}:{}});const stuck=limits.overlay.retain?undefined:await landRemoveOverlayV1(overlay,{...ports,sleep},limits);if(stuck!==undefined)notice(text("overlay.left",{directory:overlay,code:stuck}));else if(!limits.overlay.retain)await snapshotRetireBaseV1(overlay,request.environment).catch(()=>false);}finally{release();}}
  const failed=gates.filter(row=>row.status==="failed"||row.status==="unverified");
  const infrastructure=failed.length>0&&failed.every(row=>row.status==="unverified"&&row.reason!=="too-large");
  if(failed.length)return done("failed",{reason:failed.map(row=>row.id+": "+row.detail.join(" | ")).join("\n"),refusal:infrastructure?"infrastructure":"caused",...infrastructure?{causes:[...new Set(failed.map(row=>row.cause??"host"))].sort()}:{}});
  return undefined;
 };
 const settle=async():Promise<LandResultV1|undefined>=>{
  if(memo!==undefined)await landSettleSnapshotV1(memo);
  if(waitStart!==undefined&&rechecks===0&&memo!==undefined&&!landDriftedV1(root,changeset,memo))notice(text("recheck.unchanged"));
  while(memo!==undefined&&request.mode==="land"&&request.changeset===undefined&&rechecks<limits.rechecks.maximum&&landDriftedV1(root,changeset,memo)){
   rechecks++;notice(text("drift.rechecking",{round:rechecks,maximum:limits.rechecks.maximum}));
   const again=await verify();
   if(again)return again;
   await landSettleSnapshotV1(memo);
  }
  return undefined;
 };
 const holding=request.mode==="land"?await landClaimHoldV1(root,request.environment,lane,changeset.entries.map(entry=>entry.path),now,ports.claims):()=>{};
 let applied=false;
 try{
  const first=await verify();
  if(first)return first;
  if(request.mode==="check"||request.options.dryRun){if(bound)await judge();return done("checked");}
  if(request.options.hold){if(bound)await judge();notice(text("hold.done",{count:changeset.entries.length}));return done("held");}
  const guard=(): void=>{if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");};
  guard();
  if(request.options.awaitRelease&&request.mode==="land"){
   if(!await landHoldAwaitV1({directory:cacheDirectory,id,rule:limits.hold,language,now,sleep,signal:ports.signal,notice})){if(bound)await judge();return done("held");}
   openedMs=now();
   if(memo!==undefined)await landSettleSnapshotV1(memo);
   const blind=memo===undefined||landHoldBlindV1(memo.journal);
   notice(text(blind?"hold.released-all":"hold.released",{id}));
   if(blind)memo=undefined;
   const again=blind?await verify():await settle();
   if(again)return again;
   rechecks=0;
  }
  const admit=async():Promise<LandResultV1|undefined>=>{
   const judged=await landAwaitAdmissionV1({judge,now,sleep,signal:ports.signal,noWait:request.options.noWait,guard,begin:()=>{waitStart??=now();},report:row=>{if(row.reason==="busy")announceLandingReadyV1(landingReadyDirectoryV1(root),process.pid,now()+refreshYieldPolicyV1.landingTtlMilliseconds);notice(text("progress.admission-waiting",{what:landWaitingTextV1(row,language),seconds:Math.max(1,Math.round((row.nextMs!-now())/1000))}));}});
   if(!judged.open){
    const what=landWaitingTextV1(judged,language);
    if(judged.reason==="busy")announceLandingReadyV1(landingReadyDirectoryV1(root),process.pid,now()+refreshYieldPolicyV1.landingQueuedTtlMilliseconds);
    appendFileSync(join(lockRoot,limits.locks.admissionQueueFile),`${lane} ${id} ${new Date(now()).toTimeString().slice(0,8)} ${what}\n`);
    notice(text("admission.queued",{what}));
    return done("queued",{reason:text("totals.queued",{id,what})});
   }
   notice(text("progress.admitted",{reason:text(`reason.${judged.reason}` as LandTextKeyV1)}));
   return undefined;
  };
  if(bound&&!request.options.outage){const queued=await admit();if(queued)return queued;}
  let locks:Awaited<ReturnType<typeof landLockV1>>;
  for(;;){
   const settled=await settle();
   if(settled)return settled;
   guard();
   if(bound&&!request.options.outage&&!(await judge()).open){const queued=await admit();if(queued)return queued;continue;}
   notice(text("progress.lock",{areas:[...new Set(changeset.entries.map(entry=>entry.area))].sort().join(", ")}));
   locks=await landLockV1(lockRoot,changeset.entries.map(entry=>entry.area),lane+" land",{now,sleep,signal:ports.signal,notice:(_key,values)=>notice(text("lock.waiting",values))},limits);
   if(request.mode!=="land"||!landBaseProblemsV1(root,changeset).length||!request.options.rebase||rechecks>=limits.rechecks.maximum)break;
   locks.release();
  }
  let rollback="",unreadable:readonly LandVerifyProblemV1[]|undefined,mark:LandPublishMarkV1|undefined,drifted:LandResultV1["drifted"];
  try{
   if(request.mode==="land"){const late=landBaseProblemsV1(root,changeset,new Map(),true);if(late.length)return done("refused",{reason:problemLines(late).join("\n")});}
   guard();
   if(request.mode==="land"&&memo!==undefined){await landSettleSnapshotV1(memo);drifted=landLateChangesV1(root,memo,changeset,limits);}
   rollback=landRecordRollbackV1(root,changeset,cacheDirectory,now());
   notice(text("progress.apply",{count:changeset.entries.length}));
   mark=await landPublishMarkV1(root);
   landGroupedApplyV1(root,changeset,{lockRoot,...ports.apply},lane+" land",language,notice,limits);
   notice(text("progress.verify"));
   const unconfirmed=landVerifyAppliedV1(root,changeset,{before:landRollbackBeforeV1(cacheDirectory,rollback),...ports.verify},limits);
   if(unconfirmed.length)unreadable=unconfirmed;
  }finally{locks.release();}
  if(unreadable!==undefined){
   if(request.mode==="land")await landRunV1(root,{...request,mode:"rollback",id:rollback,options:{...request.options,outage:true}},ports,limits).catch(()=>undefined);
   throw landVerifyRefusalV1(unreadable);
  }
  applied=true;
  withdrawLandingReadyV1(landingReadyDirectoryV1(root),process.pid);
  notice(text("rollback.recorded",{id:rollback}));
  const judged=landJudgedV1([...merged.values()],memo),remarks=landRemarksV1(judged,drifted);
  const wave=request.options.wave??request.environment.SEMIO_LAND_WAVE??limits.landings.defaultWave;
  const file=landAppendLandingV1(root,wave,changeset,{rollback,areas:locks.areas,gates:gates.map(row=>row.id+" "+row.status+(row.unsteady?.length?" ("+text("landings.unsteady",{files:row.unsteady.join(", ")})+")":"")+(row.notVerified?.length?" ("+text("landings.not-verified",{files:row.notVerified.join(", ")})+")":"")+(row.omitted?" ("+text("tests.omitted",row.omitted)+")":"")+(row.unplaced?" ("+text("tests.unplaced",row.unplaced)+")":"")),heldMilliseconds:locks.heldMilliseconds(),atMs:now(),...remarks===undefined?{}:{note:remarks}},limits);
  notice(text("landings.appended",{file}));
  if(deferred.length&&request.mode==="land"){
   const live=await (ports.tests??landTestsV1)({overlay:root,files:[...new Set(deferred)],signal:ports.signal});
   if(!live.passed){
    for(const row of live.failures??[])notice(text("tests.live-red",{file:row.file}));
    const back=await landRunV1(root,{...request,mode:"rollback",id:rollback,options:{...request.options,outage:true}},ports,limits);
    return done("failed",{reason:[text("tests.live-red",{file:deferred.join(", ")}),...live.lines].join("\n"),rollback,landings:true,areas:[...locks.areas],...(back.status==="rolled-back"?{}:{})});
   }
  }
  const unpublished=await landConfirmPublishedV1(root,changeset.entries,mark,ports.signal,notice,language,limits);
  return done(request.mode==="rollback"?"rolled-back":"landed",{rollback,landings:true,areas:[...locks.areas],...unpublished.length?{unpublished}:{},...judged.length?{merged:judged}:{},...drifted?{drifted}:{}});
 }catch(error){
  const cancelledRefusal=isRepoErrorV1(error)&&(error as {code?:string}).code==="cancelled";
  if(cancelledRefusal||ports.signal?.aborted){notice(cancelledRefusal?renderRepoErrorV1(error as never,language):text("cancelled"));return done("refused",{reason:text("cancelled")});}
  throw error;
 }finally{holding(applied);}
}

/** 📝️ What the record of a landing says after its gates, in English: what judged every merged file, the unjudged first, and what it landed on unseen. */
export const landRemarksV1=(merged:readonly LandJudgedMergeV1[],drifted:LandResultV1["drifted"]):string|undefined=>[...landMergedLinesV1(merged,"en"),...drifted?[landTextV1("en","totals.drifted",{count:drifted.count,paths:drifted.paths.join(", ")+(drifted.count>drifted.paths.length?", …":"")})]:[]].join(". ")||undefined;

/** 🔎️ Whether a result document satisfies its closed schema; the problems are returned. */
export const landResultProblemsV1=(result:LandResultV1):readonly string[]=>validateLandDocumentV1("Result",result);

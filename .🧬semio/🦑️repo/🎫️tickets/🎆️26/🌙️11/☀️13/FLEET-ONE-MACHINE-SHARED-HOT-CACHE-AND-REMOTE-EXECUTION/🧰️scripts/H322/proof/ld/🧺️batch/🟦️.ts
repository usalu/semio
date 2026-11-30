import {appendFileSync} from "node:fs";
import {basename,join,resolve} from "node:path";
import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {landAppendLandingV1,landApplyV1,landBaseProblemsV1,landCacheDirectoryV1,landCadencePathsV1,landChangesetV1,landLiveHashV1,landLockV1,landMergeGitV1,landRecordRollbackV1,type LandChangesetV1,type LandPolicyV1,readLandPolicyV1} from "../🟦️.ts";
import {landAdmitV1,landAwaitAdmissionV1,landRunningReadsV1,type LandCadencePathsV1,type LandVerdictV1} from "../🚦️admission/🟦️.ts";
import {landProblemLinesV1,landRunV1,landSettleBasesV1,landWaitingTextV1,type LandAdmissionInfoV1,type LandFlowPortsV1,type LandRequestV1,type LandResultV1} from "../🧭️flow/🟦️.ts";
import {landTextV1,refuseLandV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";

/** 🧺️ Why a staged changeset is not part of the batch: its `stage.json` is invalid, a base moved (and could not be rebased), it needs a stage that is not listed before it or that is left out (`order`, `dependency`), it shares a path with an earlier changeset, the declared maximum of stages or of gate runs is reached, or it is the first stage that turns the cumulative gates red (`red`) or leaves tests bound to the live workspace (`bound-tests`: it lands alone). `detail` says more in the chosen language. */
export type LandBatchLeftV1=Readonly<{id:string;reason:"red"|"bound-tests"|"overlap"|"limit"|"stale"|"invalid"|"order"|"dependency"|"budget";detail?:string}>;
/** 🏃️ One gate run of the judging: the stages of the cumulative overlay it held (in landing order) and whether it was green. */
export type LandBatchRunV1=Readonly<{ids:readonly string[];passed:boolean}>;
/** 🧺️ The result of one batch: one result per staged folder in the given order (the stages that landed or would land share the verdicts of the last green cumulative run), which of them landed together (each with its own rollback point in its result), which were left out and why, and the gate runs the judging took. */
export type LandBatchResultV1=Readonly<{version:1;status:"landed"|"failed"|"refused"|"queued";results:readonly LandResultV1[];landed:readonly string[];left:readonly LandBatchLeftV1[];runs:readonly LandBatchRunV1[];admission:LandAdmissionInfoV1;reason?:string}>;
/** 🎬️ A batch: the stage directories, in landing order, with the options of the command (`rebase` merges stale bases like a single landing). */
export type LandBatchRequestV1=Readonly<{directories:readonly string[];template:Omit<LandRequestV1,"mode"|"directory"|"paths"|"changeset"|"id">}>;

/** 🗺️ A stage of the plan: a key, unique in the batch, and the keys of the earlier stages it needs. */
export type LandPlanStageV1=Readonly<{key:string;after:readonly string[]}>;
/** 🗺️ What one gate run of the judging answered: green, or red with what kind of red (`bound-tests`: only tests bound to the live workspace are deferred). */
export type LandPlanVerdictV1=Readonly<{passed:true}>|Readonly<{passed:false;reason:"red"|"bound-tests"}>;
/** 🗺️ The plan of a batch: the keys that land together, the keys left out with their reason (`red`/`bound-tests` with the keys of the run that turned red, `dependency` with the key it needs, `budget`) and how many gate runs it took. */
export type LandPlanV1=Readonly<{kept:readonly string[];left:readonly Readonly<{key:string;reason:"red"|"bound-tests"|"dependency"|"budget";run?:readonly string[];needs?:string}>[];runs:number}>;

type Member=Readonly<{index:number;changeset:LandChangesetV1;after:readonly string[]}>;
const said=(error:unknown,language:"en"|"de"):string=>isRepoErrorV1(error)?renderRepoErrorV1(error,language):error instanceof Error?error.message:String(error);
const free=(paths:readonly string[],taken:ReadonlySet<string>):boolean=>!paths.some(path=>taken.has(path));

/** 🗺️ Plans which stages of an ordered batch land together, with the fewest gate runs that stay sound. The judged unit is always the cumulative overlay of a list of stages in landing order, so stage k is judged on the overlay that holds the green stages before it and the final list is one that a run judged green as a whole. One run judges all; when it is red, the smallest prefix that is red is found by binary search over the prefixes (each is a run), its last stage is the cause and is left out together with the stages that need it, and the rest is judged again (a prefix already judged is not run again). With a judge that is red exactly when the list holds a bad stage or a bad combination this equals taking the stages one by one in order and keeping each whose cumulative overlay is green, in about log2(n) runs per left-out stage instead of n. `maximumRuns` bounds the runs: when it is spent during a search, the longest prefix known green is kept and the rest is left out as `budget`.
 * @see ../🧪️tests/🐍️batch-plan.py the independent one-by-one oracle */
export async function landBatchPlanV1(stages:readonly LandPlanStageV1[],judge:(keys:readonly string[])=>Promise<LandPlanVerdictV1>,maximumRuns:number,guard:()=>void=()=>{}):Promise<LandPlanV1>{
 const memo=new Map<string,LandPlanVerdictV1>(),left:Array<LandPlanV1["left"][number]>=[],byKey=new Map(stages.map(stage=>[stage.key,stage]));
 let runs=0,alive=stages.map(stage=>stage.key);
 const ask=async(keys:readonly string[]):Promise<LandPlanVerdictV1|undefined>=>{
  const name=keys.join("\n"),known=memo.get(name);
  if(known!==undefined)return known;
  if(runs>=maximumRuns)return undefined;
  guard();runs++;
  const verdict=await judge(keys);memo.set(name,verdict);return verdict;
 };
 const budget=(keys:readonly string[]):void=>{for(const key of keys)left.push({key,reason:"budget"});};
 while(alive.length){
  const whole=await ask(alive);
  if(whole===undefined){budget(alive);alive=[];break;}
  if(whole.passed)break;
  let good=0,bad=alive.length,cause=whole,spent=false;
  while(bad-good>1){
   const middle=(good+bad)>>1,verdict=await ask(alive.slice(0,middle));
   if(verdict===undefined){spent=true;break;}
   if(verdict.passed)good=middle;else{bad=middle;cause=verdict;}
  }
  if(spent){budget(alive.slice(good));alive=alive.slice(0,good);break;}
  const culprit=alive[bad-1]!,gone=new Set([culprit]);
  left.push({key:culprit,reason:cause.reason,run:alive.slice(0,bad)});
  const rest:string[]=[];
  for(const key of alive.slice(bad)){
   const needs=byKey.get(key)!.after.find(name=>gone.has(name));
   if(needs===undefined)rest.push(key);else{gone.add(key);left.push({key,reason:"dependency",needs});}
  }
  alive=[...alive.slice(0,bad-1),...rest];
 }
 return {kept:alive,left,runs};
}

/** 🧱️ The cumulative changeset of stages that share no path: their entries, bytes, bases and deletions in one. */
const union=(changesets:readonly LandChangesetV1[],id:string):LandChangesetV1=>({stage:{version:1,id,lane:changesets[0]!.stage.lane,title:"",bases:Object.assign({},...changesets.map(row=>row.stage.bases)),deletes:changesets.flatMap(row=>row.stage.deletes)},entries:changesets.flatMap(row=>row.entries),bytes:new Map(changesets.flatMap(row=>[...row.bytes]))});

/** 🧺️ Lands an ordered list of file-disjoint changesets in one admission as one batch. Each directory is read (an invalid `stage.json` leaves only that stage out, with a typed reason in both languages), its bases are settled exactly as a single landing settles them (`--rebase` merges stale files three-way), stages that overlap, name a stage not listed before them (`after`) or exceed the declared maximum are left out, and the rest is judged as a cumulative overlay by `landBatchPlanV1` (every gate of a single landing, on the union of the stages, the test cap scaled by their number). Then the union of the areas is admitted and locked once and each changeset is applied atomically in the given order with its own rollback point and landings entry; a base that moved while the gates ran leaves that stage (and the stages that need it) out, and when one apply fails the ones already applied are rolled back and nothing of the batch stays.
 * @see ../🧭️flow/🟦️.ts one landing */
export async function landBatchV1(root:string,request:LandBatchRequestV1,ports:LandFlowPortsV1={},limits:LandPolicyV1=readLandPolicyV1()):Promise<LandBatchResultV1>{
 const now=ports.now??Date.now,begin=now(),options=request.template.options,language=request.template.language,text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(language,key,values),notice=ports.notice??(()=>{}),lockRoot=resolve(root,limits.locks.root),cacheDirectory=ports.cacheDirectory??landCacheDirectoryV1(root,request.template.environment,limits);
 const lane=options.lane??request.template.environment.SEMIO_LAND_LANE??"agent",rows:LandResultV1[]=[],leftRows=new Map<number,LandBatchLeftV1>(),runs:LandBatchRunV1[]=[];
 let verdict:LandVerdictV1|undefined,waitStart:number|undefined,paths:LandCadencePathsV1={closure:[],fixed:[]};
 const info=():LandAdmissionInfoV1=>({bound:paths.closure.length+paths.fixed.length>0,open:verdict?.open??true,next:verdict===undefined?"":verdict.open?"now":verdict.next,waiting:(verdict?.waiting??[]).map(row=>({...row}))});
 const blank=(id:string,status:LandResultV1["status"],reason:string,changeset?:LandChangesetV1):LandResultV1=>({version:1,mode:"land",status,id,lane,seconds:0,areas:[...new Set(changeset?.entries.map(entry=>entry.area)??[])].sort(),admission:info(),entries:changeset?.entries.map(entry=>({...entry}))??[],gates:[],rollback:"",landings:false,reason});
 const done=(status:LandBatchResultV1["status"],landed:readonly string[]=[],extra:Partial<LandBatchResultV1>={}):LandBatchResultV1=>({version:1,status,results:rows,landed,left:[...leftRows.entries()].sort((a,b)=>a[0]-b[0]).map(row=>row[1]),runs,admission:info(),...extra});
 const sleep=ports.sleep??((milliseconds:number)=>new Promise<void>(finish=>setTimeout(finish,milliseconds))),guard=():void=>{if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");};
 if(!request.directories.length)throw refuseLandV1("usage","usage");
 const leave=(index:number,id:string,reason:LandBatchLeftV1["reason"],detail:string|undefined,result:LandResultV1):void=>{leftRows.set(index,{id,reason,...detail===undefined?{}:{detail}});rows[index]=result;};
 const taken=new Set<string>(),candidates:Member[]=[],byIndex=new Map<number,Member>(),ids:string[]=[],read:(LandChangesetV1|string)[]=[];
 for(const [index,directory] of request.directories.entries()){
  guard();
  try{
   const changeset=landChangesetV1(directory,limits);
   if(!changeset.entries.length)throw refuseLandV1("refused","changeset.empty");
   read[index]=changeset;ids[index]=changeset.stage.id;
  }catch(error){
   if(!isRepoErrorV1(error))throw error;
   read[index]=said(error,language);ids[index]=basename(resolve(directory));
  }
 }
 for(const [index,directory] of request.directories.entries()){
  guard();
  const id=ids[index]!,loaded=read[index]!;
  if(typeof loaded==="string"){leave(index,id,"invalid",loaded,blank(id,"refused",loaded));continue;}
  const settled=landSettleBasesV1(root,directory,loaded,options.rebase,ports.merge??landMergeGitV1,notice,language),changeset=settled.changeset,needs=changeset.stage.after??[];
  if(settled.problems.length){const detail=landProblemLinesV1(settled.problems,language).join("\n");leave(index,id,"stale",detail,blank(id,"refused",detail,changeset));continue;}
  const unlisted=needs.find(name=>!ids.slice(0,index).includes(name)&&ids.slice(index+1).includes(name));
  if(unlisted!==undefined){const detail=text("batch.detail.order",{needs:unlisted});leave(index,id,"order",detail,blank(id,"refused",detail,changeset));continue;}
  const lost=needs.find(name=>[...leftRows.entries()].some(([other,row])=>other<index&&row.id===name));
  if(lost!==undefined){const detail=text("batch.detail.dependency",{needs:lost});leave(index,id,"dependency",detail,blank(id,"refused",detail,changeset));continue;}
  const own=changeset.entries.map(entry=>entry.path);
  if(!free(own,taken)){leave(index,id,"overlap",undefined,blank(id,"refused",text("batch.left.overlap"),changeset));continue;}
  if(candidates.length>=limits.cadence.batch.maximumChangesets){leave(index,id,"limit",undefined,blank(id,"refused",text("batch.left.limit"),changeset));continue;}
  for(const path of own)taken.add(path);
  const row={index,changeset,after:needs};candidates.push(row);byIndex.set(index,row);
 }
 const stages=candidates.map(row=>({key:String(row.index),after:row.after.flatMap(name=>candidates.filter(other=>other.index<row.index&&other.changeset.stage.id===name).map(other=>String(other.index)))}));
 const judged=new Map<string,LandResultV1>(),scaled={...limits,gates:{...limits.gates,maximumTests:limits.gates.maximumTests*Math.max(1,candidates.length)}} as LandPolicyV1,total=limits.cadence.batch.maximumRuns;
 const judge=async(keys:readonly string[]):Promise<LandPlanVerdictV1>=>{
  const members=keys.map(key=>byIndex.get(Number(key))!),id=members.map(row=>row.changeset.stage.id).join("+");
  notice(text("batch.run",{count:members.length,run:runs.length+1,maximum:total,ids:id.length>120?id.slice(0,117)+"...":id}));
  const result=await landRunV1(root,{...request.template,options:{...options,rebase:false},mode:"check",changeset:union(members.map(row=>row.changeset),id)},ports,scaled);
  guard();
  judged.set(keys.join("\n"),result);
  const passed=result.status==="checked"&&!result.deferred?.length;
  runs.push({ids:members.map(row=>row.changeset.stage.id),passed});
  return passed?{passed:true}:{passed:false,reason:result.status==="checked"?"bound-tests":"red"};
 };
 const plan=stages.length?await landBatchPlanV1(stages,judge,total,guard):{kept:[] as string[],left:[],runs:0};
 const resultOf=(keys:readonly string[]):LandResultV1=>judged.get(keys.join("\n"))!;
 for(const row of plan.left){
  const index=Number(row.key),member=byIndex.get(index)!,id=member.changeset.stage.id;
  if(row.reason==="dependency"){const detail=text("batch.detail.dependency",{needs:ids[Number(row.needs)]!});leave(index,id,"dependency",detail,blank(id,"refused",detail,member.changeset));continue;}
  if(row.reason==="budget"){const detail=text("batch.detail.budget",{maximum:total});leave(index,id,"budget",detail,blank(id,"refused",detail,member.changeset));continue;}
  const run=resultOf(row.run!),detail=row.reason==="red"?text("batch.detail.red",{count:row.run!.length,gates:run.gates.filter(gate=>gate.status==="failed"||gate.status==="unverified").map(gate=>gate.id).join(", ")||"-"}):text("batch.detail.bound-tests",{files:(run.deferred??[]).join(", ")});
  leave(index,id,row.reason,detail,{...run,id,entries:member.changeset.entries.map(entry=>({...entry})),areas:[...new Set(member.changeset.entries.map(entry=>entry.area))].sort()});
 }
 const final=plan.kept.length?resultOf(plan.kept):undefined;
 const accepted=plan.kept.map(key=>byIndex.get(Number(key))!);
 for(const member of accepted)rows[member.index]={...final!,id:member.changeset.stage.id,entries:member.changeset.entries.map(entry=>({...entry})),areas:[...new Set(member.changeset.entries.map(entry=>entry.area))].sort()};
 if(!accepted.length)return done("refused",[],{reason:text("batch.empty")});
 paths=landCadencePathsV1(accepted.flatMap(row=>row.changeset.entries.map(entry=>entry.path)),limits);
 const id=accepted.map(row=>row.changeset.stage.id).join("+");
 const judgeAdmission=async():Promise<LandVerdictV1>=>{const at=now();verdict=landAdmitV1({paths,nowMs:at,beginMs:begin,waitedMs:waitStart===undefined?0:at-waitStart,offsetMinutes:-new Date(at).getTimezoneOffset(),running:paths.closure.length?await (ports.running??(()=>landRunningReadsV1(root)))():[]},limits);return verdict;};
 if(!options.outage&&paths.closure.length+paths.fixed.length>0){
  const admitted=await landAwaitAdmissionV1({judge:judgeAdmission,now,sleep,signal:ports.signal,noWait:options.noWait,guard,begin:()=>{waitStart=now();},report:row=>notice(text("progress.admission-waiting",{what:landWaitingTextV1(row,language),seconds:Math.max(1,Math.round((row.nextMs!-now())/1000))}))});
  if(!admitted.open){
   const what=landWaitingTextV1(admitted,language);
   appendFileSync(join(lockRoot,limits.locks.admissionQueueFile),`${lane} ${id} ${new Date(now()).toTimeString().slice(0,8)} ${what}\n`);
   notice(text("admission.queued",{what}));
   return done("queued",[],{reason:text("totals.queued",{id,what})});
  }
  notice(text("progress.admitted",{reason:text(`reason.${admitted.reason}` as LandTextKeyV1)}));
 }
 guard();
 notice(text("progress.lock",{areas:[...new Set(accepted.flatMap(row=>row.changeset.entries.map(entry=>entry.area)))].sort().join(", ")}));
 const locks=await landLockV1(lockRoot,accepted.flatMap(row=>row.changeset.entries.map(entry=>entry.area)),lane+" land batch",{now,sleep,signal:ports.signal,notice:(_key,values)=>notice(text("lock.waiting",values))},limits);
 const applied:{index:number;rollback:string;changeset:LandChangesetV1}[]=[];
 let failure:string|undefined;
 try{
  const gone=new Set<string>(),ready=accepted.filter(row=>{
   const late=landBaseProblemsV1(root,row.changeset),needs=row.after.find(name=>gone.has(name));
   if(late.length||needs!==undefined){
    const id=row.changeset.stage.id,detail=late.length?landProblemLinesV1(late,language).join("\n"):text("batch.detail.dependency",{needs:needs!});
    gone.add(id);leave(row.index,id,late.length?"stale":"dependency",detail,blank(id,"refused",detail,row.changeset));
    return false;
   }
   return true;
  });
  guard();
  for(const row of ready){
   const rollback=landRecordRollbackV1(root,row.changeset,cacheDirectory,now());
   notice(text("progress.apply",{count:row.changeset.entries.length}));
   try{
    landApplyV1(root,row.changeset,{lockRoot,...ports.apply},limits);
    for(const entry of row.changeset.entries)if(landLiveHashV1(root,entry.path)!==entry.after)throw refuseLandV1("failed","apply.verify-failed",{path:entry.path});
   }catch(error){failure=said(error,language);break;}
   applied.push({index:row.index,rollback,changeset:row.changeset});
  }
 }finally{locks.release();}
 if(failure!==undefined){
  const stuck:string[]=[];
  for(const row of [...applied].reverse())try{await landRunV1(root,{...request.template,options:{...options,outage:true},mode:"rollback",id:row.rollback},ports,limits);}catch(error){stuck.push(row.rollback+": "+said(error,language));}
  return done("failed",[],{reason:[text("batch.rolled-back",{count:applied.length-stuck.length,details:failure}),...stuck].join("\n")});
 }
 const wave=options.wave??request.template.environment.SEMIO_LAND_WAVE??limits.landings.defaultWave;
 for(const row of applied){
  landAppendLandingV1(root,wave,row.changeset,{rollback:row.rollback,areas:locks.areas,gates:["batch"],heldMilliseconds:locks.heldMilliseconds(),atMs:now()},limits);
  rows[row.index]={...rows[row.index]!,status:"landed",mode:"land",rollback:row.rollback,landings:true,areas:[...locks.areas]};
 }
 return done(applied.length?"landed":"refused",applied.map(row=>rows[row.index]!.id),applied.length?{}:{reason:text("batch.empty")});
}

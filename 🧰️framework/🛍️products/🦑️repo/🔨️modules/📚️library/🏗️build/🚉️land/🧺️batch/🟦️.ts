import {appendFileSync} from "node:fs";
import {landLateChangesV1,landSettleSnapshotV1,type LandSnapshotV1} from "../🔁️recheck/🟦️.ts";
import type {LandMergedV1} from "../🟦️.ts";
import {basename,dirname,join,resolve} from "node:path";
import {landTakenBackGateV1} from "../🕰️taken-back/🟦️.ts";
import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {landAppendLandingV1,landBaseProblemsV1,landCacheDirectoryV1,landCadencePathsV1,landChangesetV1,landClosureIdentityV1,landLockGroupIdentityV1,landLockV1,landRollbackBeforeV1,landStageReceiptV1,landVerifyAppliedV1,landVerifyRefusalV1,landMergeGitV1,landRecordRollbackV1,type LandChangesetV1,type LandPolicyV1,readLandPolicyV1} from "../🟦️.ts";
import {landGroupedApplyV1} from "../🧩️group/🟦️.ts";
import {landPublishMarkV1} from "../📡️published/🟦️.ts";
import {landAdmitV1,landAwaitAdmissionV1,landRunningReadsV1,type LandCadencePathsV1,type LandVerdictV1} from "../🚦️admission/🟦️.ts";
import {landRemarksV1,landConfirmPublishedV1,landProblemLinesV1,landRunV1,landSettleBasesV1,landWaitingTextV1,type LandAdmissionInfoV1,type LandFlowPortsV1,type LandRequestV1,type LandResultV1} from "../🧭️flow/🟦️.ts";
import {landJudgedV1} from "../🧑‍⚖️judged/🟦️.ts";
import {landClosureSourcesV1} from "./📌️sources/🟦️.ts";
import {landTextV1,refuseLandV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";

/** 🧺️ Why a staged changeset is not part of the batch: its `stage.json` is invalid, a base moved (and could not be rebased), it needs a stage that is not listed before it or that is left out (`order`, `dependency`), it shares a path with an earlier changeset, the declared maximum of stages or of gate runs is reached, or it is the first stage that turns the cumulative gates red (`red`) or leaves tests bound to the live workspace (`bound-tests`: it lands alone). `detail` says more in the chosen language. */
export type LandBatchLeftV1=Readonly<{id:string;reason:"red"|"bound-tests"|"overlap"|"limit"|"stale"|"invalid"|"order"|"dependency"|"budget";detail?:string}>;
/** 🏃️ One gate run of the judging: the stages of the cumulative overlay it held (in landing order) and whether it was green. */
export type LandBatchRunV1=Readonly<{ids:readonly string[];passed:boolean}>;
/** 🧺️ The result of one batch: one result per staged folder in the given order (the stages that landed or would land share the verdicts of the last green cumulative run), which of them landed together (each with its own rollback point in its result), which were left out and why, and the gate runs the judging took. */
export type LandBatchResultV1=Readonly<{version:1;status:"landed"|"checked"|"held"|"failed"|"refused"|"queued";results:readonly LandResultV1[];landed:readonly string[];left:readonly LandBatchLeftV1[];runs:readonly LandBatchRunV1[];admission:LandAdmissionInfoV1;reason?:string}>;
/** 🎬️ A batch: the stage directories, in landing order, with the options of the command (`rebase` merges stale bases like a single landing). */
export type LandBatchRequestV1=Readonly<{directories:readonly string[];template:Omit<LandRequestV1,"mode"|"directory"|"paths"|"changeset"|"id">}>;

/** 🗺️ A stage of the plan: a key, unique in the batch, and the keys of the earlier stages it needs. */
export type LandPlanStageV1=Readonly<{key:string;after:readonly string[]}>;
/** 🗺️ What one gate run of the judging answered: green, or red with what kind of red (`bound-tests`: only tests bound to the live workspace are deferred). A red run may name the stages whose files its failing gates blame (`blame`: key to those files). */
export type LandPlanVerdictV1=Readonly<{passed:true}>|Readonly<{passed:false;reason:"red"|"bound-tests";blame?:Readonly<Record<string,readonly string[]>>}>;
/** 🗺️ The plan of a batch: the keys that land together, the keys left out with their reason (`red`/`bound-tests` with the keys of the run that turned red and, when that run named their files, those `files`; `dependency` with the key it needs; `budget`) and how many gate runs it took. */
export type LandPlanV1=Readonly<{kept:readonly string[];left:readonly Readonly<{key:string;reason:"red"|"bound-tests"|"dependency"|"budget";run?:readonly string[];needs?:string;files?:readonly string[]}>[];runs:number}>;

type Member=Readonly<{index:number;changeset:LandChangesetV1;after:readonly string[];ancestors:ReadonlySet<number>}>;
const said=(error:unknown,language:"en"|"de"):string=>isRepoErrorV1(error)?renderRepoErrorV1(error,language):error instanceof Error?error.message:String(error);

/** 🗺️ Plans which stages of an ordered batch land together, with the fewest gate runs that stay sound. The judged unit is always the cumulative overlay of a list of stages in landing order, so stage k is judged on the overlay that holds the green stages before it and the final list is one that a run judged green as a whole. One run judges all; when it is red there are two ways to the cause. When the red run names the files of some stages (`blame`) and not of all, those stages are left out together with the stages that need them and the rest is judged again (one run per round, no search). Otherwise the smallest prefix that is red is found by halving between the longest prefix known green and the whole list (each probe is a run), its last stage is the cause and is left out together with the stages that need it, and the rest is judged again with that prefix already known green (a list already judged is not run again). With a judge that is red exactly when the list holds a bad stage or a bad combination this equals taking the stages one by one in order and keeping each whose cumulative overlay is green, in at most log2(n) runs per left-out stage instead of n. `maximumRuns` bounds the runs: when it is spent during a search, the longest prefix known green is kept and the rest is left out as `budget`.
 * @see ../🧪️tests/🐍️batch-plan.py the independent one-by-one oracle */
export async function landBatchPlanV1(stages:readonly LandPlanStageV1[],judge:(keys:readonly string[])=>Promise<LandPlanVerdictV1>,maximumRuns:number,guard:()=>void=()=>{}):Promise<LandPlanV1>{
 const memo=new Map<string,LandPlanVerdictV1>(),left:Array<LandPlanV1["left"][number]>=[],byKey=new Map(stages.map(stage=>[stage.key,stage]));
 let runs=0,alive=stages.map(stage=>stage.key),known=0;
 const ask=async(keys:readonly string[]):Promise<LandPlanVerdictV1|undefined>=>{
  const name=keys.join("\n"),seen=memo.get(name);
  if(seen!==undefined)return seen;
  if(runs>=maximumRuns)return undefined;
  guard();runs++;
  const verdict=await judge(keys);memo.set(name,verdict);return verdict;
 };
 const budget=(keys:readonly string[]):void=>{for(const key of keys)left.push({key,reason:"budget"});};
 const follow=(rest:readonly string[],gone:Set<string>):string[]=>{
  const kept:string[]=[];
  for(const key of rest){
   if(gone.has(key))continue;
   const needs=byKey.get(key)!.after.find(name=>gone.has(name));
   if(needs===undefined)kept.push(key);else{gone.add(key);left.push({key,reason:"dependency",needs});}
  }
  return kept;
 };
 while(alive.length){
  const whole=await ask(alive);
  if(whole===undefined){budget(alive);alive=[];break;}
  if(whole.passed)break;
  const named=whole.blame===undefined?[]:alive.filter(key=>(whole.blame![key]?.length??0)>0);
  if(named.length&&named.length<alive.length){
   const gone=new Set<string>(),pool=new Set(named),first=alive.findIndex(key=>pool.has(key)),run=[...alive],rest:string[]=[];
   for(const key of alive){
    const needs=byKey.get(key)!.after.find(name=>gone.has(name));
    if(needs!==undefined){gone.add(key);left.push({key,reason:"dependency",needs});}
    else if(pool.has(key)){gone.add(key);left.push({key,reason:whole.reason,run,files:whole.blame![key]!});}
    else rest.push(key);
   }
   known=Math.min(known,first);alive=rest;
   continue;
  }
  let good=known,bad=alive.length,cause=whole,spent=false;
  while(bad-good>1){
   const middle=(good+bad)>>1,verdict=await ask(alive.slice(0,middle));
   if(verdict===undefined){spent=true;break;}
   if(verdict.passed)good=middle;else{bad=middle;cause=verdict;}
  }
  if(spent){budget(alive.slice(good));alive=alive.slice(0,good);break;}
  const culprit=alive[bad-1]!,gone=new Set([culprit]);
  left.push({key:culprit,reason:cause.reason,run:alive.slice(0,bad)});
  known=good;alive=[...alive.slice(0,bad-1),...follow(alive.slice(bad),gone)];
 }
 return {kept:alive,left,runs};
}

/** 🔎️ Which stage a failing gate blames: each file of `files` (the typed `blame` of the failed gate rows, only what the batch itself causes, never a line of their text) that is a staged path, or the tail of one (at least a folder and a file name), blames the last stage of the list that writes it, because the file a gate reports is the one the newest stage left. Stages are `key` and the staged `paths`; a failure that names no staged path blames nobody, so the planner halves. */
export function landBlameV1(members:readonly Readonly<{key:string;paths:readonly string[]}>[],files:readonly string[]):Readonly<Record<string,readonly string[]>>{
 const owner=new Map<string,string>(),found=new Map<string,Set<string>>();
 for(const member of members)for(const path of member.paths)owner.set(path,member.key);
 for(const file of files){
  const name=file.replaceAll("\\","/").replace(/^(\.\/)+/u,"");
  if(!name.includes("/"))continue;
  for(const [path,key] of owner)if(path===name||path.endsWith("/"+name)){const row=found.get(key)??new Set<string>();row.add(path);found.set(key,row);}
 }
 return Object.fromEntries([...found].map(([key,paths])=>[key,[...paths].sort()]));
}

/** 🧭️ The landing order of a batch: the given order, except that a stage comes after every stage it names in `after` (a stable topological order: the earliest listed stage that is ready goes first). `needs[i]` are the ids stage i needs, `ids[i]` its id; a name that is no stage of the batch is ignored. The stages of a cycle of `after` (and those that cannot be placed because of one) are returned in `cyclic`. */
export function landChainOrderV1(ids:readonly string[],needs:readonly (readonly string[])[]):Readonly<{order:readonly number[];cyclic:readonly number[]}>{
 const parents=needs.map((names,index)=>new Set(names.flatMap(name=>ids.flatMap((id,other)=>id===name&&other!==index?[other]:[])))),placed=new Set<number>(),order:number[]=[];
 for(let progress=true;progress&&order.length<ids.length;){
  progress=false;
  for(let index=0;index<ids.length;index++){
   if(placed.has(index)||![...parents[index]!].every(other=>placed.has(other)))continue;
   placed.add(index);order.push(index);progress=true;break;
  }
 }
 return {order,cyclic:ids.flatMap((_,index)=>placed.has(index)?[]:[index])};
}

/** 🔗️ The path-to-output map of the stages of a batch that land before a stage: for each path, the hash the newest of them leaves (`null` for a deletion), so a base of a following stage is compared with it instead of the live file. */
export function landChainHeldV1(changeset:LandChangesetV1,outputs:ReadonlyMap<string,string|null>):ReadonlyMap<string,string|null>{
 return new Map(changeset.entries.flatMap(entry=>outputs.has(entry.path)?[[entry.path,outputs.get(entry.path) as string|null] as const]:[]));
}

/** 🧾️ Refuses a prerequisite receipt unless the named parent is present exactly once and has the recorded changeset. */
export function landReceiptMismatchV1(changeset:LandChangesetV1,parents:readonly LandChangesetV1[]):readonly [string,string]|undefined{
 const needs=changeset.stage.after??[];
 return Object.entries(changeset.stage.requires??{}).find(([name,hash])=>!needs.includes(name)||parents.filter(parent=>parent.stage.id===name).length!==1||landStageReceiptV1(parents.find(parent=>parent.stage.id===name)!)!==hash);
}

const sameKeys=(first:readonly string[],second:readonly string[]):boolean=>JSON.stringify([...first].sort())===JSON.stringify([...second].sort());
const orderedPins=(value:Readonly<Record<string,string|null>>):string=>JSON.stringify(Object.entries(value).sort(([a],[b])=>a<b?-1:a>b?1:0));

/** 🧾️ Verifies the complete source closure and every bounded slice of its Cargo locks. */
export function landClosedLockV1(changesets:readonly LandChangesetV1[]):LandChangesetV1|undefined{
 const locks=changesets.filter(row=>Object.keys(row.stage.requires??{}).length>0);
 const sources=changesets.filter(row=>!Object.keys(row.stage.requires??{}).length);
 const first=locks[0],sourceIds=sources.map(row=>row.stage.id);
 if(!first||!sources.length||changesets.some(row=>row.stage.closure===undefined||row.stage.closure!==first.stage.closure)
   ||new Set(changesets.map(row=>row.stage.id)).size!==changesets.length||sources.some(row=>row.stage.lockGroup!==undefined)
   ||landClosureIdentityV1(sources)!==first.stage.closure) return undefined;
 const inputPaths=new Set(sources.flatMap(row=>row.entries.map(entry=>entry.path)));
 if(!sameKeys(sourceIds,Object.keys(first.stage.requires??{}))||!sameKeys(sourceIds,first.stage.after??[])
   ||Object.keys(first.stage.sourcePins??{}).some(path=>inputPaths.has(path))
   ||landReceiptMismatchV1(first,sources)) return undefined;
 const group=first.stage.lockGroup;
 if(group===undefined) return locks.length===1?first:undefined;
 if(group.count!==locks.length||first.stage.sourcePins===undefined||first.stage.manifestInventory===undefined
   ||landLockGroupIdentityV1(locks)!==group.sha256) return undefined;
 const pinned=orderedPins(first.stage.sourcePins),receipts=orderedPins(first.stage.requires??{}),paths=new Set(inputPaths);
 for(const lock of locks){
  const {stage,entries}=lock;
  if(stage.lockGroup?.count!==group.count||stage.lockGroup?.sha256!==group.sha256
    ||stage.lane!==first.stage.lane||stage.manifestInventory!==first.stage.manifestInventory
    ||stage.sourcePins===undefined||orderedPins(stage.sourcePins)!==pinned
    ||orderedPins(stage.requires??{})!==receipts||!sameKeys(sourceIds,stage.after??[])
    ||stage.takesBack?.length||!entries.length) return undefined;
  for(const entry of entries){
   if(basename(entry.path)!=="Cargo.lock"||paths.has(entry.path)||Object.hasOwn(stage.sourcePins,entry.path)) return undefined;
   paths.add(entry.path);
  }
 }
 return first;
}

/** 🧱️ The cumulative changeset of stages in landing order: for a path that several stages write (a chain), one entry from the first base to the last output (a path created and deleted again drops out), the bytes of the last writer; the entries, bases and deletions of the others in one. */
export function landChainUnionV1(changesets:readonly LandChangesetV1[],id:string):LandChangesetV1{
 const entries=new Map<string,LandChangesetV1["entries"][number]>(),bytes=new Map<string,Uint8Array>();
 for(const changeset of changesets)for(const entry of changeset.entries){
  const first=entries.get(entry.path);
  entries.set(entry.path,first===undefined?entry:{...entry,base:first.base});
  const content=changeset.bytes.get(entry.path);
  if(content===undefined)bytes.delete(entry.path);else bytes.set(entry.path,content);
 }
 const rows=[...entries.values()].filter(entry=>!(entry.op==="delete"&&entry.base===null)&&!(entry.op==="write"&&entry.base===entry.after));
 const takesBack=changesets.flatMap(changeset=>changeset.stage.takesBack??[]);
 return {stage:{version:1,id,...takesBack.length?{takesBack}:{},lane:changesets[0]!.stage.lane,title:"",bases:Object.fromEntries(rows.map(entry=>[entry.path,entry.base])),deletes:rows.filter(entry=>entry.op==="delete").map(entry=>entry.path)},entries:rows,bytes:new Map(rows.flatMap(entry=>bytes.has(entry.path)?[[entry.path,bytes.get(entry.path)!] as const]:[]))};
}

/** 🧺️ Lands a list of changesets in one admission as one batch, in `after` order (a stage comes after the stages it names, otherwise in the given order; a cycle of `after` leaves its stages out as `order`). Each directory is read (an invalid `stage.json` leaves only that stage out, with a typed reason in both languages) and its bases are settled exactly as a single landing settles them (stale files are merged three-way unless `--no-rebase`), except that a base on a path that a stage it needs (directly or through others) writes is compared with that stage's output instead of the live file and, when it differs, merged against that output: a chain of stages that build on each other is stale only where it truly conflicts. Stages that share a path without needing each other, or exceed the declared maximum, are left out, and the rest is judged as a cumulative overlay by `landBatchPlanV1` (every gate of a single landing, on the union of the stages, every declared test of each). Then the union of the areas is admitted and locked once and each changeset is applied atomically in landing order with its own rollback point and landings entry; under the lock every base is checked again against the live tree overlaid with the outputs of the stages before it, a base that moved while the gates ran leaves that stage (and the stages that need it) out, and when one apply fails the ones already applied are rolled back and nothing of the batch stays. With `--dry-run` or `--hold` the batch stops after the judging: nothing is admitted, locked or applied, and the result is `checked` or `held`. A batch has no `--await-release`: it does not check again what changed since the judging.
 * @see ../🧭️flow/🟦️.ts one landing */
export async function landBatchV1(root:string,request:LandBatchRequestV1,ports:LandFlowPortsV1={},limits:LandPolicyV1=readLandPolicyV1()):Promise<LandBatchResultV1>{
 const now=ports.now??Date.now,begin=now(),options=request.template.options,language=request.template.language,text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(language,key,values),notice=ports.notice??(()=>{}),lockRoot=resolve(root,limits.locks.root),cacheDirectory=ports.cacheDirectory??landCacheDirectoryV1(root,request.template.environment,limits);
 const lane=options.lane??request.template.environment.SEMIO_LAND_LANE??"agent",rows:LandResultV1[]=[],leftRows=new Map<number,LandBatchLeftV1>(),runs:LandBatchRunV1[]=[];
 let verdict:LandVerdictV1|undefined,waitStart:number|undefined,paths:LandCadencePathsV1={closure:[],fixed:[]};
 const info=():LandAdmissionInfoV1=>({bound:paths.closure.length+paths.fixed.length>0,open:verdict?.open??true,next:verdict===undefined?"":verdict.open?"now":verdict.next,waiting:(verdict?.waiting??[]).map(row=>({...row}))});
 const blank=(id:string,status:LandResultV1["status"],reason:string,changeset?:LandChangesetV1):LandResultV1=>({version:1,mode:"land",status,id,lane,seconds:0,areas:[...new Set(changeset?.entries.map(entry=>entry.area)??[])].sort(),admission:info(),entries:changeset?.entries.map(entry=>({...entry}))??[],gates:[],rollback:"",landings:false,reason});
 const done=(status:LandBatchResultV1["status"],landed:readonly string[]=[],extra:Partial<LandBatchResultV1>={}):LandBatchResultV1=>({version:1,status,results:rows,landed,left:[...leftRows.entries()].sort((a,b)=>a[0]-b[0]).map(row=>row[1]),runs,admission:info(),...extra});
 const sleep=ports.sleep??((milliseconds:number)=>new Promise<void>(finish=>setTimeout(finish,milliseconds))),guard=():void=>{if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");};
 if(!request.directories.length||options.awaitRelease)throw refuseLandV1("usage","usage");
 const leave=(index:number,id:string,reason:LandBatchLeftV1["reason"],detail:string|undefined,result:LandResultV1):void=>{leftRows.set(index,{id,reason,...detail===undefined?{}:{detail}});rows[index]=result;};
 const touched=new Map<string,Set<number>>(),candidates:Member[]=[],byIndex=new Map<number,Member>(),written=new Map<string,Uint8Array|null>(),ids:string[]=[],read:(LandChangesetV1|string)[]=[];
 for(const [index,directory] of request.directories.entries()){
  guard();
  try{
   const changeset=landChangesetV1(directory,limits);
   if(!changeset.entries.length&&!Object.keys(changeset.stage.requires??{}).length)throw refuseLandV1("refused","changeset.empty");
   read[index]=changeset;ids[index]=changeset.stage.id;
  }catch(error){
   if(!isRepoErrorV1(error))throw error;
   read[index]=said(error,language);ids[index]=basename(resolve(directory));
  }
 }
 const valid=read.filter((row):row is LandChangesetV1=>typeof row!=="string"),closed=valid.some(row=>row.stage.closure!==undefined||row.stage.lockGroup!==undefined||Object.keys(row.stage.requires??{}).length>0);
 const closureRefusal=():LandBatchResultV1=>{
  const detail=text("batch.detail.dependency",{needs:"closure"});
  for(const [index,row] of read.entries())if(!leftRows.has(index))leave(index,ids[index]??"stage","dependency",detail,blank(ids[index]??"stage","refused",detail,typeof row==="string"?undefined:row));
  return done("refused",[],{reason:detail});
 };
 if(closed){
  const lock=read.length===valid.length?landClosedLockV1(valid):undefined;
  if(!lock)return closureRefusal();
  const sourcesCurrent=await landClosureSourcesV1(root,lock.stage,limits,ports.signal);guard();
  if(!sourcesCurrent)return closureRefusal();
 }
 const mergedOf=new Map<number,readonly LandMergedV1[]>(),snapshots=new Map<string,LandSnapshotV1>();
 const chain=landChainOrderV1(ids,read.map(row=>typeof row==="string"?[]:row.stage.after??[])),rank=new Map(chain.order.map((index,position)=>[index,position])),cyclic=new Set(chain.cyclic);
 for(const index of [...chain.order,...chain.cyclic]){
  guard();
  const directory=request.directories[index]!,id=ids[index]!,loaded=read[index]!;
  if(typeof loaded==="string"){leave(index,id,"invalid",loaded,blank(id,"refused",loaded));continue;}
  const needs=loaded.stage.after??[],parents=candidates.filter(other=>needs.includes(other.changeset.stage.id)),ancestors=new Set<number>(parents.flatMap(other=>[other.index,...other.ancestors]));
  if(cyclic.has(index)){const detail=text("batch.detail.order",{needs:needs.filter(name=>ids.some((other,at)=>other===name&&cyclic.has(at))).join(", ")});leave(index,id,"order",detail,blank(id,"refused",detail,loaded));continue;}
  const lost=needs.find(name=>[...leftRows.entries()].some(([other,row])=>rank.has(other)&&rank.get(other)!<rank.get(index)!&&row.id===name));
  if(lost!==undefined){const detail=text("batch.detail.dependency",{needs:lost});leave(index,id,"dependency",detail,blank(id,"refused",detail,loaded));continue;}
  const receiptMismatch=landReceiptMismatchV1(loaded,parents.map(parent=>parent.changeset));
  if(receiptMismatch!==undefined){const detail=text("batch.detail.dependency",{needs:receiptMismatch[0]});leave(index,id,"dependency",detail,blank(id,"refused",detail,loaded));continue;}
  if(loaded.entries.some(entry=>[...touched.get(entry.path)??[]].some(other=>!ancestors.has(other)))){leave(index,id,"overlap",undefined,blank(id,"refused",text("batch.left.overlap"),loaded));continue;}
  const held=new Map<string,Uint8Array|null>();
  for(const entry of loaded.entries)if(touched.has(entry.path))held.set(entry.path,written.get(entry.path) as Uint8Array|null);
  const settled=landSettleBasesV1(root,directory,loaded,options.rebase,ports.merge??landMergeGitV1,notice,language,held,{asked:options.resolveAddedLines,keep:join(cacheDirectory,"conflicts"),records:cacheDirectory,limits}),changeset=settled.changeset;
  mergedOf.set(index,settled.merged);
  if(settled.problems.length){const detail=landProblemLinesV1(settled.problems,language).join("\n"),conflicts=settled.problems.flatMap(problem=>problem.texts?[{path:problem.path,...problem.texts}]:[]);leave(index,id,"stale",detail,{...blank(id,"refused",detail,changeset),...conflicts.length?{conflicts}:{}});continue;}
  const taken=await (ports.takenBack??landTakenBackGateV1)({root,changeset,stages:dirname(resolve(directory)),cacheDirectory,now:now(),language,notice,limits});
  if(taken.length){const detail=taken.join("\n");leave(index,id,"stale",detail,blank(id,"refused",detail,changeset));continue;}
  if(candidates.length>=limits.cadence.batch.maximumChangesets){leave(index,id,"limit",undefined,blank(id,"refused",text("batch.left.limit"),changeset));continue;}
  for(const entry of changeset.entries){written.set(entry.path,changeset.bytes.get(entry.path)??null);touched.set(entry.path,new Set([...touched.get(entry.path)??[],index]));}
  const row={index,changeset,after:needs,ancestors};candidates.push(row);byIndex.set(index,row);
 }
 if(closed&&candidates.length!==read.length)return closureRefusal();
 const judgeAdmission=async():Promise<LandVerdictV1>=>{const at=now();verdict=landAdmitV1({paths,nowMs:at,beginMs:begin,waitedMs:waitStart===undefined?0:at-waitStart,offsetMinutes:-new Date(at).getTimezoneOffset(),running:paths.closure.length?await (ports.running??(()=>landRunningReadsV1(root)))():[]},limits);return verdict;};
 paths=landCadencePathsV1(candidates.flatMap(row=>row.changeset.entries.map(entry=>entry.path)),limits);
 if(!(options.outage||options.dryRun||options.hold)&&paths.closure.length&&(await judgeAdmission()).reason==="busy")waitStart=now();
 verdict=undefined;
 const stages=candidates.map((row,position)=>({key:String(row.index),after:row.after.flatMap(name=>candidates.slice(0,position).filter(other=>other.changeset.stage.id===name).map(other=>String(other.index)))}));
 const repeated=ports.repeated??new Set<string>(),judged=new Map<string,LandResultV1>(),total=limits.cadence.batch.maximumRuns;
 const judge=async(keys:readonly string[]):Promise<LandPlanVerdictV1>=>{
  const members=keys.map(key=>byIndex.get(Number(key))!),id=members.map(row=>row.changeset.stage.id).join("+");
  notice(text("batch.run",{count:members.length,run:runs.length+1,maximum:total,ids:id.length>120?id.slice(0,117)+"...":id}));
  const result=await landRunV1(root,{...request.template,options:{...options,rebase:false},mode:"check",changeset:landChainUnionV1(members.map(row=>row.changeset),id)},{...ports,failFast:true,repeated,stages:members.length,snapshot:found=>{snapshots.set(keys.join("\n"),found);}},limits);
  guard();
  judged.set(keys.join("\n"),result);
  const passed=result.status==="checked"&&!result.deferred?.length;
  runs.push({ids:members.map(row=>row.changeset.stage.id),passed});
  if(passed)return {passed:true};
  if(result.status==="checked")return {passed:false,reason:"bound-tests"};
  const blame=landBlameV1(members.map(row=>({key:String(row.index),paths:row.changeset.entries.map(entry=>entry.path)})),result.gates.filter(gate=>gate.status==="failed").flatMap(gate=>gate.blame??[]));
  return {passed:false,reason:"red",...Object.keys(blame).length?{blame}:{}};
 };
 const plan=stages.length?await landBatchPlanV1(stages,judge,total,guard):{kept:[] as string[],left:[],runs:0};
 const resultOf=(keys:readonly string[]):LandResultV1=>judged.get(keys.join("\n"))!;
 for(const row of plan.left){
  const index=Number(row.key),member=byIndex.get(index)!,id=member.changeset.stage.id;
  if(row.reason==="dependency"){const detail=text("batch.detail.dependency",{needs:ids[Number(row.needs)]!});leave(index,id,"dependency",detail,blank(id,"refused",detail,member.changeset));continue;}
  if(row.reason==="budget"){const detail=text("batch.detail.budget",{maximum:total});leave(index,id,"budget",detail,blank(id,"refused",detail,member.changeset));continue;}
  const run=resultOf(row.run!),detail=row.files!==undefined?text("batch.detail.named",{count:row.run!.length,gates:run.gates.filter(gate=>gate.status==="failed").map(gate=>gate.id).join(", ")||"-",files:row.files.join(", ")}):row.reason==="red"?text("batch.detail.red",{count:row.run!.length,gates:run.gates.filter(gate=>gate.status==="failed"||gate.status==="unverified").map(gate=>gate.id).join(", ")||"-"}):text("batch.detail.bound-tests",{files:(run.deferred??[]).join(", ")});
  leave(index,id,row.reason,detail,{...run,id,entries:member.changeset.entries.map(entry=>({...entry})),areas:[...new Set(member.changeset.entries.map(entry=>entry.area))].sort()});
 }
 if(closed&&plan.kept.length!==read.length)return closureRefusal();
 const final=plan.kept.length?resultOf(plan.kept):undefined;
 const accepted=plan.kept.map(key=>byIndex.get(Number(key))!);
 for(const member of accepted)rows[member.index]={...final!,id:member.changeset.stage.id,entries:member.changeset.entries.map(entry=>({...entry})),areas:[...new Set(member.changeset.entries.map(entry=>entry.area))].sort()};
 if(!accepted.length)return done("refused",[],{reason:text("batch.empty")});
 paths=landCadencePathsV1(accepted.flatMap(row=>row.changeset.entries.map(entry=>entry.path)),limits);
 const id=accepted.map(row=>row.changeset.stage.id).join("+");
 if(options.dryRun||options.hold){
  const status=options.dryRun?"checked" as const:"held" as const;
  for(const member of accepted)rows[member.index]={...rows[member.index]!,mode:"land",status};
  if(status==="held")notice(text("hold.done",{count:accepted.reduce((sum,row)=>sum+row.changeset.entries.length,0)}));
  return done(status);
 }
 if(!options.outage&&paths.closure.length+paths.fixed.length>0){
  const admitted=await landAwaitAdmissionV1({judge:judgeAdmission,now,sleep,signal:ports.signal,noWait:options.noWait,guard,begin:()=>{waitStart??=now();},report:row=>notice(text("progress.admission-waiting",{what:landWaitingTextV1(row,language),seconds:Math.max(1,Math.round((row.nextMs!-now())/1000))}))});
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
 let drifted:LandResultV1["drifted"];
 let failure:string|undefined;
 const mark=await landPublishMarkV1(root);
 try{
  const gone=new Set<string>(),after=new Map<string,string|null>(),ready=accepted.filter(row=>{
   const needs=row.after.find(name=>gone.has(name)),late=needs===undefined?landBaseProblemsV1(root,row.changeset,landChainHeldV1(row.changeset,after),true):[];
   if(late.length||needs!==undefined){
    const id=row.changeset.stage.id,detail=late.length?landProblemLinesV1(late,language).join("\n"):text("batch.detail.dependency",{needs:needs!});
    gone.add(id);leave(row.index,id,late.length?"stale":"dependency",detail,blank(id,"refused",detail,row.changeset));
    return false;
   }
   for(const entry of row.changeset.entries)after.set(entry.path,entry.after);
   return true;
  });
  if(closed){
   const lock=ready.length===accepted.length?landClosedLockV1(ready.map(row=>row.changeset)):undefined;
   if(!lock)return closureRefusal();
   notice(text("progress.bases",{count:Object.keys(lock.stage.sourcePins??{}).length}));
   const sourcesCurrent=await landClosureSourcesV1(root,lock.stage,limits,ports.signal);guard();
   if(!sourcesCurrent)return closureRefusal();
  }
  guard();
  const seen=snapshots.get(plan.kept.join("\n"));
  if(seen!==undefined&&ready.length){await landSettleSnapshotV1(seen);drifted=landLateChangesV1(root,seen,landChainUnionV1(ready.map(row=>row.changeset),id),limits);}
  if(closed&&drifted!==undefined)return closureRefusal();
  for(const row of ready){
   const rollback=landRecordRollbackV1(root,row.changeset,cacheDirectory,now());
   notice(text("progress.apply",{count:row.changeset.entries.length}));
   try{
    const moved=landBaseProblemsV1(root,row.changeset,new Map(),true);
    if(moved.length)throw refuseLandV1("failed","apply.verify-failed",{path:moved.map(problem=>problem.path).join(", ")});
    landGroupedApplyV1(root,row.changeset,{lockRoot,...ports.apply},lane+" land batch",language,notice,limits);
    applied.push({index:row.index,rollback,changeset:row.changeset});
    const unconfirmed=landVerifyAppliedV1(root,row.changeset,{before:landRollbackBeforeV1(cacheDirectory,rollback),...ports.verify},limits);
    if(unconfirmed.length)throw landVerifyRefusalV1(unconfirmed);
   }catch(error){failure=said(error,language);break;}
  }
 }finally{locks.release();}
 if(failure!==undefined){
  const stuck:string[]=[];
  for(const row of [...applied].reverse())try{
   await landRunV1(root,{...request.template,options:{...options,outage:true},mode:"rollback",id:row.rollback},ports,limits);
   rows[row.index]={...rows[row.index]!,status:"rolled-back",rollback:row.rollback,landings:false,reason:failure};
  }catch(error){
   const why=said(error,language);
   stuck.push(row.rollback+": "+why);
   rows[row.index]={...rows[row.index]!,status:"landed",rollback:row.rollback,landings:false,reason:why};
  }
  return done("failed",[],{reason:[text("batch.rolled-back",{count:applied.length-stuck.length,details:failure}),...stuck].join("\n")});
 }
 const wave=options.wave??request.template.environment.SEMIO_LAND_WAVE??limits.landings.defaultWave;
 for(const row of applied){
  const judged=landJudgedV1(mergedOf.get(row.index)??[],snapshots.get(plan.kept.join("\n"))),remarks=landRemarksV1(judged,drifted);
  landAppendLandingV1(root,wave,row.changeset,{rollback:row.rollback,areas:locks.areas,gates:["batch"],heldMilliseconds:locks.heldMilliseconds(),atMs:now(),...remarks===undefined?{}:{note:remarks}},limits);
  rows[row.index]={...rows[row.index]!,status:"landed",mode:"land",rollback:row.rollback,landings:true,areas:[...locks.areas],...judged.length?{merged:judged}:{},...drifted?{drifted}:{}};
 }
 const unpublished=new Set(await landConfirmPublishedV1(root,applied.flatMap(row=>row.changeset.entries),mark,ports.signal,notice,language,limits));
 for(const row of applied){
  const left=row.changeset.entries.map(entry=>entry.path).filter(path=>unpublished.has(path));
  if(left.length)rows[row.index]={...rows[row.index]!,unpublished:left};
 }
 return done(applied.length?"landed":"refused",applied.map(row=>rows[row.index]!.id),applied.length?{}:{reason:text("batch.empty")});
}

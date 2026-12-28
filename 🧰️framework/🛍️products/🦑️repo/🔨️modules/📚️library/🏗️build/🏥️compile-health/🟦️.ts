import {createHash} from "node:crypto";
import {readBoundedRecordSetV1} from "../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts";
import {closeSync,existsSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,renameSync,statSync,writeFileSync} from "node:fs";
import {dirname,join,posix} from "node:path";
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {brokenOwnerV1,type BrokenPeerV1} from "../💥️broken/🛰️shard/🟦️.ts";
import {readRustPolicyV1,rustArgumentsV1,type RustGraphV1,type RustPolicyV1} from "../🦀️rust-change/🟦️.ts";
import {rustWasmCoversV1} from "../🦀️rust-change/🌗️families/🟦️.ts";
import {healthTextV1} from "./📖️texts/🟦️.ts";
import {healthFaultRetryableV1,healthRefusedV1} from "./🚧️failures/🟦️.ts";
import type {HealthUnfitV1} from "./💪️fitness/🟦️.ts";

/** 📐️ The closed policy of the compile health record: where it is published, how rounds are scheduled and when a round yields, and the limits of records and landing windows.
 * @see ./🧬️schema/🔣️.json */
export type HealthPolicyV1=Readonly<typeof policy>;
/** 🧾️ The first compile error of a crate. */
export type HealthErrorV1=Readonly<{code?:string;message:string;file?:string;line?:number;target?:string}>;
/** 🏷️ A tree revision: the newest landing (its id and time) and how many landings are known. */
export type HealthRevisionV1=Readonly<{id:string;atMs:number;landings:number}>;
/** 🛬️ One landing as the landing records tell it: the rollback point id, lane, title, time and the changed paths; `exact` when the paths are complete (rollback point), else the last three path segments of landings.md. */
export type HealthLandingV1=Readonly<{id:string;lane:string;title:string;atMs:number;paths:readonly string[];exact:boolean}>;
/** 🎯️ A landing that probably changed a broken crate. */
export type HealthCandidateV1=Readonly<{id:string;lane:string;title:string;atMs:number;exact:boolean}>;
/** 🔎️ Where the break was narrowed to: the landings between the last time the job was checked and this revision that touch the crate or a dependency, nearest first. */
export type HealthBlameV1=Readonly<{fromMs:number;toMs:number;windowExact:boolean;candidates:readonly HealthCandidateV1[]}>;
/** 🚦️ A crate check that does not compile (`broken`) or that cargo skipped because a dependency does not (`blocked`), since which revision, with the first error and the probable cause. */
export type HealthRowV1=Readonly<{crate:string;family:string;workspace:string;status:"broken"|"blocked";firstError?:HealthErrorV1;sinceMs:number;sinceRevision:string;blame?:HealthBlameV1}>;
/** 🧱️ One compile job: a family pass over at most `groupCrates` crates of one Cargo workspace. */
export type HealthJobV1=Readonly<{id:string;family:string;workspace:string;crates:readonly string[]}>;
/** 📋️ How one job ended on one machine. */
export type HealthJobRowV1=Readonly<{id:string;family:string;state:"done"|"yielded"|"failed"|"blocked";crates:number;seconds:number;code:number;atMs:number;failures?:number;digest?:string;untilMs?:number;fault?:string}>;
/** 🗂️ What one machine publishes: the revision of its round, the jobs it ran, when each job was last covered, the counts and the broken rows. */
export type HealthRecordV1=Readonly<{version:1;origin:string;atMs:number;revision:HealthRevisionV1;digest?:string;startedAtMs:number;planned:number;jobs:readonly HealthJobRowV1[];covered:Readonly<Record<string,number>>;counts:Readonly<{ok:number;broken:number;blocked:number}>;rows:readonly HealthRowV1[];unfit?:HealthUnfitV1}>;
/** 🤷️ A job every fit machine was refused: how many refused it and the newest reason. */
export type HealthNotJudgedV1=Readonly<{id:string;family:string;machines:number;reason:string}>;
/** 🌍️ The compile health of the whole fleet as `repo fleet status --section health` shows it. */
export type HealthSectionV1=Readonly<{atMs:number;revision:HealthRevisionV1;origins:readonly Readonly<{origin:string;ageSeconds:number;revision:string;jobs:number;unfit?:HealthUnfitV1}>[];jobs:Readonly<{planned:number;done:number;yielded:number;failed:number}>;counts:Readonly<{ok:number;broken:number;blocked:number}>;complete:boolean;notJudged:readonly HealthNotJudgedV1[];rows:readonly HealthRowV1[]}>;
/** 🧮️ What a finished job said per crate. */
export type HealthOutcomeV1=Readonly<{job:HealthJobV1;state:"done"|"yielded"|"failed";seconds:number;code:number;errors:ReadonlyMap<string,HealthErrorV1>;built:ReadonlySet<string>;fault?:string}>;

const rules=policy as HealthPolicyV1,rust=readRustPolicyV1();
const compare=(a:string,b:string):number=>a<b?-1:a>b?1:0;
const order=(status:string):number=>status==="broken"?0:1;
const key=(row:Readonly<{crate:string;family:string}>):string=>row.family+"\0"+row.crate;

/** 🛡️ Reads the policy under the closed shape of its schema. */
export function readHealthPolicyV1(value:unknown=policy):HealthPolicyV1{
 if(typeof value!=="object"||value===null||(value as {version?:number}).version!==1)throw Error("compile-health-policy-invalid");
 return value as HealthPolicyV1;
}

/** ✅️ Checks a document (`Record`, `Section`, `Row`) against the closed schema; the empty list means valid. */
export function validateHealthDocumentV1(definition:"Record"|"Section"|"Row",value:unknown):readonly string[]{
 return validateJsonSchemaSubset({$ref:"#/definitions/"+definition},value,schema as never).map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error)));
}

const stamp=/-(\d{4})(\d{2})(\d{2})T(\d{2})(\d{2})(\d{2})-[0-9a-f]{6}$/u;

/** 🛬️ Reads the landing entries of `landings.md` (heading `## <wave> <lane>: <title>`, then the files, gates and the rollback point of the entry): the time comes from the rollback point id (UTC), the paths are the printed suffixes without their `+`, `~` or `-` mark. Entries without a rollback point cannot be dated and are skipped. */
export function healthLandingsFromMarkdownV1(text:string):readonly HealthLandingV1[]{
 const rows:HealthLandingV1[]=[];
 for(const block of text.split("\n## ").slice(1)){
  const heading=/^(.*?): (.*)\n/u.exec(block),files=/Files \([^)]*\): (.*?)\. Gates:/u.exec(block),point=/Rollback point `([^`]+)`/u.exec(block);
  if(heading===null||point===null)continue;
  const when=stamp.exec(point[1]!);
  if(when===null)continue;
  rows.push({id:point[1]!,lane:heading[1]!.trim().split(/\s+/u).pop()??"",title:heading[2]!.trim(),atMs:Date.UTC(Number(when[1]),Number(when[2])-1,Number(when[3]),Number(when[4]),Number(when[5]),Number(when[6])),paths:files===null?[]:files[1]!.split(", ").map(path=>path.replace(/^[+~-]/u,"")).filter(path=>path!==""),exact:false});
 }
 return rows;
}

const tail=(file:string,bytes:number):string=>{
 const handle=openSync(file,"r");
 try{const size=statSync(file).size,length=Math.min(size,bytes),buffer=Buffer.alloc(length);readSync(handle,buffer,0,length,size-length);return (size>length?"\n":"")+buffer.toString("utf8");}finally{closeSync(handle);}
};

/** 🛬️ The landings of a checkout: the tail of `landings.md` (shared by every machine, paths cut to three segments) and, where this machine landed, the rollback points of its land cache (complete paths, preferred for the same id); sorted by time, the newest `maximumLandings`. A missing or unreadable source gives no landings, never an error. */
export function healthLandingsReadV1(source:Readonly<{landings:string;rollbacks?:string}>,limits:HealthPolicyV1=rules):readonly HealthLandingV1[]{
 const byId=new Map<string,HealthLandingV1>();
 try{for(const row of healthLandingsFromMarkdownV1(tail(source.landings,limits.limits.landingsTailBytes)))byId.set(row.id,row);}catch{}
 if(source.rollbacks!==undefined&&existsSync(source.rollbacks))for(const name of readdirSync(source.rollbacks))try{
  const point=JSON.parse(readFileSync(join(source.rollbacks,name,"rollback.json"),"utf8")) as {id:string;lane:string;title:string;atMs:number;entries:readonly {path:string}[]};
  byId.set(point.id,{id:point.id,lane:point.lane,title:point.title,atMs:point.atMs,paths:point.entries.map(entry=>entry.path),exact:true});
 }catch{}
 return [...byId.values()].sort((a,b)=>a.atMs-b.atMs||compare(a.id,b.id)).slice(-limits.limits.maximumLandings);
}

/** 🏷️ The revision of a tree: the newest landing, or, when a clock is given and no landing is younger than the current `revisionHours` window of the shared UTC day, that window (`tree-<UTC window start>`), so every machine agrees without coordination and the board re-verifies the live tree at least that often even when nobody lands; a tree without landings and without a clock is revision `none`. */
export const healthRevisionV1=(landings:readonly HealthLandingV1[],nowMs?:number,limits:HealthPolicyV1=rules):HealthRevisionV1=>{
 const newest=landings[landings.length-1],span=limits.schedule.revisionHours*3_600_000,window=nowMs===undefined?undefined:Math.floor(nowMs/span)*span;
 if(window!==undefined&&(newest===undefined||newest.atMs<window))return {id:"tree-"+new Date(window).toISOString().replace(/[-:]/gu,"").slice(0,13),atMs:window,landings:landings.length};
 return newest===undefined?{id:"none",atMs:0,landings:0}:{id:newest.id,atMs:newest.atMs,landings:landings.length};
};

/** 🧱️ The jobs that compile everything: per family pass (`tests`: every crate with its tests for the host; `wasm`: every crate that ships as wasm or has wasm-gated code, for the wasm target) and Cargo workspace, the crates by directory in groups of at most `groupCrates`; a job is named by family, workspace and a digest of its crates. */
export function healthPlanV1(graph:RustGraphV1,source:(crate:string)=>string,limits:HealthPolicyV1=rules,gate:RustPolicyV1=rust):readonly HealthJobV1[]{
 const jobs:HealthJobV1[]=[];
 for(const family of Object.keys(gate.families.passes).sort()){
  const byWorkspace=new Map<string,string[]>();
  for(const crate of [...graph.directories.keys()].sort((a,b)=>compare(graph.directories.get(a)!,graph.directories.get(b)!))){
   const workspace=graph.workspaces.get(crate)??gate.rootManifest;
   if(family==="wasm"&&!rustWasmCoversV1(workspace,()=>source(crate),gate))continue;
   byWorkspace.set(workspace,[...byWorkspace.get(workspace)??[],crate]);
  }
  for(const [workspace,members] of [...byWorkspace].sort((a,b)=>compare(a[0],b[0])))for(let at=0;at<members.length;at+=gate.gate.groupCrates){
   const crates=members.slice(at,at+gate.gate.groupCrates);
   jobs.push({id:family+":"+workspace+":"+createHash("sha256").update(crates.join("\0")).digest("hex").slice(0,8),family,workspace,crates});
  }
 }
 return jobs.slice(0,limits.limits.maximumJobs);
}

/** 🧮️ The command line of a job after the `repo` binary: the gate prefix, the check of its family, the workspace manifest and the crates. */
export const healthArgumentsV1=(job:HealthJobV1,jobs:number,gate:RustPolicyV1=rust):readonly string[]=>rustArgumentsV1({id:0,crates:job.crates,jobs,workspace:job.workspace,family:job.family},"check",gate);

/** ✂️ Splits the jobs a round still has to run: a job some machine finished for this revision is done; the others belong to the idle machine that wins the weighted draw for the job name (every machine computes the same answer), to this machine when no peers are known, and to anyone once the round is older than the takeover time (so a busy fleet still finishes); a machine that was refused a job is no owner of it. */
export function healthShareV1(plan:readonly HealthJobV1[],done:ReadonlySet<string>,self:string,peers:readonly BrokenPeerV1[],round:Readonly<{startedAtMs:number;nowMs:number}>,limits:HealthPolicyV1=rules,refusers:ReadonlyMap<string,ReadonlySet<string>>=new Map()):Readonly<{mine:readonly HealthJobV1[];left:readonly HealthJobV1[]}>{
 const idle=peers.filter(peer=>peer.idle).map(peer=>peer.origin),late=round.nowMs-round.startedAtMs>=limits.schedule.takeoverSeconds*1000,mine:HealthJobV1[]=[],left:HealthJobV1[]=[];
 for(const job of plan){
  if(done.has(job.id))continue;
  const without=refusers.get(job.id),able=without===undefined?idle:idle.filter(origin=>!without.has(origin));
  if(peers.length===0||late||without!==undefined&&able.length===0||brokenOwnerV1(job.id,able)===self)mine.push(job);else left.push(job);
 }
 return {mine,left};
}

const rustInput=(path:string,limits:HealthPolicyV1):boolean=>limits.rustInputs.some(name=>path.endsWith(name));

/** 🔎️ The landings that probably broke a crate: the landings in the window (after `fromMs`, up to `toMs`) that changed a Rust input of the crate or of a crate it depends on, directly or not. The nearest dependency comes first, then the longer path match, then the newer landing; a `Cargo.lock` matches every crate at a large distance. A complete path (rollback point) must lie below the crate directory, a printed suffix matches by its leading directories (the most that agree with the end of the crate directory). */
export function healthBlameV1(input:Readonly<{crate:string;graph:RustGraphV1;landings:readonly HealthLandingV1[];fromMs:number;toMs:number;windowExact:boolean}>,limits:HealthPolicyV1=rules):HealthBlameV1{
 const distance=new Map<string,number>([[input.crate,0]]);
 for(let frontier=[input.crate],depth=1;frontier.length;depth++){
  const next:string[]=[];
  for(const crate of frontier)for(const need of input.graph.dependencies.get(crate)??[])if(!distance.has(need)){distance.set(need,depth);next.push(need);}
  frontier=next;
 }
 const directories=[...distance].map(([crate,steps])=>({dir:input.graph.directories.get(crate)??crate,steps}));
 const ranked:{landing:HealthLandingV1;steps:number;match:number}[]=[];
 for(const landing of input.landings){
  if(landing.atMs<=input.fromMs||landing.atMs>input.toMs)continue;
  let best:{steps:number;match:number}|undefined;
  for(const path of landing.paths){
   if(!rustInput(path,limits))continue;
   if(posix.basename(path)==="Cargo.lock"){if(best===undefined||limits.limits.unmatchedDistance<best.steps)best={steps:limits.limits.unmatchedDistance,match:0};continue;}
   for(const {dir,steps} of directories){
    let match=0;
    if(landing.exact)match=path.startsWith(dir+"/")?1000:0;
    else{const parts=posix.dirname(path).split("/").filter(part=>part!=="");for(let count=parts.length;count>=1&&match===0;count--){const prefix=parts.slice(0,count).join("/");if(dir===prefix||dir.endsWith("/"+prefix))match=count;}}
    if(match>0&&(best===undefined||steps<best.steps||steps===best.steps&&match>best.match))best={steps,match};
   }
  }
  if(best!==undefined)ranked.push({landing,...best});
 }
 ranked.sort((a,b)=>a.steps-b.steps||b.match-a.match||b.landing.atMs-a.landing.atMs||compare(a.landing.id,b.landing.id));
 return {fromMs:input.fromMs,toMs:input.toMs,windowExact:input.windowExact,candidates:ranked.slice(0,limits.limits.candidates).map(row=>({id:row.landing.id,lane:row.landing.lane,title:row.landing.title,atMs:row.landing.atMs,exact:row.landing.exact}))};
}

/** 🧩️ Merges what finished jobs said into the rows of a record. A crate with an error is `broken`, one that produced an artifact is ok (no row), one cargo skipped is `blocked`; a job that failed without naming a crate is a broken row of `(cargo)`, unless the fault is a refusal that is tried again (admission, stale installed repo): then each crate of the job is `blocked` with the refusal, never broken. A crate that was already broken (or blocked the same way) in `before` keeps its `since` and its blame; a new break gets its blame from the landings after the last time its job was covered (the whole history when it never was). A yielded job, and a run refused by the state of its machine that named no compiler error, change nothing and stay uncovered. */
export function healthMergeV1(input:Readonly<{before:readonly HealthRowV1[];covered:Readonly<Record<string,number>>;revision:HealthRevisionV1;outcomes:readonly HealthOutcomeV1[];landings:readonly HealthLandingV1[];graph:RustGraphV1}>,limits:HealthPolicyV1=rules):Readonly<{rows:readonly HealthRowV1[];covered:Readonly<Record<string,number>>}>{
 const before=new Map(input.before.map(row=>[key(row),row] as const)),covered={...input.covered},rows:HealthRowV1[]=[];
 for(const outcome of input.outcomes){
  if(outcome.state==="yielded"||outcome.errors.size===0&&outcome.code!==0&&healthRefusedV1(outcome.code,outcome.fault??"",limits.failures))continue;
  const faulted=outcome.state==="failed"&&outcome.errors.size===0,refused=faulted&&healthFaultRetryableV1(outcome.fault??"",limits.failures),crates=faulted&&!refused?["(cargo)"]:outcome.job.crates,previous=covered[outcome.job.id];
  for(const crate of crates){
   const error=faulted?{message:(outcome.fault??"job failed").slice(0,limits.limits.messageCharacters)}:outcome.errors.get(crate),status=refused?"blocked":error!==undefined?"broken":outcome.built.has(crate)?"ok":"blocked";
   if(status==="ok")continue;
   const old=before.get(key({crate,family:outcome.job.family}));
   const same=old!==undefined&&old.status===status,row:HealthRowV1={crate,family:outcome.job.family,workspace:outcome.job.workspace,status,...error===undefined?{}:{firstError:{...error,message:error.message.slice(0,limits.limits.messageCharacters)}},sinceMs:same?old.sinceMs:input.revision.atMs,sinceRevision:same?old.sinceRevision:input.revision.id};
   const blame=same&&old.blame!==undefined?old.blame:crate==="(cargo)"?undefined:healthBlameV1({crate,graph:input.graph,landings:input.landings,fromMs:previous??0,toMs:input.revision.atMs,windowExact:previous!==undefined},limits);
   rows.push(blame===undefined?row:{...row,blame});
  }
  if(outcome.state==="done")covered[outcome.job.id]=input.revision.atMs;
 }
 return {rows:rows.sort((a,b)=>order(a.status)-order(b.status)||compare(a.crate,b.crate)||compare(a.family,b.family)),covered};
}

/** 🔢️ The counts of a record: the crate checks of the jobs that finished, minus the broken and blocked ones, and the broken and blocked rows (a job that failed without naming a crate counts as one broken `(cargo)` row and no checked crate). */
export function healthCountsV1(jobs:readonly HealthJobRowV1[],rows:readonly HealthRowV1[]):Readonly<{ok:number;broken:number;blocked:number}>{
 const broken=rows.filter(row=>row.status==="broken").length,blocked=rows.filter(row=>row.status==="blocked").length,named=rows.filter(row=>row.crate!=="(cargo)").length;
 return {ok:Math.max(0,jobs.filter(job=>job.state==="done").reduce((sum,job)=>sum+job.crates,0)-named),broken,blocked};
}

/** ⚖️ A record as its verdicts count: a job row that calls a machine refusal `failed` or `blocked` is read as `yielded`, and the rows that refusal made are gone; a record without one is returned as it is. */
export function healthRecordJudgedV1(record:HealthRecordV1,limits:HealthPolicyV1=rules):HealthRecordV1{
 const refused=(job:HealthJobRowV1):boolean=>(job.state==="failed"||job.state==="blocked")&&healthRefusedV1(job.code,job.fault??"",limits.failures),wrong=record.jobs.filter(refused);
 if(wrong.length===0)return record;
 const jobs=record.jobs.map(job=>refused(job)?{...job,state:"yielded" as const,failures:1}:job);
 const rows=record.rows.filter(row=>!wrong.some(job=>job.fault!==undefined&&job.fault!==""&&job.id.startsWith(row.family+":"+row.workspace+":")&&row.firstError?.message.startsWith(job.fault)));
 return {...record,jobs,rows,counts:healthCountsV1(jobs,rows)};
}

/** 🔀️ Merges the records of all machines into the section of the fleet status: the newest revision any machine checked decides, the rows and counts of the records of that revision are united (the freshest record wins a crate), a job is done when any of them finished it; records of older revisions stay listed as behind, and a job that every fit machine of the revision was refused is not judged. Nothing without records. */
export function healthSectionV1(published:readonly HealthRecordV1[],nowMs:number):HealthSectionV1|undefined{
 if(published.length===0)return undefined;
 const records=published.map(record=>healthRecordJudgedV1(record));
 const newest=[...records].sort((a,b)=>b.revision.atMs-a.revision.atMs||compare(b.revision.id,a.revision.id))[0]!.revision,current=records.filter(record=>record.revision.id===newest.id).sort((a,b)=>b.atMs-a.atMs);
 const rows=new Map<string,HealthRowV1>(),done=new Set<string>(),yielded=new Set<string>(),failed=new Set<string>(),counts={ok:0,broken:0,blocked:0};
 for(const record of current)for(const row of record.rows)if(!rows.has(key(row)))rows.set(key(row),row);
 for(const record of [...current].reverse())for(const job of record.jobs)(job.state==="done"?done:job.state==="yielded"?yielded:failed).add(job.id);
 for(const id of done){yielded.delete(id);failed.delete(id);}
 for(const record of current){counts.ok+=record.counts.ok;counts.broken+=record.counts.broken;counts.blocked+=record.counts.blocked;}
 const planned=Math.max(...current.map(record=>record.planned)),fit=current.filter(record=>record.unfit===undefined),refusals=new Map<string,{family:string;machines:number;reason:string}>();
 for(const record of fit)for(const job of record.jobs)if(job.state==="yielded"&&job.fault!==undefined&&!done.has(job.id)){const known=refusals.get(job.id);refusals.set(job.id,{family:job.family,machines:(known?.machines??0)+1,reason:known?.reason??job.fault});}
 const notJudged=[...refusals].filter(([,row])=>row.machines===fit.length).map(([id,row])=>({id,...row})).sort((a,b)=>compare(a.id,b.id));
 return {atMs:nowMs,revision:newest,origins:records.map(record=>({origin:record.origin,ageSeconds:Math.max(0,Math.round((nowMs-record.atMs)/1000)),revision:record.revision.id,jobs:record.jobs.filter(job=>job.state==="done").length,...record.unfit===undefined?{}:{unfit:record.unfit}})).sort((a,b)=>compare(a.origin,b.origin)),jobs:{planned,done:done.size,yielded:yielded.size,failed:failed.size},counts,complete:fit.length>0&&done.size>=planned,notJudged,rows:[...rows.values()].sort((a,b)=>order(a.status)-order(b.status)||compare(a.crate,b.crate)||compare(a.family,b.family))};
}

/** 📥️ Reads the records of every origin from the fleet store (`<store>/v1/origins/<origin>/compile-health.json`); an unreadable, oversized or invalid record is skipped, never an error. */
export async function healthReadRecordsV1(store:string,limits:HealthPolicyV1=rules,signal?:AbortSignal,publish?:(records:readonly HealthRecordV1[])=>void):Promise<readonly HealthRecordV1[]>{
 return readBoundedRecordSetV1(join(store,...limits.store.directory),limits.store.recordFile,limits.limits.maximumRecordBytes,
  value=>validateHealthDocumentV1("Record",value).length===0?value as HealthRecordV1:undefined,{signal,physical:false,publish});
}

/** 💾️ Publishes the record of this machine atomically (hidden temporary file, then rename) so a reader never sees a half record. */
export function healthWriteRecordV1(store:string,record:HealthRecordV1,limits:HealthPolicyV1=rules):string{
 const problems=validateHealthDocumentV1("Record",record);
 if(problems.length)throw Error("compile-health-record-invalid:"+problems[0]);
 const file=join(store,...limits.store.directory,record.origin,limits.store.recordFile),temporary=`${file}.${process.pid}.tmp`;
 mkdirSync(dirname(file),{recursive:true});
 writeFileSync(temporary,JSON.stringify(record));
 renameSync(temporary,file);
 return file;
}

const age=(seconds:number):string=>seconds<90?`${seconds} s`:seconds<5400?`${Math.round(seconds/60)} min`:`${Math.round(seconds/3600)} h`;

/** 🖨️ Renders the section as text lines in the chosen language: the head with counts, jobs and revision, one line per machine that is behind, then every broken or blocked crate check with its first error, since when, and the landings that probably changed it. */
export function healthFormatV1(section:HealthSectionV1|undefined,language:"en"|"de",limit:number=40):readonly string[]{
 if(section===undefined)return [healthTextV1(language,"section.none")];
 const text=(key:Parameters<typeof healthTextV1>[1],values:Record<string,string|number>={})=>healthTextV1(language,key,values);
 const lines=[text("section.head",{revision:section.revision.id,age:age(Math.max(0,Math.round((section.atMs-section.revision.atMs)/1000))),broken:section.counts.broken,blocked:section.counts.blocked,ok:section.counts.ok,crates:section.counts.ok+section.counts.broken+section.counts.blocked,done:section.jobs.done,planned:section.jobs.planned,origins:section.origins.length,partial:section.complete?"":text("section.partial")})];
 if(section.jobs.failed>0)lines.push(text("section.failed",{failed:section.jobs.failed,planned:section.jobs.planned,done:section.jobs.done}));
 for(const origin of section.origins)if(origin.revision!==section.revision.id)lines.push(text("section.behind",{origin:origin.origin,revision:origin.revision,age:age(origin.ageSeconds)}));
 for(const origin of section.origins)if(origin.unfit!==undefined)lines.push(text("section.unfit",{origin:origin.origin,reason:origin.unfit[language]}));
 if(section.notJudged.length>0)lines.push(text("section.notJudged",{jobs:section.notJudged.length}));
 for(const job of section.notJudged.slice(0,limit))lines.push(text("section.notJudged.row",{id:job.id,machines:job.machines,reason:job.reason}));
 for(const row of section.rows.slice(0,limit)){
  const error=row.firstError,where=error?.file===undefined?"-":error.file+(error.line===undefined?"":":"+error.line);
  lines.push(row.status==="blocked"?text("row.blocked",{crate:row.crate,family:row.family,since:row.sinceRevision}):text("row.broken",{crate:row.crate,family:row.family,error:(error?.code===undefined?"":error.code+" ")+(error?.message??"?").split("\n")[0]!,where,since:row.sinceRevision}));
  if(row.blame!==undefined)lines.push(row.blame.candidates.length===0?text("row.blame.none"):text("row.blame",{candidates:row.blame.candidates.map(candidate=>text("row.candidate",{lane:candidate.lane,title:candidate.title,id:candidate.id,age:age(Math.max(0,Math.round((section.atMs-candidate.atMs)/1000))),guess:candidate.exact?"":text("row.guess")})).join("; ")}));
 }
 return lines;
}

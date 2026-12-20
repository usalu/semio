import{renderMessageV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {appendFile,chmod,copyFile,lstat,mkdir,readdir,readFile,rename,rm} from "node:fs/promises";
import {dirname,join} from "node:path";
import {blobPathV1,listOriginsV1,parseHlcV1,readEventSpansV1,readHeadV1,type FleetEventV1} from "../../📒️journal/🟦️.ts";
import {lostCopyV1} from "../🗃️lost-layout/🟦️.ts";
import {heldReleaseVerdictV1,staleContentVerdictV1} from "../../🎣️tiers/🟦️.ts";
import texts from "./📖️texts/🔣️.json" with {type:"json"};

/** 🚧️ The request of a quarantine: the origins whose puts are examined, the start of the window in hlc milliseconds and whether to only count. */
export type QuarantineRequestV1=Readonly<{origins:readonly string[];sinceMs:number;dryRun:boolean;headSha256?:(path:string)=>string|null}>;

/** 🚧️ One live put that republished old content and what the quarantine did with it. */
export type QuarantineRowV1=Readonly<{path:string;origin:string;hlc:string;stale:string;restored:string;outcome:"restored"|"would-restore"|"reasserted"|"would-reassert"|"changed"|"missing"}>;

/** 📊️ What a quarantine found and did. */
export type QuarantineReportV1=Readonly<{version:1;dryRun:boolean;scanned:number;candidates:number;restored:number;reasserted:number;changed:number;missing:number;rows:readonly QuarantineRowV1[]}>;

const segmentsRead=3,historyMs=6*3_600_000,sharedPath=(path:string):boolean=>!path.startsWith(".git/")&&!path.startsWith(".cache/");

/** 💬️ Renders one quarantine message in one language. */
export function quarantineTextV1(language:"en"|"de",key:string,variables:Readonly<Record<string,string|number>>={}):string{
 return renderMessageV1((texts.messages as Readonly<Record<string,Readonly<Record<"en"|"de",string>>>>),key,language,variables);
}

/** 🧬️ The content of every path in the Git HEAD of the worktree as the hash the store uses, read on demand. */
export function gitHeadHashV1(worktree:string):(path:string)=>string|null{
 return path=>{
  const run=spawnSync("git",["-C",worktree,"show",`HEAD:${path}`],{maxBuffer:256*1024*1024});
  return run.status===0?createHash("sha256").update(run.stdout).digest("hex"):null;
 };
}

const hashOf=async(file:string):Promise<string|undefined>=>{try{return createHash("sha256").update(await readFile(file)).digest("hex");}catch{return undefined;}};

/** 🚧️ The one-shot quarantine of republished old content: finds the paths whose live head is a put of one of `origins` inside the window that left content any earlier event of the path (every retained segment of every origin, not only the replaced one) or the Git HEAD already held, written on a base the head names or on no base at all (a blind put of a replica without a register row), writes the stale bytes of the file to `.cache/f/lost/<hlc>/<path>`, puts the content the put replaced (its predecessor, named by the journal) back over the file and appends one audit row per path to `.cache/f/quarantine.jsonl`; a file that changed since the stale put, also between the check and the swap (compare-and-swap on the stale content hash), is never touched. The replica publishes the restored content as a newer local edit, so the fleet converges on it. A file that already holds the replaced content (this replica held the stale put back and never applied it) cannot be republished by a plain edit, because its register agrees with the disk: its bytes are rewritten to refresh the stamp and a row `{path,sha256,base,hlc}` is queued in `.cache/f/reassert-queue.jsonl`, which the daemon publishes as a put of that content on the stale content as base (a deliberate revert every receiver admits).
 * @see ../🎣️tiers/🧬️schema/🔣️.json `StaleContentCase` */
export async function quarantineStalePutsV1(storeRoot:string,worktree:string,request:QuarantineRequestV1,options:Readonly<{signal?:AbortSignal;nowMs?:number;beforeSwap?:(path:string)=>Promise<void>}>={}):Promise<QuarantineReportV1>{
 const byPath=new Map<string,FleetEventV1[]>();
 let scanned=0;
 for(const origin of await listOriginsV1(storeRoot)){
  const head=await readHeadV1(storeRoot,origin);
  if(head===undefined)continue;
  const names=(await readdir(join(storeRoot,"v1","origins",origin,"segments")).catch(()=>[] as string[])).filter(name=>name.endsWith(".jsonl")).map(name=>Number.parseInt(name,10)).filter(Number.isFinite).sort((left,right)=>left-right);
  const first=names.find(segment=>segment<=head.segment);
  if(first===undefined)continue;
  const read=await readEventSpansV1(storeRoot,origin,{segment:first,bytes:0},head.segment-first+1,head,undefined,options.signal).catch(error=>{if((error as {code?:string}).code==="ENOENT")return undefined;throw error;});
  if(read===undefined)continue;
  for(const event of read.events){
   if(!sharedPath(event.path))continue;
   scanned++;
   const list=byPath.get(event.path)??[];list.push(event);byPath.set(event.path,list);
  }
 }
 const rows:QuarantineRowV1[]=[],head=request.headSha256??(()=>null);
 for(const [path,list] of byPath){
  list.sort((left,right)=>left.hlc<right.hlc?-1:left.hlc>right.hlc?1:0);
  const live=list.at(-1)!,previous=list.at(-2);
  if(live.operation!=="put"||previous?.operation!=="put"||live.sha256===undefined||previous.sha256===undefined)continue;
  const origin=live.hlc.split("-").slice(2).join("-");
  if(!request.origins.includes(origin)||parseHlcV1(live.hlc).ms<request.sinceMs)continue;
  const earlier=list.slice(0,-2).flatMap(event=>event.sha256===undefined?[]:[event.sha256]);
  if(staleContentVerdictV1(earlier,previous.sha256,live.sha256,head(path),live.base===undefined||live.base===""?null:live.base)!=="stale")continue;
  const target=join(worktree,...path.split("/")),blob=blobPathV1(storeRoot,previous.sha256),here=await hashOf(target),base={path,origin,hlc:live.hlc,stale:live.sha256,restored:previous.sha256};
  const held=here===previous.sha256;
  if(here!==live.sha256&&!held){rows.push({...base,outcome:here===undefined?"missing":"changed"});continue;}
  if(await lstat(blob).then(()=>false,()=>true)){rows.push({...base,outcome:"missing"});continue;}
  if(request.dryRun){rows.push({...base,outcome:held?"would-reassert":"would-restore"});continue;}
  const lost=lostCopyV1(join(worktree,".cache","f","lost"),live.hlc,path),staged=`${target}.quarantine-${process.pid}`,mode=(await lstat(target)).mode&0o777;
  await copyFile(blob,staged);await chmod(staged,mode);
  await options.beforeSwap?.(path);
  if(await hashOf(target)!==here){await rm(staged,{force:true});rows.push({...base,outcome:"changed"});continue;}
  if(!held){await mkdir(dirname(lost),{recursive:true});await copyFile(target,lost);}
  try{await rename(staged,target);}catch(error){await rm(staged,{force:true});throw error;}
  const outcome=held?"reasserted":"restored",directory=join(worktree,".cache","f");
  rows.push({...base,outcome});
  await mkdir(directory,{recursive:true});
  if(held)await appendFile(join(directory,"reassert-queue.jsonl"),`${JSON.stringify({version:1,path,sha256:previous.sha256,base:live.sha256,hlc:live.hlc})}\n`);
  await appendFile(join(directory,"quarantine.jsonl"),`${JSON.stringify({version:1,wallMs:options.nowMs??Date.now(),...base,outcome})}\n`);
 }
 const count=(outcome:string):number=>rows.filter(row=>row.outcome===outcome).length;
 return {version:1,dryRun:request.dryRun,scanned,candidates:rows.length,restored:count("restored"),reasserted:count("reasserted"),changed:count("changed"),missing:count("missing"),rows};
}

/** 📣️ One path whose fleet head a reassert republishes and what was queued. */
export type ReassertRowV1=Readonly<{path:string;sha256:string;base:string;outcome:"reasserted"|"would-reassert"|"differs"|"missing"|"no-put"}>;

/** 📣️ Republishes the journal head of `paths` from this replica with a fresh hlc: for every path whose newest event is a put and whose file here holds exactly that content, a row `{path,sha256,base}` is queued in `.cache/f/reassert-queue.jsonl` with `stale` (the content the fleet pins wrongly) as base, so the daemon publishes the correct bytes as a deliberate revert on the stale head (every receiver admits a put whose base is its head) and the file stamp is refreshed; a file that differs from the head, or no put, is never queued. One audit row per path goes to `.cache/f/quarantine.jsonl`.
 * @see ../🎣️tiers/🧬️schema/🔣️.json `StaleContentCase` */
export async function reassertHeadPathsV1(storeRoot:string,worktree:string,request:Readonly<{paths:readonly string[];stale:string;dryRun:boolean}>,options:Readonly<{signal?:AbortSignal;nowMs?:number}>={}):Promise<readonly ReassertRowV1[]>{
 const wanted=new Set(request.paths),newest=new Map<string,FleetEventV1>();
 for(const origin of await listOriginsV1(storeRoot)){
  const head=await readHeadV1(storeRoot,origin);
  if(head===undefined)continue;
  const names=(await readdir(join(storeRoot,"v1","origins",origin,"segments")).catch(()=>[] as string[])).filter(name=>name.endsWith(".jsonl")).map(name=>Number.parseInt(name,10)).filter(Number.isFinite).sort((left,right)=>left-right);
  const first=names.find(segment=>segment<=head.segment);
  if(first===undefined)continue;
  const read=await readEventSpansV1(storeRoot,origin,{segment:first,bytes:0},head.segment-first+1,head,undefined,options.signal).catch(error=>{if((error as {code?:string}).code==="ENOENT")return undefined;throw error;});
  for(const event of read?.events??[])if(wanted.has(event.path)){const seen=newest.get(event.path);if(seen===undefined||seen.hlc<event.hlc)newest.set(event.path,event);}
 }
 const rows:ReassertRowV1[]=[],directory=join(worktree,".cache","f");
 for(const path of request.paths){
  const live=newest.get(path),sha256=live?.sha256??"",base={path,sha256,base:request.stale};
  if(live===undefined||live.operation!=="put"||live.sha256===undefined){rows.push({...base,outcome:"no-put"});continue;}
  const target=join(worktree,...path.split("/")),here=await hashOf(target);
  if(here===undefined){rows.push({...base,outcome:"missing"});continue;}
  if(here!==live.sha256){rows.push({...base,outcome:"differs"});continue;}
  if(request.dryRun){rows.push({...base,outcome:"would-reassert"});continue;}
  const staged=`${target}.reassert-${process.pid}`,mode=(await lstat(target)).mode&0o777;
  await copyFile(target,staged);await chmod(staged,mode);
  if(await hashOf(target)!==here){await rm(staged,{force:true});rows.push({...base,outcome:"differs"});continue;}
  await rename(staged,target);
  await mkdir(directory,{recursive:true});
  await appendFile(join(directory,"reassert-queue.jsonl"),`${JSON.stringify({version:1,path,sha256:here,base:request.stale,hlc:live.hlc})}\n`);
  await appendFile(join(directory,"quarantine.jsonl"),`${JSON.stringify({version:1,wallMs:options.nowMs??Date.now(),path,origin:live.hlc.split("-").slice(2).join("-"),hlc:live.hlc,stale:request.stale,restored:here,outcome:"reasserted"})}\n`);
  rows.push({...base,outcome:"reasserted"});
 }
 return rows;
}

/** 🔓️ One live put of a held origin and what the release sweep did with it. */
export type ReleaseRowV1=Readonly<{path:string;origin:string;hlc:string;sha256:string;outcome:"released"|"would-release"|"stale"|"applied"|"delete"|"superseded"}>;

/** 📊️ What a release sweep found and did. */
export type ReleaseReportV1=Readonly<{version:1;dryRun:boolean;scanned:number;released:number;stale:number;applied:number;deletes:number;rows:readonly ReleaseRowV1[]}>;

/** 🔓️ The one-shot release of the backlog the publish gate held: for every path whose live head is an event of one of `origins` (the level-0 workers) inside the window, the put is queued in `.cache/f/release-queue.jsonl` for the daemon unless it is a stale tree (`heldReleaseVerdictV1` against every content the path held before the live event; the head is the previous event, repeats of the live content by the held origins itself skipped) or the file already holds its content; deletes stay held; every row is audited in `.cache/f/release.jsonl`. A dry run writes nothing. The daemon applies the queued puts as normal conflict-aware puts.
 * @see ../🎣️tiers/🧬️schema/🔣️.json `ReleaseCase` */
export async function releaseHeldPutsV1(storeRoot:string,worktree:string,request:Readonly<{origins:readonly string[];sinceMs:number;dryRun:boolean}>,options:Readonly<{signal?:AbortSignal;nowMs?:number}>={}):Promise<ReleaseReportV1>{
 const byPath=new Map<string,FleetEventV1[]>();
 let scanned=0;
 for(const origin of await listOriginsV1(storeRoot)){
  const head=await readHeadV1(storeRoot,origin);
  if(head===undefined)continue;
  const read=await readEventSpansV1(storeRoot,origin,{segment:Math.max(0,head.segment-segmentsRead+1),bytes:0},segmentsRead,head,undefined,options.signal).catch(error=>{if((error as {code?:string}).code==="ENOENT")return undefined;throw error;});
  if(read===undefined)continue;
  for(const event of read.events){
   if(parseHlcV1(event.hlc).ms<request.sinceMs-historyMs)continue;
   scanned++;
   const list=byPath.get(event.path)??[];list.push(event);byPath.set(event.path,list);
  }
 }
 const rows:ReleaseRowV1[]=[],queue:string[]=[],originOf=(event:FleetEventV1):string=>event.hlc.split("-").slice(2).join("-");
 for(const [path,list] of byPath){
  list.sort((left,right)=>left.hlc<right.hlc?-1:left.hlc>right.hlc?1:0);
  const live=list.at(-1)!,origin=originOf(live);
  if(!request.origins.includes(origin)||parseHlcV1(live.hlc).ms<request.sinceMs||path.startsWith(".git/"))continue;
  const base={path,origin,hlc:live.hlc,sha256:live.sha256??""};
  if(live.operation!=="put"||live.sha256===undefined){rows.push({...base,outcome:live.operation==="delete"?"delete":"superseded"});continue;}
  if(await hashOf(join(worktree,...path.split("/")))===live.sha256){rows.push({...base,outcome:"applied"});continue;}
  let end=list.length-1;
  while(end>0&&request.origins.includes(originOf(list[end-1]!))&&list[end-1]!.sha256===live.sha256)end--;
  const headEvent=end>=1?list[end-1]:undefined,head=headEvent?.operation==="put"?headEvent.sha256??null:null;
  const ring=list.slice(0,end).flatMap(event=>event.sha256===undefined?[]:[event.sha256]);
  if(heldReleaseVerdictV1(ring,head,live.sha256,live.base===undefined||live.base===""?null:live.base)==="hold"){rows.push({...base,outcome:"stale"});continue;}
  rows.push({...base,outcome:request.dryRun?"would-release":"released"});
  if(!request.dryRun)queue.push(JSON.stringify({origin,event:live}));
 }
 if(!request.dryRun&&rows.length>0){
  const directory=join(worktree,".cache","f");
  await mkdir(directory,{recursive:true});
  if(queue.length>0)await appendFile(join(directory,"release-queue.jsonl"),`${queue.join("\n")}\n`);
  await appendFile(join(directory,"release.jsonl"),rows.map(row=>JSON.stringify({version:1,wallMs:options.nowMs??Date.now(),...row})).join("\n")+"\n");
 }
 const count=(outcome:string):number=>rows.filter(row=>row.outcome===outcome).length;
 return {version:1,dryRun:request.dryRun,scanned,released:count("released")+count("would-release"),stale:count("stale"),applied:count("applied"),deletes:count("delete"),rows};
}

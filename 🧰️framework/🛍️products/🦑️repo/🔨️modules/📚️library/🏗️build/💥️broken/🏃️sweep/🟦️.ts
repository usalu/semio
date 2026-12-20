import type {LimitsWatchPortsV1} from "../../🚧️limits/👁️watch/🟦️.ts";
import {spawn} from "node:child_process";
import {terminateOwnedChildTreeGracefullyV1} from "../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";
import {settleOwnedChildV1} from "../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/🏁️settlement/🟦️.ts";
import {existsSync,readFileSync} from "node:fs";
import {setPriority} from "node:os";
import {basename,join} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {storeGateV1} from "../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {brokenDependentsV1,brokenDirtyCratesV1,brokenMergeV1,brokenParseCargoV1,brokenReadBoardsV1,brokenWriteBoardV1,validateBrokenBoardV1,type BrokenBoardV1,type BrokenErrorV1,type BrokenIndexV1,type BrokenPolicyV1,type BrokenRowV1} from "../🟦️.ts";
import {loadableSelectionV1,tolerantMembersV1} from "../../🦀️cargo-closure/🧰️direct/🟦️.ts";
import {brokenJobsV1,brokenPeersV1,brokenSelfV1,brokenShareV1,type BrokenPeerV1,type BrokenSelfV1} from "../🛰️shard/🟦️.ts";
import {brokenIndexesV1,brokenIsTypescriptV1,brokenParseTypecheckV1,brokenTypescriptOwnerV1} from "../🔷️typescript/🟦️.ts";
import {brokenTextV1} from "../📖️texts/🟦️.ts";
import {healthFaultRetryableV1} from "../../🏥️compile-health/🚧️failures/🟦️.ts";
import {healthEnvironmentV1} from "../../🏥️compile-health/🏠️environment/🟦️.ts";
import {journalFindEditorV1,journalReadV1,type JournalCursorV1,type JournalEditorV1,type JournalEventV1} from "../../📜️change-journal/🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

const rules=policy as BrokenPolicyV1;

/** 🔌️ The seams of one sweep; tests replace them, the defaults read the real journal, capture the real snapshot and run the real check. */
export type BrokenSweepPortsV1=Readonly<{
 now?:()=>number;sleep?:(milliseconds:number)=>Promise<void>;signal?:AbortSignal;
 index?:(root:string)=>BrokenIndexV1;typescriptIndex?:(root:string)=>BrokenIndexV1;
 peers?:(store:string,nowMs:number,self:BrokenSelfV1)=>readonly BrokenPeerV1[];self?:BrokenSelfV1;
 boards?:(store:string)=>readonly BrokenBoardV1[]|Promise<readonly BrokenBoardV1[]>;
 journal?:(store:string,cursor:JournalCursorV1|undefined)=>Readonly<{events:readonly JournalEventV1[];cursor:JournalCursorV1;fresh:readonly string[]}>;
 snapshot?:(root:string)=>Promise<Readonly<{root:string;digest:string;environment?:Readonly<Record<string,string>>}>>;
 check?:(request:Readonly<{argv:readonly string[];cwd:string;environment:NodeJS.ProcessEnv;signal?:AbortSignal;timeoutMilliseconds:number;priority:number;report?:(time:Readonly<{queuedMilliseconds:number;runningMilliseconds:number;ended:string}>)=>void}>)=>Promise<Readonly<{code:number;stdout:string;stderr:string}|undefined>>;
 typecheck?:(request:Readonly<{argv:readonly string[];cwd:string;environment:NodeJS.ProcessEnv;signal?:AbortSignal;timeoutMilliseconds:number;priority:number;report?:(time:Readonly<{queuedMilliseconds:number;runningMilliseconds:number;ended:string}>)=>void}>)=>Promise<Readonly<{code:number;stdout:string;stderr:string}>|undefined>;
 editor?:(store:string,path:string)=>JournalEditorV1|undefined;
 publish?:(store:string,board:BrokenBoardV1)=>void;
 notice?:(line:string)=>void;settle?:(store:string)=>Promise<unknown>;
 environment?:NodeJS.ProcessEnv;
 limits?:false|LimitsWatchPortsV1;
 languages?:readonly ("en"|"de")[];
}>;

/** 🧾️ What one sweep did. */
export type BrokenSweepResultV1=Readonly<{board:BrokenBoardV1;mode:"workspace"|"crates"|"idle";checked:number;typescript:number;deferred:number}>;

const readBoard=(store:string,origin:string,limits:BrokenPolicyV1):BrokenBoardV1|undefined=>{
 if(!storeGateV1.open(store))return undefined;
 try{const value=JSON.parse(readFileSync(join(store,...limits.store.directory,origin,limits.store.boardFile),"utf8"));return validateBrokenBoardV1(value).length===0?value as BrokenBoardV1:undefined;}catch{return undefined;}
};

/** ⏳️ Whether a line of the child's output says it is queued (capacity admission, a cargo file lock) instead of computing: `true` starts a wait, `false` ends it (the admission, a cargo progress line), `undefined` changes nothing. */
export function brokenWaitLineV1(line:string):boolean|undefined{
 if(/^\[capacity\] waiting\b/u.test(line)||/^\[tools\] \S+ (?:waits for machine capacity|wartet auf Rechnerkapazität)\.$/u.test(line)||/^\s*Blocking waiting for file lock on /u.test(line))return true;
 if(/^\[capacity\] admitted\b/u.test(line)||/^\[tools\] \S+ (?:running|läuft) \([0-9]+ s\)\.$/u.test(line)||/^\s*(Compiling|Checking|Fresh|Finished|Building|Running|Downloaded|Downloading)\s/u.test(line))return false;
 return undefined;
}

/** 🏃️ Runs the check as a low priority child (the operating system priority of the declared nice level, a time limit, cancellation kills it) and collects its output; a child that cannot start or runs out of time answers nothing. With `waitMilliseconds` the limit `timeoutMilliseconds` counts only the time the child computes: the time it is queued for capacity or waits for a cargo file lock (see {@link brokenWaitLineV1}) is not counted, and only `timeoutMilliseconds + waitMilliseconds` of wall time end a run that never gets going; `report` hears the queued and the computing time when the run ends, however it ends. */
export function brokenRunCheckV1(request:Readonly<{argv:readonly string[];cwd:string;environment:NodeJS.ProcessEnv;signal?:AbortSignal;timeoutMilliseconds:number;priority:number;waitMilliseconds?:number;report?:(time:Readonly<{queuedMilliseconds:number;runningMilliseconds:number;ended:"exit"|"timeout"|"aborted"|"error"}>)=>void}>,binary:string):Promise<Readonly<{code:number;stdout:string;stderr:string}>|undefined>{
 return new Promise(done=>{
  let stdout="",stderr="",finished=false,ended:"exit"|"timeout"|"aborted"|"error"="exit",queued=false,queuedMs=0,runningMs=0,last=Date.now(),pending="";
  const child=spawn(binary,[...request.argv],{cwd:request.cwd,env:request.environment,stdio:["ignore","pipe","pipe"],detached:process.platform!=="win32",windowsHide:true});
  const settled=settleOwnedChildV1(child,binary);let termination:Promise<void>|undefined;
  const account=():void=>{const at=Date.now();if(queued)queuedMs+=at-last;else runningMs+=at-last;last=at;};
  const finish=(value:Readonly<{code:number;stdout:string;stderr:string}>|undefined):void=>{if(finished)return;finished=true;account();clearTimeout(timer);clearInterval(tick);request.signal?.removeEventListener("abort",abort);request.report?.({queuedMilliseconds:queuedMs,runningMilliseconds:runningMs,ended});done(value);};
  const stop=(reason:"aborted"|"timeout"):void=>{if(termination)return;ended=reason;termination=terminateOwnedChildTreeGracefullyV1(child);};
  const abort=():void=>stop("aborted");
  const expire=():void=>stop("timeout");
  const counted=request.waitMilliseconds!==undefined,timer=setTimeout(expire,counted?request.timeoutMilliseconds+request.waitMilliseconds!:request.timeoutMilliseconds);
  const tick=setInterval(()=>{if(finished)return;account();if(counted&&runningMs>=request.timeoutMilliseconds)expire();},Math.max(10,Math.min(1000,Math.floor(request.timeoutMilliseconds/4))));
  timer.unref();tick.unref();
  if(request.signal?.aborted===true)queueMicrotask(abort);else request.signal?.addEventListener("abort",abort,{once:true});
  const lines=(text:string):void=>{
   pending+=text;
   const parts=pending.split("\n");pending=parts.pop()!.slice(-512);
   for(const line of parts){const wait=brokenWaitLineV1(line);if(wait!==undefined&&wait!==queued){account();queued=wait;}}
  };
  child.stdout.on("data",chunk=>{stdout+=chunk;});child.stderr.on("data",chunk=>{stderr+=chunk;lines(String(chunk));});
  child.on("error",()=>{if(!termination)ended="error";});
  child.on("spawn",()=>{try{if(child.pid!==undefined)setPriority(child.pid,request.priority);}catch{}});
  void settled.then(async result=>{await termination;finish(ended==="exit"?{code:result.code??1,stdout,stderr}:undefined);}).catch(()=>finish(undefined));
 });
}

const indexCache=new Map<string,Readonly<{atMs:number;rust:BrokenIndexV1;typescript:BrokenIndexV1}>>();

/** 🗺️ The indexes of a checkout, read once and kept for the declared `indexSeconds`: walking 150000 folders costs minutes of blocked event loop, and only a changed `Cargo.toml` or `package.json` (named by the journal) or the age of the indexes makes them stale. */
export function brokenIndexesCachedV1(root:string,events:readonly JournalEventV1[],nowMs:number,limits:BrokenPolicyV1=rules):Readonly<{rust:BrokenIndexV1;typescript:BrokenIndexV1}>{
 const known=indexCache.get(root),manifests=new Set(["Cargo.toml",limits.typescript.projectManifest]);
 if(known!==undefined&&nowMs-known.atMs<limits.sweep.indexSeconds*1000&&!events.some(event=>manifests.has(basename(event.path))))return known;
 const fresh={atMs:nowMs,...brokenIndexesV1(root,limits)};
 indexCache.set(root,fresh);
 return fresh;
}

/** 🧯️ A crate is `blocked` only while a crate it depends on is `broken`: a blocked row without such a broken dependency (left by a run that gave no verdict, or whose dependency was fixed) is `unchecked` again, so the board never claims a block nothing explains. */
export function brokenReconcileBlockedV1(rows:readonly BrokenRowV1[],index:BrokenIndexV1):readonly BrokenRowV1[]{
 if(!rows.some(row=>row.status==="blocked"))return rows;
 const reverse=new Map<string,string[]>(),blocked=new Set<string>(),queue=rows.filter(row=>row.status==="broken").map(row=>row.crate);
 for(const [crate,needs] of index.dependencies)for(const need of needs){const list=reverse.get(need)??[];list.push(crate);reverse.set(need,list);}
 while(queue.length){for(const user of reverse.get(queue.pop()!)??[])if(!blocked.has(user)){blocked.add(user);queue.push(user);}}
 return rows.map(row=>row.status==="blocked"&&!blocked.has(row.crate)?{...row,status:"unchecked" as const}:row);
}

const TYPECHECK_FAULT="ts:(typecheck)",WORKSPACE="(workspace)",STATUS_ORDER:Record<string,number>={broken:0,blocked:1,unchecked:2,ok:3};
const unitOfKey=(key:string,tsIndex:BrokenIndexV1):string|undefined=>key.startsWith("file:")?brokenTypescriptOwnerV1(key.slice(5),tsIndex)?.unit:key===WORKSPACE?undefined:key;

/** 🧹️ Sweeps once: settles the fleet store gate first and again before it publishes (a verdict ages out in 30 s, while a watch sleeps or a check runs, and every synchronous touch of the store is refused then), reads what the replica journal gained and maps it to Rust crates (and their dependents) and TypeScript files, waits for units that are still being edited, shares the ready units over the idle machines of the fleet (every machine computes the same owner; a unit nobody took within the takeover time is taken here), and checks this machine's share on a consistent source snapshot at the lowest priority: Rust with `cargo check --keep-going --tests` under a compiler job count derived from the memory cap and the per-unit ceiling, TypeScript with `repo typecheck --json` (importers included, so an interface change names its broken dependents). The board of this machine carries, per unit, status, first error and last editor. Nothing changed means no check. A check that did not run (cancelled, out of time) keeps the old rows and the units dirty so the changes are replayed, never lost. */
export async function brokenSweepOnceV1(request:Readonly<{root:string;origin:string;store:string;full?:boolean}>,ports:BrokenSweepPortsV1={},limits:BrokenPolicyV1=rules):Promise<BrokenSweepResultV1>{
 const now=ports.now??Date.now,notice=ports.notice??(()=>{}),languages=ports.languages??["en","de"],say=(key:Parameters<typeof brokenTextV1>[1],values:Record<string,string|number>={})=>{for(const language of languages)notice(brokenTextV1(language,key,values));};
 const settle=()=>(ports.settle??(store=>storeGateV1.settle(store)))(request.store);
 await settle();
 const began=now(),prior=readBoard(request.store,request.origin,limits),environment=ports.environment??process.env;
 const journal=(ports.journal??((store,cursor)=>journalReadV1(store,cursor)))(request.store,prior?.cursor),cached=ports.index!==undefined&&ports.typescriptIndex!==undefined?undefined:brokenIndexesCachedV1(request.root,journal.events,began,limits),index=ports.index?.(request.root)??cached!.rust,tsIndex=ports.typescriptIndex?.(request.root)??cached!.typescript,phases={index:(now()-began)/1000,snapshot:0,rust:0,typescript:0,publish:0};
 const dirty:Record<string,number>={...prior?.dirty},touched=brokenDirtyCratesV1(journal.events,index,limits);
 const lastEvent=new Map<string,number>();
 for(const event of journal.events){const owner=[...index.byDirectory].filter(([dir])=>event.path.startsWith(dir+"/")).sort((a,b)=>b[0].length-a[0].length)[0];if(owner!==undefined)lastEvent.set(owner[1],Math.max(lastEvent.get(owner[1])??0,event.atMs));}
 for(const crate of touched.direct)dirty[crate]=Math.max(dirty[crate]??0,lastEvent.get(crate)??began);
 for(const event of journal.events){
  if(!brokenIsTypescriptV1(event.path,limits))continue;
  const key=event.operation==="delete"?brokenTypescriptOwnerV1(event.path,tsIndex)?.unit:"file:"+event.path;
  if(key!==undefined)dirty[key]=Math.max(dirty[key]??0,event.atMs);
 }
 const self=ports.self??brokenSelfV1(request.origin),peers=(ports.peers??((store,at,me)=>brokenPeersV1(store,at,me,limits)))(request.store,began,self),boards=await (ports.boards??(store=>brokenReadBoardsV1(store,limits,ports.signal)))(request.store);
 const checkedBy=new Map<string,number>();let workspaceBy=-1;
 for(const board of boards){
  if(board.origin===request.origin)continue;
  if(board.lastSweep?.mode==="workspace")workspaceBy=Math.max(workspaceBy,board.lastSweep.atMs);
  for(const row of board.rows)if(row.status!=="unchecked")checkedBy.set(row.crate,Math.max(checkedBy.get(row.crate)??-1,row.snapshotAtMs??row.checkedAtMs));
 }
 for(const key of Object.keys(dirty)){const unit=unitOfKey(key,tsIndex);if(key===WORKSPACE?workspaceBy>=dirty[key]!:unit!==undefined&&(checkedBy.get(unit)??-1)>=dirty[key]!)delete dirty[key];}
 const cold=prior===undefined||prior.rows.length===0,stale=prior?.lastSweep===undefined||began-prior.lastSweep.atMs>limits.sweep.fullAfterHours*3600_000;
 if(request.full===true)dirty[WORKSPACE]=began-limits.sweep.quietSeconds*1000;
 else if(cold||touched.workspace||stale&&Object.keys(dirty).length>0)dirty[WORKSPACE]=dirty[WORKSPACE]??began-limits.sweep.quietSeconds*1000;
 const forced=prior?.lastSweep!==undefined&&began-prior.lastSweep.atMs>=limits.sweep.maximumQuietSeconds*1000;
 const ready=Object.keys(dirty).filter(key=>forced||began-dirty[key]!>=limits.sweep.quietSeconds*1000),share=brokenShareV1(ready,dirty,request.origin,peers,began,limits),waiting=Object.keys(dirty).length-share.mine.length;
 const picked=share.mine,workspace=picked.includes(WORKSPACE),rustReady=picked.filter(key=>!key.includes(":")&&key!==WORKSPACE),tsReady=picked.filter(key=>key.startsWith("file:")||key.startsWith("ts:"));
 const publishBoard=async(board:BrokenBoardV1):Promise<BrokenBoardV1>=>{
  const from=now(),pause=ports.sleep??(milliseconds=>sleepUnlessAborted(milliseconds,ports.signal));
  for(let attempt=1;;attempt++){
   try{await settle();(ports.publish??((store,value)=>{brokenWriteBoardV1(store,value,limits);}))(request.store,board);break;}
   catch(error){if(attempt>=limits.sweep.publishAttempts||ports.signal?.aborted===true)throw error;say("sweep.retry",{reason:String((error as Error).message??error).slice(0,200),attempt,seconds:limits.sweep.publishRetrySeconds});await pause(limits.sweep.publishRetrySeconds*1000);}
  }
  phases.publish=(now()-from)/1000;return board;
 };
 const retryAt=():number=>now()+(limits.sweep.retrySeconds-limits.sweep.quietSeconds)*1000;
 if(!workspace&&!rustReady.length&&!tsReady.length){
  if(waiting>0)say("sweep.deferred",{count:waiting,seconds:limits.sweep.quietSeconds});else say("sweep.idle");
  const board:BrokenBoardV1={version:1,origin:request.origin,atMs:began,cursor:journal.cursor,rows:prior?.rows??[],dirty,...prior?.lastSweep===undefined?{}:{lastSweep:prior.lastSweep}};
  return {board:await publishBoard(board),mode:"idle",checked:0,typescript:0,deferred:waiting};
 }
 const closure=brokenDependentsV1(rustReady,index),crates=workspace||closure.size>limits.sweep.workspaceThreshold?undefined:[...closure].sort(),checkedSet=new Set(!workspace&&!rustReady.length?[]:crates??index.byDirectory.values());
 const mode:"workspace"|"crates"=crates===undefined&&checkedSet.size>0?"workspace":"crates";
 let lost:Readonly<{queuedMilliseconds:number;runningMilliseconds:number;ended:string}>|undefined;
 const viewBegan=now(),view:Awaited<ReturnType<NonNullable<BrokenSweepPortsV1["snapshot"]>>>=await (ports.snapshot??(async root=>({root,digest:""})))(request.root),digestText=view.digest===""?"-":view.digest.slice(0,19);phases.snapshot=(now()-viewBegan)/1000;
 const bound=healthEnvironmentV1(environment),binary=bound[limits.check.environment]??limits.check.binary,base={cwd:view.root,environment:{...bound,SEMIO_AGENT:"broken-sweep",...view.environment??{SEMIO_SOURCE_SNAPSHOT:view.digest===""?"live":view.digest}},signal:ports.signal,priority:limits.sweep.priority,timeoutMilliseconds:limits.sweep.timeoutSeconds*1000};
 const available=peers.find(peer=>peer.origin===request.origin)?.availableMegabytes??self.freeMegabytes,jobs=brokenJobsV1(available,limits);
 let rustRows:readonly BrokenRowV1[]=(prior?.rows??[]).filter(row=>row.kind!=="typescript"),rustCode:number|undefined,rustDone=false,rustFault=false,checkedNow=new Set<string>();
 const rustBegan=now();
 if(checkedSet.size>0){
  say("sweep.begin",{count:checkedSet.size,mode,digest:digestText});
  const members=crates===undefined?tolerantMembersV1(view.root):undefined,argv=loadableSelectionV1([...limits.check.wrapper,...limits.check.prefix,...limits.check.arguments,"--jobs",String(jobs),...crates===undefined?["--workspace"]:crates.flatMap(crate=>["-p",crate])],members??{packages:[],faults:[]});
  const outcome=await (ports.check??(request2=>brokenRunCheckV1(request2,binary)))({...base,argv,report:time=>{lost=time;}});
  if(outcome===undefined)say("sweep.failed",{reason:`check did not finish (${lost?.ended??"unknown"} after ${Math.round((lost?.runningMilliseconds??0)/1000)} s running, ${Math.round((lost?.queuedMilliseconds??0)/1000)} s queued)`});
  else{
   rustCode=outcome.code;
   const parsed=brokenParseCargoV1(outcome.stdout,[view.root,request.root],limits),verdict=parsed.errors.size>0||parsed.built.size>0||outcome.code===0,context={nowMs:now(),snapshotAtMs:began,origin:request.origin,...view.digest===""?{}:{digest:view.digest},editor:editorOf(request,ports,journal.events)};
   if(verdict){
    rustDone=true;checkedNow=new Set(checkedSet);
    const unloadable=new Map<string,BrokenErrorV1>();
    for(const fault of members?.faults??[]){const name=index.byDirectory.get(fault.directory);if(name!==undefined){unloadable.set(name,{message:`manifest cannot be loaded (${fault.reason}): ${fault.directory}`,file:fault.directory+"/Cargo.toml"});checkedNow.add(name);}}
    rustRows=brokenMergeV1(rustRows,checkedNow,{errors:new Map([...parsed.errors,...unloadable]),built:outcome.code===0&&parsed.built.size===0?new Set(checkedSet):parsed.built,finished:parsed.finished},index,context,limits);
   }else{
    rustFault=true;
    const text=outcome.stderr.split("\n").filter(line=>line.trim()!=="").slice(-3).join(" ").slice(0,limits.limits.stderrCharacters),reason=text===""?"check failed without output":text;
    say("sweep.fault",{what:"cargo",reason,seconds:limits.sweep.retrySeconds});
    rustRows=brokenMergeV1(rustRows,healthFaultRetryableV1(outcome.stderr)?new Set():new Set(["(check)"]),{errors:new Map([["(check)",{message:reason}]]),built:new Set(),finished:undefined},index,context,limits);
    for(const key of picked.filter(key=>!key.includes(":")))dirty[key]=retryAt();
   }
  }
 }
 phases.rust=(now()-rustBegan)/1000;
 let tsRows:readonly BrokenRowV1[]=(prior?.rows??[]).filter(row=>row.kind==="typescript"),tsCode:number|undefined,tsUnits=0,tsFault=false;
 const tsBegan=now();
 if(tsReady.length){
  const exists=(path:string)=>existsSync(join(view.root,path)),previousBroken=tsRows.filter(row=>row.status==="broken"&&row.firstError?.file!==undefined).map(row=>row.firstError!.file!).slice(0,50);
  const owned=(path:string)=>brokenTypescriptOwnerV1(path,tsIndex)!==undefined||tsIndex.byDirectory.has(path);
  let paths=[...new Set([...tsReady.map(key=>key.startsWith("file:")?key.slice(5):key.slice(3)),...previousBroken])].filter(exists).filter(owned);
  if(paths.length>limits.typescript.maximumFiles)paths=[...new Set(paths.map(path=>brokenTypescriptOwnerV1(path,tsIndex)?.dir??path))];
  const units=new Set(paths.map(path=>brokenTypescriptOwnerV1(path,tsIndex)?.unit).filter((unit):unit is string=>unit!==undefined).concat(paths.filter(path=>tsIndex.byDirectory.has(path)).map(path=>tsIndex.byDirectory.get(path)!)));
  if(paths.length>0){
   say("sweep.typescript",{count:paths.length,digest:digestText});
   const outcome=await (ports.typecheck??(request2=>brokenRunCheckV1(request2,binary)))({...base,argv:[...limits.check.wrapper,...limits.typescript.prefix,...paths],timeoutMilliseconds:limits.typescript.timeoutSeconds*1000,report:time=>{lost=time;}});
   if(outcome===undefined)say("sweep.failed",{reason:`typecheck did not finish (${lost?.ended??"unknown"} after ${Math.round((lost?.runningMilliseconds??0)/1000)} s running, ${Math.round((lost?.queuedMilliseconds??0)/1000)} s queued)`});
   else{
    tsCode=outcome.code;
    const parsed=brokenParseTypecheckV1(outcome.stdout,tsIndex,limits),context={nowMs:now(),snapshotAtMs:began,kind:"typescript" as const,origin:request.origin,...view.digest===""?{}:{digest:view.digest},editor:editorOf(request,ports,journal.events)};
    if(parsed!==undefined){
     const errors=new Map(parsed.check.errors),checked=new Set([...units,...parsed.units]),built=new Set([...checked].filter(unit=>!errors.has(unit))),byDirectory=new Map([...tsRows.filter(row=>row.crate!==TYPECHECK_FAULT).map(row=>[row.dir??row.crate.slice(3),row.crate] as const),...[...checked].map(unit=>[unit.slice(3),unit] as const)]);
     tsRows=brokenMergeV1(tsRows,checked,{errors,built,finished:parsed.check.finished},{byDirectory,dependencies:new Map()},context,limits);
     tsUnits=checked.size;
     for(const key of tsReady)delete dirty[key];
    }else{
     tsFault=true;
     const text=(outcome.stderr+" "+outcome.stdout).split("\n").filter(line=>line.trim()!=="").slice(-3).join(" ").slice(0,limits.limits.stderrCharacters),reason=text===""?"typecheck failed without output":text;
     say("sweep.fault",{what:"typecheck",reason,seconds:limits.sweep.retrySeconds});
     const fault=healthFaultRetryableV1(outcome.stderr)?new Set<string>():new Set([TYPECHECK_FAULT]);
     tsRows=brokenMergeV1(tsRows,fault,{errors:new Map([[TYPECHECK_FAULT,{message:reason}]]),built:new Set(),finished:undefined},{byDirectory:new Map([...tsRows.filter(row=>row.crate!==TYPECHECK_FAULT).map(row=>[row.dir??row.crate.slice(3),row.crate] as const)]),dependencies:new Map()},context,limits);
     for(const key of tsReady)dirty[key]=retryAt();
    }
   }
  }else for(const key of tsReady)delete dirty[key];
 }
 phases.typescript=(now()-tsBegan)/1000;
 if(rustDone){for(const crate of checkedNow)delete dirty[crate];if(workspace)delete dirty[WORKSPACE];}
 rustRows=brokenReconcileBlockedV1(rustRows,index);
 const rows=[...rustRows,...tsRows].sort((a,b)=>STATUS_ORDER[a.status]!-STATUS_ORDER[b.status]!||(a.crate<b.crate?-1:a.crate>b.crate?1:0)).slice(0,limits.limits.maximumRows);
 const counts={broken:0,blocked:0,ok:0};for(const row of rows)if(row.status!=="unchecked")counts[row.status]++;
 if(rustDone||tsCode!==undefined)say("sweep.end",{seconds:Math.round((now()-began)/10)/100,...counts});
 const code=rustCode??tsCode??-1,ran=rustDone||rustFault||tsCode!==undefined;
 const board:BrokenBoardV1={version:1,origin:request.origin,atMs:now(),cursor:ran?journal.cursor:prior?.cursor??{},rows:ran?rows:prior?.rows??[],dirty:ran?dirty:{...dirty},lastSweep:{atMs:began,mode,seconds:Math.round((now()-began)/10)/100,crates:checkedNow.size+tsUnits,code,...view.digest===""?{}:{digest:view.digest}}};
 const published=await publishBoard(board);
 if(ran)say("sweep.phases",{index:Math.round(phases.index),snapshot:Math.round(phases.snapshot),rust:Math.round(phases.rust),typescript:Math.round(phases.typescript),publish:Math.round(phases.publish)});
 return {board:published,mode,checked:checkedNow.size,typescript:tsUnits,deferred:Object.keys(dirty).length};
}

const editorOf=(request:Readonly<{store:string}>,ports:BrokenSweepPortsV1,events:readonly JournalEventV1[])=>(file:string|undefined,dir:string|undefined):JournalEditorV1|undefined=>{
 const editor=ports.editor??((store:string,path:string)=>journalFindEditorV1(store,path));
 if(file!==undefined){const found=editor(request.store,file);if(found!==undefined)return found;}
 const near=dir===undefined?undefined:events.filter(event=>event.path.startsWith(dir+"/")).sort((a,b)=>b.atMs-a.atMs)[0],latest=near??[...events].sort((a,b)=>b.atMs-a.atMs)[0];
 return latest===undefined?undefined:{origin:latest.origin,atMs:latest.atMs,path:latest.path};
};

/** 🔁️ Sweeps again and again until cancelled, pausing the declared seconds between sweeps; the work of a quiet period is only reading the journal. */
export async function brokenWatchV1(request:Readonly<{root:string;origin:string;store:string}>,ports:BrokenSweepPortsV1={},limits:BrokenPolicyV1=rules):Promise<void>{
 const sleep=ports.sleep??(milliseconds=>sleepUnlessAborted(milliseconds,ports.signal));
 const {limitsWatchV1}=await import("../../🚧️limits/👁️watch/🟦️.ts"),limitsLoop=ports.limits===false?Promise.resolve():limitsWatchV1(request,{...ports.signal?{signal:ports.signal}:{},...ports.notice?{notice:ports.notice}:{},...typeof ports.limits==="object"?ports.limits:{}});
 while(!ports.signal?.aborted){
  try{await brokenSweepOnceV1(request,ports,limits);}catch(error){(ports.notice??(()=>{}))(brokenTextV1("en","sweep.failed",{reason:String((error as Error).message??error).slice(0,200)}));}
  await sleep(limits.sweep.pollSeconds*1000);
 }
 await limitsLoop;
}

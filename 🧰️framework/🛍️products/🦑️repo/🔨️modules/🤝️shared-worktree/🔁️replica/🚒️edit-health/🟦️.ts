import{storeGateV1,type StoreGateV1}from"../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import{readFile}from"node:fs/promises";
import{createHash}from"node:crypto";
import{setTimeout as sleepV1}from"node:timers/promises";
import{join}from"node:path";
import{bindCatalogV1,handleTextV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{listOriginsV1,replaceOriginFileV1,storePathsV1}from"../../📒️journal/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{followAbort}from"../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 🚒️ What the replica checks after a burst of local edits and how long a verdict counts: the lanes with their file kinds, the coalescing window, the minimum gap between two checks of a lane, the load a check tolerates, and the age after which a record no longer counts.
 * @see ./🧬️schema/🔣️.json */
export const EDIT_HEALTH_POLICY_V1=schema.definitions.Policy.const;
/** 🗣️ The bilingual texts of the edit health notices, deferrals and reports. */
export const EDIT_HEALTH_TEXTS_V1=bindCatalogV1("replica-edit-health",schema.definitions.Messages.const);
export type EditHealthPolicyV1=typeof EDIT_HEALTH_POLICY_V1;
export type EditLaneV1=keyof EditHealthPolicyV1["lanes"];
export type EditStatusV1=EditHealthPolicyV1["statuses"][number];
export type EditLanePolicyV1=Readonly<{extensions:readonly string[];names:readonly string[];minimumGapMilliseconds:number;maximumCrates:number;maximumLoadPerCpu:number}>;
export type EditDiagnosticV1=Readonly<{file:string;line:number;code:string;message:string}>;
export type EditDigestsV1=Readonly<Record<string,string>>;
export type EditOutcomeV1=Readonly<{status:EditStatusV1;files:readonly string[];diagnostics?:readonly EditDiagnosticV1[];digests?:EditDigestsV1;reason?:string}>;
export type EditLaneHealthV1=Readonly<{lane:EditLaneV1;status:EditStatusV1;atMs:number;sinceMs:number;agent:string;files:readonly string[];diagnostics:readonly EditDiagnosticV1[];digests?:EditDigestsV1;reason:string}>;
export type EditHealthRecordV1=Readonly<{version:1;origin:string;atMs:number;status:EditStatusV1;lanes:readonly EditLaneHealthV1[]}>;
/** 🎯️ The files and folders (checkout-relative, `/` separated) of one lane that a command is proven to read. */
export type EditHealthReachV1=Readonly<{files:readonly string[];directories:readonly string[];above?:boolean}>;
/** 🎯️ The proof an exact command hands to the wait: which lanes it covers and what it reads in them; a lane without a row, or no scope at all, always waits.
 * @see ./🧬️schema/🔣️.json */
export type EditHealthScopeV1=Readonly<{version:1;proof:"named-tests"|"named-tests-widened"|"cargo-packages"|"cargo-workspace-lock"|"typescript-only";lanes:Readonly<Partial<Record<EditLaneV1,EditHealthReachV1>>>}>;
export type EditDeferralRowV1=Readonly<{origin:string;agent:string;lane:EditLaneV1;files:readonly string[];sinceMs:number;ageMs:number}>;
export type EditHealthEventV1=Readonly<{event:"edit-health";reason:"broken"|"recovered";stage:EditLaneV1;path:string;winner:string;origin:string;count:number;message:string}>;
export type EditHealthPortsV1=Readonly<{
 check:(lane:EditLaneV1,files:readonly string[],signal:AbortSignal,environment?:NodeJS.ProcessEnv)=>Promise<EditOutcomeV1>;
 editors:(files:readonly string[])=>readonly string[];
 digest:(files:readonly string[])=>Promise<EditDigestsV1>;
 publish:(record:EditHealthRecordV1)=>Promise<void>;
 say:(event:EditHealthEventV1)=>void;
 grant?:<T>(label:string,body:(environment?:NodeJS.ProcessEnv)=>Promise<T>,signal:AbortSignal)=>Promise<T>;
 after:(milliseconds:number,run:()=>void)=>()=>void;
 now:()=>number;
}>;
export type EditHealthCheckerV1=Readonly<{note(paths:readonly string[]):number;settled():Promise<void>;record():EditHealthRecordV1|undefined;close():Promise<void>}>;
export type EditHealthOptionsV1=boolean|EditHealthPortsV1;
export type EditHealthRuntimeV1=Readonly<{note(paths:readonly string[]):void;close():Promise<void>}>;

const policy=EDIT_HEALTH_POLICY_V1,LANES=Object.keys(policy.lanes).sort() as readonly EditLaneV1[],lanePolicyV1=(lane:EditLaneV1,limits:EditHealthPolicyV1=policy):EditLanePolicyV1=>limits.lanes[lane];

/** 🧭️ The lane that checks a path (a path inside a folder of the excluded segments belongs to none: checked-out dependencies, build output, caches and ticket scratch files break no build).
 * @see ./🧪️tests/🟦️.ts */
export function editLaneOfV1(path:string,limits:EditHealthPolicyV1=policy):EditLaneV1|undefined{
 const segments=path.split("/"),name=segments[segments.length-1]!;
 if(segments.some(segment=>limits.excludedSegments.includes(segment)))return undefined;
 return LANES.find(lane=>{const row=lanePolicyV1(lane,limits);return row.names.includes(name)||row.extensions.some(extension=>name.endsWith(extension));});
}

/** 🩸 Groups each lane’s distinct paths in sorted order and reports a lane once when it exceeds its path limit. */
export function editBatchV1(paths:readonly string[],limits:EditHealthPolicyV1=policy,onOverflow?:(lane:EditLaneV1)=>void):ReadonlyMap<EditLaneV1,readonly string[]>{
 const lanes=new Map<EditLaneV1,Set<string>>(),full=new Set<EditLaneV1>();
 for(const path of paths){
  const lane=editLaneOfV1(path,limits);
  if(lane===undefined||full.has(lane))continue;
  const files=lanes.get(lane)??new Set<string>();
  if(files.size>=limits.maximumPaths&&!files.has(path)){
   full.add(lane);onOverflow?.(lane);
   if(full.size===LANES.length)break;
  }else{files.add(path);lanes.set(lane,files);}
 }
 return new Map([...lanes].map(([lane,files])=>[lane,[...files].sort()]as const));
}

/** 🩼 Folds the result of one lane check into that lane's state. A broken lane stays broken when a later check could not run (a check that did not happen proves nothing) until the state is older than `staleMilliseconds`; it keeps its `sinceMs` while it stays broken; a lane that checked clean forgets its files.
 * @see ./🧪️tests/🟦️.ts */
export function foldEditLaneV1(previous:EditLaneHealthV1|undefined,lane:EditLaneV1,outcome:EditOutcomeV1,agent:string,atMs:number,limits:EditHealthPolicyV1=policy):EditLaneHealthV1{
 const kept=previous!==undefined&&previous.status==="broken"&&atMs-previous.atMs<=limits.staleMilliseconds;
 if(outcome.status==="unchecked"&&kept)return Object.freeze({...previous!,reason:outcome.reason??""});
 if(outcome.status==="broken"){const listed=Object.freeze([...new Set(outcome.files)].sort().slice(0,limits.maximumFiles));return Object.freeze({lane,status:"broken",atMs,sinceMs:kept?previous!.sinceMs:atMs,agent,files:listed,diagnostics:Object.freeze((outcome.diagnostics??[]).slice(0,limits.maximumDiagnostics)),digests:Object.freeze(Object.fromEntries(listed.filter(file=>outcome.digests?.[file]!==undefined).map(file=>[file,outcome.digests![file]!]))),reason:""});}
 return Object.freeze({lane,status:outcome.status,atMs,sinceMs:atMs,agent,files:Object.freeze([]),diagnostics:Object.freeze([]),digests:Object.freeze({}),reason:outcome.status==="unchecked"?(outcome.reason??"").slice(0,limits.maximumMessageCharacters):""});
}

/** 🩼 Folds one lane check into the record of an origin: lanes in name order, the record broken while a lane that is not stale is broken, else unchecked while a lane is, else ok.
 * @see ./🧪️tests/🟦️.ts */
export function foldEditHealthV1(previous:EditHealthRecordV1|undefined,origin:string,lane:EditLaneV1,outcome:EditOutcomeV1,agent:string,atMs:number,limits:EditHealthPolicyV1=policy):EditHealthRecordV1{
 const next=foldEditLaneV1(previous?.lanes.find(row=>row.lane===lane),lane,outcome,agent,atMs,limits),lanes=[...(previous?.lanes??[]).filter(row=>row.lane!==lane),next].sort((left,right)=>left.lane<right.lane?-1:1);
 const live=(row:EditLaneHealthV1):boolean=>atMs-row.atMs<=limits.staleMilliseconds,status:EditStatusV1=lanes.some(row=>row.status==="broken"&&live(row))?"broken":lanes.some(row=>row.status!=="ok")?"unchecked":"ok";
 return Object.freeze({version:1,origin,atMs,status,lanes:Object.freeze(lanes)});
}

/** 🪠 The broken lanes of all records that a peer must know before it starts a long build or a landing: only lanes younger than `staleMilliseconds` count (an editor that left stops blocking), oldest break first.
 * @see ./🧪️tests/🟦️.ts */
export function editHealthDeferralV1(records:readonly EditHealthRecordV1[],nowMs:number,limits:EditHealthPolicyV1=policy):readonly EditDeferralRowV1[]{
 const rows:EditDeferralRowV1[]=[];
 for(const record of records)for(const row of record.lanes)if(row.status==="broken"&&nowMs-row.atMs<=limits.staleMilliseconds)rows.push({origin:record.origin,agent:row.agent,lane:row.lane,files:row.files,sinceMs:row.sinceMs,ageMs:nowMs-row.sinceMs});
 return Object.freeze(rows.sort((left,right)=>left.sinceMs-right.sinceMs||(left.origin<right.origin?-1:left.origin>right.origin?1:0)||(left.lane<right.lane?-1:1)));
}

/** 🧴 One message in both languages joined by ` / ` (the daemon assumes no language). */
export function editHealthTextV1(key:string,values:Readonly<Record<string,string|number>>,languages:readonly string[]=["en","de"]):string{
 return languages.map(language=>handleTextV1(EDIT_HEALTH_TEXTS_V1,key,language,values)).join(" / ");
}

const listed=(files:readonly string[]):string=>files.slice(0,3).join(", ")+(files.length>3?` +${files.length-3}`:"");

/** 🧾️ The sentence that names a deferring row. */
export function editHealthDeferralTextV1(row:EditDeferralRowV1,languages?:readonly string[]):string{
 return editHealthTextV1("defer.broken",{agent:row.agent,origin:row.origin,count:row.files.length,lane:row.lane,seconds:Math.round(row.ageMs/1000),files:listed(row.files)},languages);
}

const OWN=/^[a-z0-9][a-z0-9-]{0,39}$/u,asLane=(value:unknown):value is EditLaneV1=>typeof value==="string"&&(LANES as readonly string[]).includes(value),asStatus=(value:unknown):value is EditStatusV1=>typeof value==="string"&&(policy.statuses as readonly string[]).includes(value);
const count=(value:unknown):value is number=>typeof value==="number"&&Number.isSafeInteger(value)&&value>=0;
const diagnosticOf=(value:unknown):value is EditDiagnosticV1=>typeof value==="object"&&value!==null&&typeof(value as EditDiagnosticV1).file==="string"&&count((value as EditDiagnosticV1).line)&&typeof(value as EditDiagnosticV1).code==="string"&&typeof(value as EditDiagnosticV1).message==="string";
const digestsOf=(value:unknown):value is EditDigestsV1=>typeof value==="object"&&value!==null&&!Array.isArray(value)&&Object.keys(value).length<=policy.maximumFiles&&Object.values(value).every(digest=>typeof digest==="string"&&/^[0-9a-f]{64}$/u.test(digest));
const laneOf=(value:unknown):value is EditLaneHealthV1=>{
 if(typeof value!=="object"||value===null)return false;
 const row=value as EditLaneHealthV1;
 return asLane(row.lane)&&asStatus(row.status)&&count(row.atMs)&&count(row.sinceMs)&&typeof row.agent==="string"&&Array.isArray(row.files)&&row.files.length<=policy.maximumFiles&&row.files.every(file=>typeof file==="string")&&Array.isArray(row.diagnostics)&&row.diagnostics.length<=policy.maximumDiagnostics&&row.diagnostics.every(diagnosticOf)&&(row.digests===undefined||digestsOf(row.digests))&&typeof row.reason==="string";
};

/** 👀️ Reads one record from its text; `undefined` when it is torn or not of the closed shape. */
export function parseEditHealthRecordV1(text:string):EditHealthRecordV1|undefined{
 try{
  const value=JSON.parse(text) as EditHealthRecordV1;
  if(typeof value!=="object"||value===null||value.version!==1||typeof value.origin!=="string"||!OWN.test(value.origin)||!count(value.atMs)||!asStatus(value.status)||!Array.isArray(value.lanes)||value.lanes.length>LANES.length||!value.lanes.every(laneOf))return undefined;
  return value;
 }catch{return undefined;}
}

/** ✍️ States the record of an origin in the store (tmp + fsync + rename, readers treat a missing file as not yet written). */
export async function writeEditHealthV1(storeRoot:string,record:EditHealthRecordV1,limits:EditHealthPolicyV1=policy):Promise<void>{
 await replaceOriginFileV1(storeRoot,record.origin,limits.recordName,JSON.stringify(record));
}

/** 🔎️ Reads the records of every origin of the store, sixteen at a time; a record that names another origin than its folder, a torn one and a missing one are skipped. */
export async function readEditHealthV1(storeRoot:string,limits:EditHealthPolicyV1=policy,gate:Pick<StoreGateV1,"settle">=storeGateV1):Promise<readonly EditHealthRecordV1[]>{
 if(await gate.settle(storeRoot)!=="ok")return [];
 const origins=await listOriginsV1(storeRoot),directory=storePathsV1(storeRoot).origins,found:EditHealthRecordV1[]=[];
 for(let index=0;index<origins.length;index+=16)await Promise.all(origins.slice(index,index+16).map(async origin=>{
  try{const record=parseEditHealthRecordV1(await readFile(join(directory,origin,limits.recordName),"utf8"));if(record!==undefined&&record.origin===origin)found.push(record);}catch{}
 }));
 return found.sort((left,right)=>left.origin<right.origin?-1:1);
}

/** ⏱️ How long until the failing files of every live broken lane have been quiet for `settleMilliseconds`: the last write of a file is `written(file)` (modification or change time, whichever is later), or the moment its lane broke when the file is gone or unknown; a write in the future counts as now; a list as long as the cap of the record may be truncated, so the last check of the lane counts as a write too; `0` means nobody is editing the broken tree (waiting longer cannot help), the largest remaining time of all lanes otherwise.
 * @see ./🧬️schema/🔣️.json `Settlement`
 * @see ./🧪️tests/🪟️settle.ts */
export function editHealthQuietInV1(records:readonly EditHealthRecordV1[],nowMs:number,written:(file:string)=>number|undefined,limits:EditHealthPolicyV1=policy):number{
 let quiet=0;
 for(const record of records)for(const lane of record.lanes){
  if(lane.status!=="broken"||nowMs-lane.atMs>limits.staleMilliseconds)continue;
  const last=Math.min(nowMs,Math.max(lane.sinceMs,lane.files.length>=limits.maximumFiles?lane.atMs:0,...lane.files.map(file=>written(file)??lane.sinceMs)));
  quiet=Math.max(quiet,last+limits.settleMilliseconds-nowMs);
 }
 return Math.max(0,quiet);
}

/** ⛑ Lets a peer wait before it starts a long build or a landing on a tree that a record states as broken: it polls every `pollMilliseconds` for at most `maximumWaitMilliseconds` and then goes on (local-first: an unreadable store, a cancel or the end of the wait never stop the caller for good), saying why once in both languages.
 * @see ./🧪️tests/🟦️.ts */
export async function awaitHealthyTreeV1(input:Readonly<{read:()=>Promise<readonly EditHealthRecordV1[]>;now:()=>number;sleep:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;say:(line:string)=>void;signal?:AbortSignal;languages?:readonly string[];limits?:EditHealthPolicyV1;written?:(file:string)=>number|undefined}>):Promise<"healthy"|"settled"|"gave-up"|"cancelled">{
 if(input.signal?.aborted)return"cancelled";
 const limits=input.limits??policy,begin=input.now(),timer=new AbortController();
 const cancelled=Promise.withResolvers<"cancelled">(),onAbort=()=>cancelled.resolve("cancelled");
 const expired=sleepV1(limits.maximumWaitMilliseconds,"gave-up" as const,{signal:timer.signal}).catch(()=>"gave-up" as const);
 const boundary=Promise.race([cancelled.promise,expired]);
 const wait=new AbortController(),release=followAbort(wait,input.signal),signal=wait.signal;
 const finish=(reason:"gave-up"|"cancelled")=>{
  if(reason==="gave-up")input.say(editHealthTextV1("defer.gaveup",{seconds:Math.round((input.now()-begin)/1000)},input.languages));
  return reason;
 };
 input.signal?.addEventListener("abort",onAbort,{once:true});
 try{
  let announced=false;
  for(;;){
   let records:readonly EditHealthRecordV1[]|"gave-up"|"cancelled";
   try{records=await Promise.race([input.read(),boundary]);}catch{return input.signal?.aborted?"cancelled":"healthy";}
   if(typeof records==="string")return finish(records);
   const now=input.now(),rows=editHealthDeferralV1(records,now,limits);
   if(rows.length===0)return"healthy";
   const quiet=input.written===undefined?undefined:editHealthQuietInV1(records,now,input.written,limits);
   if(quiet===0){const first=rows[0]!;input.say(editHealthTextV1("defer.settled",{origin:first.origin,files:listed(first.files),seconds:Math.round(limits.settleMilliseconds/1000)},input.languages));return"settled";}
   const remaining=limits.maximumWaitMilliseconds-(now-begin);
   if(remaining<=0)return finish("gave-up");
   if(!announced){
    announced=true;for(const row of rows.slice(0,3))input.say(editHealthTextV1("wait.broken",{origin:row.origin,files:listed(row.files),agent:row.agent},input.languages));
    input.say(quiet===undefined?editHealthTextV1("defer.waiting",{seconds:Math.round(limits.maximumWaitMilliseconds/1000)},input.languages):editHealthTextV1("defer.settling",{seconds:Math.ceil(Math.min(quiet,remaining)/1000),files:listed(rows[0]!.files),age:Math.round((limits.settleMilliseconds-quiet)/1000)},input.languages));
   }
   try{
    const waited=await Promise.race([input.sleep(Math.min(limits.pollMilliseconds,remaining,quiet??limits.pollMilliseconds),signal),boundary]);
    if(waited!==undefined)return finish(waited);
   }catch(error){if(!input.signal?.aborted)throw error;}
   if(input.signal?.aborted)return"cancelled";
  }
 }finally{
  input.signal?.removeEventListener("abort",onAbort);
  release();wait.abort();timer.abort();
 }
}

/** 🔏️ The SHA-256 of the bytes each existing file has now, keyed by its checkout-relative path, in path order; a file that cannot be read has no entry, so a report never binds bytes that were not seen.
 * @see ./⏳️wait/🟦️.ts */
export async function editHealthDigestsV1(root:string,files:readonly string[]):Promise<EditDigestsV1>{
 const found:Record<string,string>={};
 await Promise.all(files.map(async file=>{try{found[file]=createHash("sha256").update(await readFile(join(root,file))).digest("hex");}catch{}}));
 return Object.freeze(Object.fromEntries(Object.entries(found).sort(([left],[right])=>left<right?-1:1)));
}

const messageOf=(error:unknown):string=>error instanceof Error?error.message:String(error);

/** 🦺 The checker of one replica: `note` takes the paths of a publication and returns at once; a burst is coalesced for `debounceMilliseconds` and checked once per lane, never twice within the lane's minimum gap, one lane after the other, under the capacity grant of the host when there is one. The files that failed before are checked again with the new ones, so only a clean check clears them; while a lane is broken it is checked again every `heartbeatMilliseconds`, which keeps its record young. The result is folded, published, and said once per change (broken, recovered) in both languages, naming the editors. Nothing here ever waits for the replica, throws into it or holds an edit back.
 * @see ./🧪️tests/🟦️.ts */
export function createEditHealthCheckerV1(input:Readonly<{origin:string;ports:EditHealthPortsV1;limits?:EditHealthPolicyV1}>):EditHealthCheckerV1{
 const limits=input.limits??policy,ports=input.ports,controller=new AbortController();
 const pending=new Map<EditLaneV1,Set<string>>(),burst=new Set<EditLaneV1>(),recheck=new Set<EditLaneV1>(),lastRun=new Map<EditLaneV1,number>();
 let record:EditHealthRecordV1|undefined,cancel:(()=>void)|undefined,running:Promise<void>|undefined,closed=false,heartbeat=false;
 const wanted=(lane:EditLaneV1):boolean=>(pending.get(lane)?.size??0)>0||burst.has(lane)||recheck.has(lane);
 const gapLeft=(lane:EditLaneV1):number=>Math.max(0,(lastRun.get(lane)??-Infinity)+lanePolicyV1(lane,limits).minimumGapMilliseconds-ports.now());
 const schedule=():void=>{
  if(closed||running!==undefined)return;
  const waiting=LANES.filter(wanted);
  if(cancel!==undefined){if(!heartbeat||waiting.length===0)return;cancel();cancel=undefined;}
  let delay:number;
  if(waiting.length>0){delay=Math.max(limits.debounceMilliseconds,Math.min(...waiting.map(gapLeft)));heartbeat=false;}
  else if(record?.lanes.some(row=>row.status==="broken")===true){delay=limits.heartbeatMilliseconds;heartbeat=true;}
  else return;
  cancel=ports.after(delay,()=>{cancel=undefined;start();});
 };
 const announce=(before:EditLaneHealthV1|undefined,after:EditLaneHealthV1):void=>{
  if(after.status==="broken"&&(before?.status!=="broken"||before.files.join("\n")!==after.files.join("\n"))){
   const first=after.diagnostics[0];
   ports.say({event:"edit-health",reason:"broken",stage:after.lane,path:after.files[0]??"",winner:after.agent,origin:input.origin,count:after.files.length,message:editHealthTextV1("notice.broken",{lane:after.lane,count:after.files.length,files:listed(after.files),code:first?.code??"-",file:first?.file??after.files[0]??"-",line:first?.line??0,message:first?.message??"-"})});
  }else if(after.status==="ok"&&before?.status==="broken"){
   ports.say({event:"edit-health",reason:"recovered",stage:after.lane,path:"",winner:after.agent,origin:input.origin,count:0,message:editHealthTextV1("notice.recovered",{lane:after.lane})});
  }
 };
 const editorsOf=(files:readonly string[]):string=>{try{return[...new Set(ports.editors(files))].sort().join(", ");}catch{return"";}};
 const cycle=async():Promise<void>=>{
  for(const lane of LANES){
   if(closed||!wanted(lane)||gapLeft(lane)>0)continue;
   const fresh=pending.get(lane)??new Set<string>(),before=record?.lanes.find(row=>row.lane===lane);
   const overflow:EditOutcomeV1={status:"unchecked",files:[],reason:"burst"};
   const burstHit=burst.delete(lane);
   pending.delete(lane);recheck.delete(lane);
   const editor=()=>(fresh.size>0?editorsOf([...fresh].sort()):"")||before?.agent||"unknown";
   let agent=before?.agent??"unknown";
   const run=async(environment?:NodeJS.ProcessEnv):Promise<EditOutcomeV1>=>{
    for(const file of pending.get(lane)??[])fresh.add(file);
    pending.delete(lane);
    agent=editor();
    if(burst.delete(lane)||fresh.size>limits.maximumPaths)return overflow;
    const files=[...new Set([...fresh,...before?.status==="broken"?before.files:[]])].sort();
    return ports.check(lane,files,controller.signal,environment);
   };
   let outcome:EditOutcomeV1;
   try{
    if(burstHit){agent=editor();outcome=overflow;}
    else outcome=ports.grant===undefined?await run():await ports.grant(`edit-health ${lane}`,run,controller.signal);
   }catch(error){
    if(controller.signal.aborted)return;
    if(lane==="rust"&&(error as {code?:unknown}|null)?.code==="capacity-wait-expired"&&!burst.has(lane)){
     const queued=pending.get(lane)??new Set<string>();for(const file of fresh)queued.add(file);
     if(queued.size>limits.maximumPaths){queued.clear();burst.add(lane);}else if(queued.size)pending.set(lane,queued);
    }
    agent=editor();
    outcome={status:"unchecked",files:[],reason:messageOf(error).slice(0,limits.maximumMessageCharacters)};
   }
   if(controller.signal.aborted)return;
   if(outcome.status==="broken"){try{outcome={...outcome,digests:await ports.digest([...new Set(outcome.files)].sort().slice(0,limits.maximumFiles))};}catch{}}
   if(controller.signal.aborted)return;
   lastRun.set(lane,ports.now());
   record=foldEditHealthV1(record,input.origin,lane,outcome,agent,ports.now(),limits);
   announce(before,record.lanes.find(row=>row.lane===lane)!);
   try{await ports.publish(record);}catch{}
  }
 };
 const start=():void=>{
  if(closed)return;
  if(heartbeat){heartbeat=false;for(const row of record?.lanes??[])if(row.status==="broken")recheck.add(row.lane);}
  running=cycle().catch(()=>{}).finally(()=>{running=undefined;schedule();});
 };
 return Object.freeze({
  note(paths:readonly string[]):number{
   if(closed||paths.length===0)return 0;
   let total=0;
   for(const [lane,files] of editBatchV1(paths,limits,lane=>burst.add(lane))){
    const set=pending.get(lane)??new Set<string>();
    pending.set(lane,set);
    for(const file of files){set.add(file);total++;}
    if(set.size>limits.maximumPaths){set.clear();burst.add(lane);}
   }
   if(total>0)schedule();
   return total;
  },
  async settled():Promise<void>{while(running!==undefined)await running;},
  record:()=>record,
  async close():Promise<void>{closed=true;cancel?.();cancel=undefined;controller.abort();await running;}
 });
}

/** 🚑 The runtime of one replica: the checker with the real ports (loaded only when the first edit of a publication arrives, so a replica that never publishes a source file never loads a compiler adapter) or with the ports a test hands in.
 * @see ./🧪️tests/🟦️.ts */
export function createEditHealthRuntimeV1(input:Readonly<{worktree:string;storeRoot:string;originId:string;options:EditHealthOptionsV1;say:(event:EditHealthEventV1)=>void}>):EditHealthRuntimeV1{
 let checker:Promise<EditHealthCheckerV1>|undefined;
 const built=():Promise<EditHealthCheckerV1>=>checker??=(async()=>{
  const ports=typeof input.options==="object"?input.options:(await import("./🔌️adapters/🟦️.ts")).createEditHealthPortsV1({worktree:input.worktree,storeRoot:input.storeRoot,originId:input.originId,say:input.say});
  return createEditHealthCheckerV1({origin:input.originId,ports});
 })();
 return Object.freeze({
  note(paths:readonly string[]):void{if(paths.some(path=>editLaneOfV1(path)!==undefined))built().then(checker=>{checker.note(paths);},()=>{});},
  async close():Promise<void>{if(checker!==undefined)await(await checker.catch(()=>undefined))?.close();}
 });
}

/** 🧯 `edit-health` of the replica script: prints which machine left which files of which lane failing and who edited them (`--own`: only this machine, read from its local file, which works while the store stalls; `--json`: the records; `--wait S`: wait up to S seconds for the tree to check clean first), and ends with 1 while a broken tree is stated, so a long build or a landing can ask before it starts.
 * @see ./🧪️tests/🟦️.ts */
export async function editHealthCommandV1(input:Readonly<{worktree:string;storeRoot:string;originId:string;languages:readonly string[];json:boolean;own:boolean;waitSeconds?:number;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;write:(line:string)=>void;signal?:AbortSignal}>):Promise<number>{
 const now=input.now??Date.now,sleep=input.sleep??(async(milliseconds:number,signal?:AbortSignal):Promise<void>=>{try{await sleepV1(milliseconds,undefined,signal===undefined?{}:{signal});}catch{}});
 const read=async():Promise<readonly EditHealthRecordV1[]>=>{
  if(!input.own)return readEditHealthV1(input.storeRoot);
  try{const record=parseEditHealthRecordV1(await readFile(join(input.worktree,".cache","f",policy.localName),"utf8"));return record===undefined?[]:[record];}catch{return[];}
 };
 if(input.waitSeconds!==undefined&&input.waitSeconds>0)await awaitHealthyTreeV1({read,now,sleep,say:input.write,limits:{...policy,maximumWaitMilliseconds:Math.min(input.waitSeconds*1000,policy.maximumWaitMilliseconds)},...input.signal===undefined?{}:{signal:input.signal}});
 const records=await read(),rows=editHealthDeferralV1(records,now());
 if(input.json)input.write(JSON.stringify(records));
 else{
  for(const row of rows)input.write(editHealthDeferralTextV1(row,input.languages));
  for(const record of records)for(const lane of record.lanes)if(lane.status==="unchecked"&&now()-lane.atMs<=policy.staleMilliseconds)input.write(editHealthTextV1("report.unchecked",{origin:record.origin,lane:lane.lane,reason:lane.reason===""?"-":lane.reason},input.languages));
  if(rows.length===0)input.write(editHealthTextV1("report.clean",{},input.languages));
 }
 return rows.length===0?0:1;
}

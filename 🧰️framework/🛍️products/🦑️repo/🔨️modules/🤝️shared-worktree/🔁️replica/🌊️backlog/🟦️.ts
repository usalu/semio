import {readFile,readdir,stat} from "node:fs/promises";
import {join} from "node:path";
import {WATCH_POLICY_V1,backlogReportV1,classifyPathV1,toolOutputFindingsV1,type PathActivityV1,type WatchPolicyV1} from "../../../../../../🔨️modules/📁️filesystem/👁️watch-policy/🟦️.ts";
import {listOriginsV1,readEventSpansV1,readFlatHeadsV1,storePathsV1,type FleetCursorV1,type FleetHeadV1} from "../../📒️journal/🟦️.ts";
import {estimateEventsBehindV1,readHoldersV1} from "../../🗜️compaction/🟦️.ts";
import {readTopologyV1} from "../../🗺️topology/🟦️.ts";

/** 🌊️ What the store says about how far each machine is behind and what fills the journal: the events behind per attested origin and the paths of the events the worst one still has to read. */
export type BacklogReadV1=Readonly<{behind:readonly Readonly<{origin:string;events:number}>[];tail:readonly string[]}>;

export type BacklogRangeV1=Readonly<{origin:string;start:FleetCursorV1;head:FleetHeadV1}>;

/** 📡️ Admits journal ranges from the flat heads and the worst cursor of an origin that still reads the journal: the holders of the compaction (`readHoldersV1`, fresh within the `replica.compaction.staleHours` of the topology: a fresh attestation with synchronisation on), so an origin that left the fleet (retired, or silent for longer than `staleHours`, such as a machine that is off the roster and offline) has no backlog to report, exactly as it holds no journal segment back from the retirement of the compaction; it resumes from the newest snapshot when it returns. */
export async function readBacklogPlanV1(storeRoot:string,signal?:AbortSignal,policy:WatchPolicyV1=WATCH_POLICY_V1,now:number=Date.now()):Promise<Readonly<{behind:BacklogReadV1["behind"];ranges:readonly BacklogRangeV1[]}>>{
 const [read,heads]=await Promise.all([readHoldersV1(storeRoot,now,readTopologyV1().replica.compaction.staleHours*3_600_000,signal),readFlatHeadsV1(storeRoot)]);
 const holders=read.holders,behind=Object.entries(holders).map(([origin,cursors])=>({origin,events:estimateEventsBehindV1(cursors,heads,origin)})).sort((left,right)=>right.events-left.events||left.origin.localeCompare(right.origin)),worst=behind[0];
 if(worst===undefined||worst.events<=policy.backlog.maximumBehindEvents)return {behind,ranges:[]};
 const cursors=holders[worst.origin]!;
 return {behind,ranges:[...heads].flatMap(([origin,head])=>origin===worst.origin?[]:[{origin,head,start:cursors[origin]??{segment:0,bytes:0}}])};
}

/** 🕳️ Whether a read failed because the segment is gone: the compaction removed it behind a cursor that has not moved on, so it holds no events to sample. */
const segmentGoneV1=(error:unknown):boolean=>{const code=(error as {code?:string}).code;return code==="ENOENT"||code==="ENOTDIR";};

/** 📚️ Reads the bounded published journal tail in source order. */
export async function readBacklogV1(storeRoot:string,signal?:AbortSignal,policy:WatchPolicyV1=WATCH_POLICY_V1,now:number=Date.now()):Promise<BacklogReadV1>{
 const {behind,ranges}=await readBacklogPlanV1(storeRoot,signal,policy,now),tail:string[]=[];
 for(const {origin,start,head} of ranges){
  signal?.throwIfAborted();
  const remaining=policy.backlog.tailEvents-tail.length;
  if(remaining<=0)break;
  const read=await readEventSpansV1(storeRoot,origin,start,undefined,head,remaining,signal).catch(error=>{if(segmentGoneV1(error))return undefined;throw error;});
  for(const event of read?.events??[])tail.push(event.path);
 }
 return {behind,tail};
}

export type TicketActivityObservationV1=Readonly<{path:string;at:number;bytes?:number}>;
type ActivityRows=Map<string,{bytes:number;rewrites:number;at:number}>;

function noteTicketActivity(rows:ActivityRows,event:TicketActivityObservationV1):void{
 if(classifyPathV1(event.path)!=="ticket-input")return;
 const row=rows.get(event.path);
 if(row===undefined)rows.set(event.path,{bytes:event.bytes??0,rewrites:1,at:event.at});
 else{row.rewrites+=1;if(event.at>=row.at){row.at=event.at;row.bytes=event.bytes??row.bytes;}}
}

function activityRows(rows:ActivityRows):readonly PathActivityV1[]{
 return [...rows].map(([path,row])=>({path,bytes:row.bytes,rewrites:row.rewrites}));
}

/** 🧮️ Applies the same ticket activity fold to the physical observations delivered by the native reader. */
export function ticketActivityOfV1(observations:Iterable<TicketActivityObservationV1>):readonly PathActivityV1[]{
 const rows:ActivityRows=new Map();
 for(const event of observations)noteTicketActivity(rows,event);
 return activityRows(rows);
}

/** 🧮️ Counts per ticket input path how often the journal published it since `sinceMs` and how large its newest content is (the rows a tool-output finding is made from). Reads the segments modified since `sinceMs` of every origin; `progress` reports origins done of total and the signal cancels between segments. */
export async function readTicketActivityV1(storeRoot:string,sinceMs:number,signal?:AbortSignal,progress?:(done:number,total:number)=>void):Promise<readonly PathActivityV1[]>{
 signal?.throwIfAborted();
 const origins=await listOriginsV1(storeRoot),rows:ActivityRows=new Map();
 let done=0;
 for(const origin of origins){
  const directory=join(storePathsV1(storeRoot).origins,origin,"segments");
  for(const name of (await readdir(directory).catch(()=>[] as string[])).filter(item=>/^[0-9]{12}\.jsonl$/u.test(item)).sort()){
   signal?.throwIfAborted();
   if(((await stat(join(directory,name)).catch(()=>undefined))?.mtimeMs??0)<sinceMs)continue;
   for(const line of (await readFile(join(directory,name),"utf8").catch(()=>"")).split("\n")){
    if(line==="")continue;
    let event:{hlc?:string;operation?:string;path?:string;bytes?:number};
    try{event=JSON.parse(line);}catch{continue;}
    if(event===null||typeof event!=="object")continue;
    const at=typeof event.hlc==="string"?Number(event.hlc.slice(0,13)):NaN;
    if(event.operation!=="put"||typeof event.path!=="string"||!(at>=sinceMs))continue;
    noteTicketActivity(rows,{path:event.path,at,bytes:event.bytes});
   }
  }
  progress?.(++done,origins.length);
 }
 return activityRows(rows);
}

/** 🩻️ What `repo fleet status` and `repo doctor` show: the origins over the declared bound, each with the busiest source of the events it still has to read, and the ticket files that look like tool output with size and rewrite count (`hours` is the look-back of the count). Empty lists when nothing is over. */
export type BacklogFactsV1=Readonly<{over:readonly Readonly<{origin:string;events:number;bound:number;source:string;share:number}>[];toolOutput:readonly Readonly<{path:string;bytes:number;rewrites:number;hours:number}>[]}>;

/** 📋️ Reads the store once for both reports: the backlog of every attested origin and the ticket activity of the look-back, reduced by the policy to the facts above. Read-only, cancellable between sources. */
export async function readBacklogFactsV1(storeRoot:string,now:number,signal?:AbortSignal,policy:WatchPolicyV1=WATCH_POLICY_V1):Promise<BacklogFactsV1>{
 const hours=policy.toolOutput.lookbackHours;
 const [read,activity]=await Promise.all([readBacklogV1(storeRoot,signal,policy,now),readTicketActivityV1(storeRoot,now-hours*3_600_000,signal)]);
 return backlogFactsOfV1(read,activity,policy);
}

/** 🧾️ Applies the authored backlog thresholds and finding order to the observations collected so far. */
export function backlogFactsOfV1(read:BacklogReadV1|undefined,activity:readonly PathActivityV1[],policy:WatchPolicyV1=WATCH_POLICY_V1):BacklogFactsV1{
 const hours=policy.toolOutput.lookbackHours,report=backlogReportV1(read?.behind??[],read?.tail??[],policy),top=report.top[0];
 const findings=toolOutputFindingsV1(activity,policy);
 return Object.freeze({over:report.over.map(row=>({origin:row.origin,events:row.events,bound:row.bound,source:top?.source??"-",share:top?.share??0})),toolOutput:findings.map(row=>({path:row.path,bytes:row.bytes,rewrites:row.rewrites,hours}))});
}

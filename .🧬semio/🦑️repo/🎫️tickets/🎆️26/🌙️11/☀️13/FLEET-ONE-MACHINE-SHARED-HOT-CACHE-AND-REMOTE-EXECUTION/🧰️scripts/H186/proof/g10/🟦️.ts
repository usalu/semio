import {readFile,readdir,stat} from "node:fs/promises";
import {join} from "node:path";
import {WATCH_POLICY_V1,classifyPathV1,type PathActivityV1,type WatchPolicyV1} from "../g1/🟦️.ts";
import {listOriginsV1,readEventsV1,readFlatHeadsV1,storePathsV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
import {estimateEventsBehindV1} from "../g22/🟦️.ts";
import {readAttestationsV1} from "../g25/🟦️.ts";

/** 🌊️ What the store says about how far each machine is behind and what fills the journal: the events behind per attested origin and the paths of the events the worst one still has to read. */
export type BacklogReadV1=Readonly<{behind:readonly Readonly<{origin:string;events:number}>[];tail:readonly string[]}>;

/** 📡️ Reads the backlog of every attested origin from the attestations and the heads of the store (an estimate from segment capacity and head sizes, no journal is scanned for the counts) and, when the worst origin is over the policy bound, the paths of the events it still has to read, at most `tailEvents`. Read-only; the signal cancels between sources. */
export async function readBacklogV1(storeRoot:string,signal?:AbortSignal,policy:WatchPolicyV1=WATCH_POLICY_V1):Promise<BacklogReadV1>{
 const [attestations,heads]=await Promise.all([readAttestationsV1(storeRoot,signal),readFlatHeadsV1(storeRoot)]);
 const behind=Object.entries(attestations).map(([origin,attestation])=>({origin,events:estimateEventsBehindV1(attestation.cursors,heads,origin)})).sort((left,right)=>right.events-left.events||left.origin.localeCompare(right.origin)),worst=behind[0];
 if(worst===undefined||worst.events<=policy.backlog.maximumBehindEvents)return {behind,tail:[]};
 const cursors=attestations[worst.origin]!.cursors,tail:string[]=[];
 for(const source of heads.keys()){
  signal?.throwIfAborted();
  if(source===worst.origin)continue;
  for(const event of (await readEventsV1(storeRoot,source,cursors[source])).events){if(tail.length>=policy.backlog.tailEvents)break;tail.push(event.path);}
 }
 return {behind,tail};
}

/** 🧮️ Counts per ticket input path how often the journal published it since `sinceMs` and how large its newest content is (the rows a tool-output finding is made from). Reads the segments modified since `sinceMs` of every origin; `progress` reports origins done of total and the signal cancels between segments. */
export async function readTicketActivityV1(storeRoot:string,sinceMs:number,signal?:AbortSignal,progress?:(done:number,total:number)=>void):Promise<readonly PathActivityV1[]>{
 const origins=await listOriginsV1(storeRoot),rows=new Map<string,{bytes:number;rewrites:number;at:number}>();
 let done=0;
 for(const origin of origins){
  const directory=join(storePathsV1(storeRoot).origins,origin,"segments");
  for(const name of (await readdir(directory).catch(()=>[] as string[])).filter(item=>/^[0-9]{12}\.jsonl$/u.test(item))){
   signal?.throwIfAborted();
   if(((await stat(join(directory,name)).catch(()=>undefined))?.mtimeMs??0)<sinceMs)continue;
   for(const line of (await readFile(join(directory,name),"utf8").catch(()=>"")).split("\n")){
    if(line==="")continue;
    let event:{hlc?:string;operation?:string;path?:string;bytes?:number};
    try{event=JSON.parse(line);}catch{continue;}
    const at=Number(event.hlc?.slice(0,13));
    if(event.operation!=="put"||typeof event.path!=="string"||!(at>=sinceMs)||classifyPathV1(event.path)!=="ticket-input")continue;
    const row=rows.get(event.path);
    if(row===undefined)rows.set(event.path,{bytes:event.bytes??0,rewrites:1,at});
    else{row.rewrites+=1;if(at>=row.at){row.at=at;row.bytes=event.bytes??row.bytes;}}
   }
  }
  progress?.(++done,origins.length);
 }
 return [...rows].map(([path,row])=>({path,bytes:row.bytes,rewrites:row.rewrites}));
}

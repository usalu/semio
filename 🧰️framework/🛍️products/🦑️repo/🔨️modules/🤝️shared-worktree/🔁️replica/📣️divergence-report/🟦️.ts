/** 📣️ The head divergence blocker reports of the replica: every divergence of the heads of a worker from the fleet (`headsFindingsV1` over the records `origins/<origin>/heads.json`) that lasts the bound becomes a fleet-scoped blocker of the blockers domain, one per worker and path, with both hlcs, their digests from the journal and the fix suggestion, reported next to the replica work through a deferred submission that never blocks or fails it. The coordinator judges every worker, every other machine only itself against the authority record.
 * @see ./🧬️schema/🔣️.json
 * @see ../../🎣️tiers/🪞️heads/🧬️schema/🔣️.json
 * @see ../📣️unpublished-report/🟦️.ts
 * @see ../🛟️supervisor/🟦️.ts */
import {readFile,stat} from "node:fs/promises";
import {Blockers,type ReportRequest} from "../../../🚧️blockers/🟦️.ts";
import {HEADS_POLICY_V1,headsFileV1,headsFindingsV1,headsRecordValidV1,headsResolveV1,type HeadsFindingRowV1,type HeadsFindingV1,type HeadsRecordV1} from "../../🎣️tiers/🪞️heads/🟨️.mjs";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.ReportPolicy.const,texts=policy.texts;
const fill=(text:string,values:Readonly<Record<string,string>>):string=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>values[key]??"");
const both=(row:Readonly<{en:string;de:string}>,values:Readonly<Record<string,string>>,own:Readonly<{en:Readonly<Record<string,string>>;de:Readonly<Record<string,string>>}>={en:{},de:{}}):string=>`${fill(row.en,{...values,...own.en})} / ${fill(row.de,{...values,...own.de})}`;
const iso=(hlc:string|null):string=>hlc===null?"-":`${hlc} (${new Date(Number(hlc.split("-")[0])).toISOString()})`;
export type DivergenceReportRequestV1=ReportRequest&Readonly<{area:string;evidence:string[]}>;

/** 🔑️ The identity of one report: the worker and the path with both hlcs (or the bucket set when no path was placed), so a repair or a new link ends it. */
export const divergenceKeyV1=(finding:HeadsFindingV1,row:HeadsFindingRowV1|undefined):string=>row===undefined?`${finding.worker}\0buckets\0${finding.buckets.join(",")}`:`${finding.worker}\0${row.path}\0${row.reference??"-"}\0${row.other??"-"}`;

/** 📮️ The fleet-scoped blocker report of one finding row (or of its bucket set without a path): the summary names worker and path, the detail both hlcs and digests in both languages, the evidence the two records of the store. */
export function divergenceRequestV1(finding:HeadsFindingV1,row:HeadsFindingRowV1|undefined,relation:string,digests:ReadonlyMap<string,Readonly<{sha256:string}>>):DivergenceReportRequestV1{
 const sha=(path:string,hlc:string|null):string=>hlc===null?"-":digests.get(`${path}\0${hlc}`)?.sha256.slice(0,12)??"?",common={worker:finding.worker,reference:finding.reference,against:finding.against,relation,buckets:finding.buckets.join(",")};
 const headline=row===undefined?both(texts.headlineBucket,common):both(texts.headline,{...common,path:row.path}),lines=(row===undefined?finding.paths:[row]).map(each=>{
  const bound=each.bound===null?{en:"",de:""}:each.bound==="reference"?texts.boundReference:texts.boundOther;
  return both(texts.line,{path:each.path,worker:finding.worker,other:iso(each.other),otherSha:sha(each.path,each.other),reference:iso(each.reference),referenceSha:sha(each.path,each.reference)},{en:{bound:bound.en},de:{bound:bound.de}});
 });
 return {agent:policy.agent,summary:row===undefined?fill(texts.summaryBucket,common):fill(texts.summary,{path:row.path,worker:finding.worker}),detail:[headline,...lines].join("\n"),category:policy.category,severity:policy.severity as ReportRequest["severity"],area:policy.area,suggestion:{summary:both(texts.suggestion,common),kind:policy.suggestionKind as "fix",scope:policy.scope as "fleet"},evidence:[`v1/origins/${finding.worker}/heads.json`,`v1/origins/${finding.reference}/heads.json`]} as DivergenceReportRequestV1;
}

/** 🔌️ The effects of one reporter: the records of the store, the resolution of heads to digests, the clock, the deferral of a report, its submission and the log line of a failure. */
export type DivergenceReportPortsV1=Readonly<{self:string;read():Promise<readonly HeadsRecordV1[]>;resolve(heads:readonly Readonly<{path:string;hlc:string}>[]):ReadonlyMap<string,Readonly<{sha256:string}>>;now():number;schedule(run:()=>void):void;submit(request:DivergenceReportRequestV1):unknown;say(line:string):void;authorities?:readonly string[]}>;

/** 📣️ A reporter whose `tick` judges the records and reports a divergence that lasted `persistMilliseconds` once per `repeatMilliseconds` while it lasts (at most `maximumReports` per tick); a divergence that ends is forgotten, so its return is a new fact. The coordinator judges every worker, every other machine only itself. The submission is deferred and a failure is only said. */
export function createDivergenceReporterV1(ports:DivergenceReportPortsV1):()=>Promise<void>{
 const seen=new Map<string,{first:number;reported:number|null}>(),authorities=ports.authorities??HEADS_POLICY_V1.authorityOrigins;
 let running=false;
 const failed=(error:unknown)=>{try{const reason=String((error as Error)?.message??error);ports.say(both(texts.failed,{reason}));}catch{}};
 return async()=>{
  if(running)return;
  running=true;
  try{
   const now=ports.now(),records=await ports.read(),coordinator=authorities.includes(ports.self),found=headsFindingsV1(records,now,authorities).filter(finding=>coordinator||finding.worker===ports.self&&finding.against==="authority");
   const live=new Set<string>(),due:Array<{finding:HeadsFindingV1;row:HeadsFindingRowV1|undefined;key:string}>=[];
   for(const finding of found)for(const row of finding.paths.length===0?[undefined]:finding.paths){
    const key=divergenceKeyV1(finding,row),state=seen.get(key)??{first:now,reported:null};
    live.add(key);seen.set(key,state);
    if(now-state.first>=HEADS_POLICY_V1.persistMilliseconds&&(state.reported===null||now-state.reported>=HEADS_POLICY_V1.repeatMilliseconds))due.push({finding,row,key});
   }
   for(const key of [...seen.keys()])if(!live.has(key))seen.delete(key);
   const batch=due.slice(0,HEADS_POLICY_V1.maximumReports);
   if(batch.length===0)return;
   const heads:Array<{path:string;hlc:string}>=[];
   for(const item of batch)for(const row of item.row===undefined?item.finding.paths:[item.row]){if(row.reference!==null)heads.push({path:row.path,hlc:row.reference});if(row.other!==null)heads.push({path:row.path,hlc:row.other});}
   const digests=ports.resolve(heads);
   for(const item of batch){
    seen.get(item.key)!.reported=now;
    const request=divergenceRequestV1(item.finding,item.row,item.finding.buckets.length>0?"equal":"ahead",digests);
    ports.schedule(()=>{try{const outcome=ports.submit(request);if(outcome instanceof Promise)outcome.catch(failed);}catch(error){failed(error);}});
   }
  }catch(error){failed(error);}finally{running=false;}
 };
}

/** 📖️ The valid records of the given origins of the store, read one by one without blocking the event loop (a share answers slowly); an unreadable, oversized or foreign file is skipped. */
export async function readHeadsRecordsV1(store:string,origins:readonly string[]):Promise<HeadsRecordV1[]>{
 const records:HeadsRecordV1[]=[];
 for(const origin of origins.slice(0,HEADS_POLICY_V1.maximumRecords)){
  try{
   const file=headsFileV1(store,origin);
   if((await stat(file)).size>HEADS_POLICY_V1.maximumBytes)continue;
   const value=JSON.parse(await readFile(file,"utf8")) as unknown;
   if(headsRecordValidV1(value,origin))records.push(value);
  }catch{}
 }
 return records;
}

/** 🏭️ The reporter of a running supervisor: the coordinator reads the records of every origin of the store, every other machine only the authority and its own record, and submits to the blockers of `root` for `origin` after the current turn of the event loop. */
export function createRealDivergenceReporterV1(input:Readonly<{root:string;origin:string;store:string;say(line:string):void;now?:()=>number}>):()=>Promise<void>{
 const coordinator=HEADS_POLICY_V1.authorityOrigins.includes(input.origin);
 return createDivergenceReporterV1({self:input.origin,say:input.say,now:input.now??(()=>Date.now()),resolve:heads=>headsResolveV1(input.store,heads),schedule:run=>{setImmediate(run);},submit:request=>new Blockers(input.root,input.origin).report({...request,evidence:[...request.evidence]}),read:async()=>{
  if(!coordinator)return readHeadsRecordsV1(input.store,[...HEADS_POLICY_V1.authorityOrigins,input.origin]);
  const {readdir}=await import("node:fs/promises"),names=(await readdir(`${input.store}/v1/origins`).catch(()=>[] as string[])).sort();
  return readHeadsRecordsV1(input.store,names);
 }});
}

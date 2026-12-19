/** 📣️ The stale-write blocker reports of the replica: every held stale write the engine kept in `.cache/f/lost/stale-writes.jsonl` becomes a fleet-scoped blocker of the blockers domain, folded per path (the summary names the path only, so every origin and every repetition of the same path is one blocker), reported next to the replica work through a deferred submission that never blocks or fails it.
 * @see ./🧬️schema/🔣️.json
 * @see ../../../🚧️blockers/🟦️.ts
 * @see ../🛟️supervisor/🟦️.ts */
import {closeSync,fstatSync,openSync,readSync} from "node:fs";
import {join} from "node:path";
import {Blockers,type ReportRequest} from "../../../🚧️blockers/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.ReportPolicy.const;
const fill=(text:string,values:Readonly<Record<string,string>>):string=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>values[key]??"");
const digest=/^(?:[0-9a-f]{64})?$/u;

/** 🧾️ One held stale write as the engine logs it. */
export type StaleWriteV1=Readonly<{version:1;path:string;loser:Readonly<{sha256:string;origin:string}>;head:Readonly<{sha256:string;origin:string}>;atMs:number}>;
export type StaleReportRequestV1=ReportRequest&Readonly<{area:string;evidence:string[]}>;

/** 🔎️ Whether a parsed line is a closed `StaleWrite` record. */
export function isStaleWriteV1(value:unknown):value is StaleWriteV1{
 const row=value as Partial<StaleWriteV1>|null;
 const side=(each:unknown)=>typeof each==="object"&&each!==null&&typeof (each as {origin?:unknown}).origin==="string"&&typeof (each as {sha256?:unknown}).sha256==="string"&&digest.test((each as {sha256:string}).sha256);
 return typeof row==="object"&&row!==null&&row.version===1&&typeof row.path==="string"&&row.path.length>0&&side(row.loser)&&side(row.head)&&Number.isSafeInteger(row.atMs)&&row.atMs!>=0;
}

/** 📜️ The records of a log text, oldest first; torn or foreign lines are skipped and at most `maximumRecords` of the newest remain. */
export function parseStaleWritesV1(text:string):StaleWriteV1[]{
 const rows:StaleWriteV1[]=[];
 for(const line of text.split("\n")){if(line==="")continue;try{const value=JSON.parse(line) as unknown;if(isStaleWriteV1(value))rows.push(value);}catch{}}
 return rows.slice(-policy.maximumRecords);
}

/** 🧮️ The records folded per path, in order of first appearance. */
export function foldStaleWritesV1(rows:readonly StaleWriteV1[]):Map<string,StaleWriteV1[]>{
 const folded=new Map<string,StaleWriteV1[]>();
 for(const row of rows){const held=folded.get(row.path)??[];held.push(row);folded.set(row.path,held);}
 return folded;
}

/** 🔑️ The identity of one record: what makes a repetition a new fact (loser and head digest with their origins). */
export const staleWriteKeyV1=(row:StaleWriteV1):string=>`${row.path}\n${row.loser.origin}:${row.loser.sha256}\n${row.head.origin}:${row.head.sha256}`;

/** 📮️ The fleet-scoped blocker report of one path with its held writes: the summary names the path only, the detail lists both origins and both digests of the newest `maximumDetailRecords` writes, the evidence is the log and the lost folder. */
export function staleWriteRequestV1(path:string,rows:readonly StaleWriteV1[]):StaleReportRequestV1{
 const log=policy.logPath,lost=policy.lostPath,texts=policy.texts;
 const lines=rows.slice(-policy.maximumDetailRecords).map(row=>{const values={atIso:new Date(row.atMs).toISOString(),loser:row.loser.sha256||"-",loserOrigin:row.loser.origin||"-",head:row.head.sha256||"-",headOrigin:row.head.origin||"-"};return `${fill(texts.line.en,values)} / ${fill(texts.line.de,values)}`;});
 const headline=`${fill(texts.headline.en,{path,lost})} / ${fill(texts.headline.de,{path,lost})}`;
 return {agent:policy.agent,summary:fill(texts.summary,{path}),detail:[headline,...lines].join("\n"),category:policy.category,severity:policy.severity as ReportRequest["severity"],area:policy.area,suggestion:{summary:`${fill(texts.suggestion.en,{log,lost})} / ${fill(texts.suggestion.de,{log,lost})}`,kind:policy.suggestionKind as "fix",scope:policy.scope as "fleet"},evidence:[log,`${lost}/`]} as StaleReportRequestV1;
}

/** 🔌️ The effects of one reporter: the records of the log, the deferral of a report, its submission and the log line of a failure. */
export type StaleReportPortsV1=Readonly<{read():readonly StaleWriteV1[];schedule(run:()=>void):void;submit(request:StaleReportRequestV1):unknown;say(line:string):void}>;

/** 📣️ A reporter whose `tick` folds the log per path and submits a path again only when a new fact (an unseen origin or digest pair) arrived since its last report; the submission is deferred and a failure is only said. */
export function createStaleWriteReporterV1(ports:StaleReportPortsV1):()=>void{
 const reported=new Set<string>();
 const failed=(error:unknown)=>{try{const reason=String((error as Error)?.message??error);ports.say(`${fill(policy.texts.failed.en,{reason})} / ${fill(policy.texts.failed.de,{reason})}`);}catch{}};
 return()=>{
  try{
   for(const [path,rows] of foldStaleWritesV1(ports.read())){
    const fresh=rows.filter(row=>!reported.has(staleWriteKeyV1(row)));
    if(fresh.length===0)continue;
    for(const row of fresh)reported.add(staleWriteKeyV1(row));
    const request=staleWriteRequestV1(path,rows);
    ports.schedule(()=>{try{const outcome=ports.submit(request);if(outcome instanceof Promise)outcome.catch(failed);}catch(error){failed(error);}});
   }
  }catch(error){failed(error);}
 };
}

/** 📖️ The newest `maximumLogBytes` of the log of the worktree `root`, from the first whole line on; unreadable or missing is empty. */
export function readStaleWriteLogV1(root:string):string{
 let handle:number|undefined;
 try{
  handle=openSync(join(root,...policy.logPath.split("/")),"r");
  const size=fstatSync(handle).size,start=Math.max(0,size-policy.maximumLogBytes),buffer=Buffer.alloc(size-start);
  readSync(handle,buffer,0,buffer.length,start);
  const text=buffer.toString("utf8");
  return start>0?text.slice(text.indexOf("\n")+1):text;
 }catch{return "";}finally{if(handle!==undefined)try{closeSync(handle);}catch{}}
}

/** 🏭️ The reporter of a running supervisor: reads the log of the worktree `root` and submits to the blockers of `root` for `origin` after the current turn of the event loop. */
export function createRealStaleWriteReporterV1(input:Readonly<{root:string;origin:string;say(line:string):void}>):()=>void{
 return createStaleWriteReporterV1({say:input.say,read:()=>parseStaleWritesV1(readStaleWriteLogV1(input.root)),schedule:run=>{setImmediate(run);},submit:request=>new Blockers(input.root,input.origin).report({...request,evidence:[...request.evidence]})});
}

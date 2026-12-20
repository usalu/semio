/** 📣️ The unpublished-edit blocker reports of the replica: every newer local edit that stayed unpublished for the bound of the self-check (`.cache/f/unpublished-edits.jsonl`, written by the Rust and the TypeScript engine) becomes a fleet-scoped blocker of the blockers domain with a fix suggestion, folded per path (the summary names the path only), reported next to the replica work through a deferred submission that never blocks or fails it.
 * @see ./🧬️schema/🔣️.json
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `UnpublishedEditPolicy`
 * @see ../📣️stale-report/🟦️.ts
 * @see ../🛟️supervisor/🟦️.ts */
import {closeSync,fstatSync,openSync,readSync} from "node:fs";
import {join} from "node:path";
import {Blockers,type ReportRequest} from "../../../🚧️blockers/🟦️.ts";
import {UNPUBLISHED_EDIT_POLICY_V1} from "../../🎣️tiers/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.ReportPolicy.const;
const fill=(text:string,values:Readonly<Record<string,string>>):string=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>values[key]??"");
const digest=/^[0-9a-f]{64}$/u;

/** 🧾️ One unpublished edit as the engine logs it. */
export type UnpublishedEditV1=Readonly<{version:1;path:string;reason:"held-back"|"waiting-apply";local:Readonly<{sha256:string;mtimeMs:number}>;winner:Readonly<{sha256:string|null;origin:string;hlc:string}>|null;sinceMs:number;atMs:number}>;
export type UnpublishedReportRequestV1=ReportRequest&Readonly<{area:string;evidence:string[]}>;

/** 🔎️ Whether a parsed line is a closed `UnpublishedEdit` record. */
export function isUnpublishedEditV1(value:unknown):value is UnpublishedEditV1{
 const row=value as Partial<UnpublishedEditV1>|null,count=(each:unknown)=>Number.isSafeInteger(each)&&(each as number)>=0;
 const winner=row?.winner;
 return typeof row==="object"&&row!==null&&row.version===1&&typeof row.path==="string"&&row.path.length>0&&(row.reason==="held-back"||row.reason==="waiting-apply")&&typeof row.local==="object"&&row.local!==null&&digest.test(row.local.sha256)&&count(row.local.mtimeMs)&&(winner===null||(typeof winner==="object"&&winner!==undefined&&typeof winner.origin==="string"&&typeof winner.hlc==="string"&&(winner.sha256===null||digest.test(winner.sha256))))&&count(row.sinceMs)&&count(row.atMs);
}

/** 📜️ The records of a log text, oldest first; torn or foreign lines are skipped and at most `maximumRecords` of the newest remain. */
export function parseUnpublishedEditsV1(text:string):UnpublishedEditV1[]{
 const rows:UnpublishedEditV1[]=[];
 for(const line of text.split("\n")){if(line==="")continue;try{const value=JSON.parse(line) as unknown;if(isUnpublishedEditV1(value))rows.push(value);}catch{}}
 return rows.slice(-policy.maximumRecords);
}

/** 🧮️ The records folded per path, in order of first appearance. */
export function foldUnpublishedEditsV1(rows:readonly UnpublishedEditV1[]):Map<string,UnpublishedEditV1[]>{
 const folded=new Map<string,UnpublishedEditV1[]>();
 for(const row of rows){const held=folded.get(row.path)??[];held.push(row);folded.set(row.path,held);}
 return folded;
}

/** 🔑️ The identity of one record: what makes a repetition a new fact (the digest of the local content and the winner it differs from). */
export const unpublishedEditKeyV1=(row:UnpublishedEditV1):string=>`${row.path}\n${row.local.sha256}\n${row.winner?.sha256??"-"}`;

/** 📮️ The fleet-scoped blocker report of one path with its logged edits: the summary names the path only, the detail lists the newest `maximumDetailRecords` edits in both languages, the evidence is the log. */
export function unpublishedEditRequestV1(path:string,rows:readonly UnpublishedEditV1[]):UnpublishedReportRequestV1{
 const log=UNPUBLISHED_EDIT_POLICY_V1.logPath,texts=policy.texts,iso=(ms:number)=>new Date(ms).toISOString();
 const lines=rows.slice(-policy.maximumDetailRecords).map(row=>{const values={atIso:iso(row.atMs),mtimeIso:iso(row.local.mtimeMs),sinceIso:iso(row.sinceMs),local:row.local.sha256,reason:row.reason,winner:row.winner?.sha256??"-",winnerOrigin:row.winner?.origin??"-"};return `${fill(texts.line.en,values)} / ${fill(texts.line.de,values)}`;});
 const headline=`${fill(texts.headline.en,{path,log})} / ${fill(texts.headline.de,{path,log})}`;
 return {agent:policy.agent,summary:fill(texts.summary,{path}),detail:[headline,...lines].join("\n"),category:policy.category,severity:policy.severity as ReportRequest["severity"],area:policy.area,suggestion:{summary:`${fill(texts.suggestion.en,{log})} / ${fill(texts.suggestion.de,{log})}`,kind:policy.suggestionKind as "fix",scope:policy.scope as "fleet"},evidence:[log]} as UnpublishedReportRequestV1;
}

/** 🔌️ The effects of one reporter: the records of the log, the deferral of a report, its submission and the log line of a failure. */
export type UnpublishedReportPortsV1=Readonly<{read():readonly UnpublishedEditV1[];schedule(run:()=>void):void;submit(request:UnpublishedReportRequestV1):unknown;say(line:string):void}>;

/** 📣️ A reporter whose `tick` folds the log per path and submits a path again only when a new fact (an unseen local or winner digest) arrived since its last report; the submission is deferred and a failure is only said. */
export function createUnpublishedEditReporterV1(ports:UnpublishedReportPortsV1):()=>void{
 const reported=new Set<string>();
 const failed=(error:unknown)=>{try{const reason=String((error as Error)?.message??error);ports.say(`${fill(policy.texts.failed.en,{reason})} / ${fill(policy.texts.failed.de,{reason})}`);}catch{}};
 return()=>{
  try{
   for(const [path,rows] of foldUnpublishedEditsV1(ports.read())){
    const fresh=rows.filter(row=>!reported.has(unpublishedEditKeyV1(row)));
    if(fresh.length===0)continue;
    for(const row of fresh)reported.add(unpublishedEditKeyV1(row));
    const request=unpublishedEditRequestV1(path,rows);
    ports.schedule(()=>{try{const outcome=ports.submit(request);if(outcome instanceof Promise)outcome.catch(failed);}catch(error){failed(error);}});
   }
  }catch(error){failed(error);}
 };
}

/** 📖️ The newest `maximumLogBytes` of the log of the worktree `root`, from the first whole line on; unreadable or missing is empty. */
export function readUnpublishedEditLogV1(root:string):string{
 let handle:number|undefined;
 try{
  handle=openSync(join(root,...UNPUBLISHED_EDIT_POLICY_V1.logPath.split("/")),"r");
  const size=fstatSync(handle).size,start=Math.max(0,size-policy.maximumLogBytes),buffer=Buffer.alloc(size-start);
  readSync(handle,buffer,0,buffer.length,start);
  const text=buffer.toString("utf8");
  return start>0?text.slice(text.indexOf("\n")+1):text;
 }catch{return "";}finally{if(handle!==undefined)try{closeSync(handle);}catch{}}
}

/** 🏭️ The reporter of a running supervisor: reads the log of the worktree `root` and submits to the blockers of `root` for `origin` after the current turn of the event loop. */
export function createRealUnpublishedEditReporterV1(input:Readonly<{root:string;origin:string;say(line:string):void}>):()=>void{
 return createUnpublishedEditReporterV1({say:input.say,read:()=>parseUnpublishedEditsV1(readUnpublishedEditLogV1(input.root)),schedule:run=>{setImmediate(run);},submit:request=>new Blockers(input.root,input.origin).report({...request,evidence:[...request.evidence]})});
}
